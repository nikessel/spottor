//! Custom parsers: a program per file type, started at most once per run and kept open, spoken to
//! in lines of JSON over its standard input and output.
//!
//! The protocol (version 1), one JSON object per line:
//!
//! - spottor sends `{"hello":{"protocol":1}}`; the parser answers `{"hello":{"protocol":1}}`.
//! - For each file, spottor sends `{"read":{"id":N,"path":"src/a.py","text":"..."}}`; the parser
//!   answers `{"id":N,"parts":[{"path":["Foo","bar"],"first_line":3,"last_line":9,"test":false,
//!   "tokens":["def","bar","(",")",":"]}]}` or `{"id":N,"error":"why"}`.
//!
//! A part's hash is the blob id of its tokens, one per line. An answer with another id is skipped.
//! A parser that fails on several files in a row (an error, a malformed answer, no answer within
//! its timeout, or an exit) is stopped for the rest of the run. What a parser writes on standard
//! error is shown when it exits.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use serde::Deserialize;
use serde_json::json;

use super::{CustomSpec, ParseFailure, Part, PartKind, trust};
use crate::store::Repo;

/// The protocol version spottor speaks.
pub const PROTOCOL: u32 = 1;

/// How many failures in a row stop a parser for the run.
pub const FAILURES_TO_STOP: u32 = 3;

/// How much of what a parser writes on standard error is kept: the last bytes, to say why it exited.
const STDERR_KEPT: usize = 4096;

/// How long to wait, once a parser exits, for the rest of its standard error.
const STDERR_WAIT: Duration = Duration::from_millis(500);

#[derive(Debug)]
struct Running {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
    /// The end of its standard error, sent once that closes.
    said: Receiver<String>,
    next_id: u64,
    failures_in_a_row: u32,
}

#[derive(Debug)]
enum State {
    Running(Box<Running>),
    Stopped(Stop),
}

/// Why a custom parser was stopped for the run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum Stop {
    /// It could not be started, or answered the hello wrongly.
    #[error("after it failed to start")]
    Start,
    /// It failed on this many files in a row.
    #[error("after failing on {0} files in a row")]
    Failures(u32),
}

type Key = (PathBuf, CustomSpec);

/// The parsers of this run (a run is one process), each started at most once.
static PARSERS: Mutex<BTreeMap<Key, State>> = Mutex::new(BTreeMap::new());

#[derive(Debug, Deserialize)]
struct WirePart {
    path: Vec<String>,
    first_line: usize,
    last_line: usize,
    #[serde(default)]
    test: bool,
    tokens: Vec<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer {
    id: u64,
    #[serde(default)]
    parts: Option<Vec<WirePart>>,
    #[serde(default)]
    error: Option<String>,
}

fn fail(spec: &CustomSpec, message: impl Into<String>) -> ParseFailure {
    ParseFailure::Custom {
        ext: spec.ext.clone(),
        message: message.into(),
    }
}

/// Refuses a parser the user has not allowed, or whose program changed since; checked before
/// the cache too, so a cached answer of a changed program is never used.
///
/// # Errors
///
/// Fails with `ParseFailure::NotAllowed` when the parser is not allowed or its program changed
/// since, and `ParseFailure::Custom` when the allow list cannot be read.
pub fn ensure_allowed(repo: &Repo, spec: &CustomSpec) -> Result<(), ParseFailure> {
    let allowed = trust::is_allowed(repo, spec).map_err(|e| fail(spec, e.to_string()))?;
    if allowed {
        Ok(())
    } else {
        Err(ParseFailure::NotAllowed {
            ext: spec.ext.clone(),
            command: spec.command.join(" "),
        })
    }
}

/// The named parts of a file, from its custom parser.
///
/// # Errors
///
/// Fails with `ParseFailure::NotAllowed` when the user has not allowed the parser,
/// `ParseFailure::Stopped` when it was stopped earlier in this run, and `ParseFailure::Custom` when
/// it cannot start, does not speak the protocol, or fails on this file.
pub fn parts(
    repo: &Repo,
    spec: &CustomSpec,
    rel: &str,
    text: &str,
) -> Result<Vec<Part>, ParseFailure> {
    ensure_allowed(repo, spec)?;
    let mut parsers = PARSERS.lock().unwrap_or_else(PoisonError::into_inner);
    let key = (repo.root.clone(), spec.clone());
    if !parsers.contains_key(&key) {
        let state = match start(repo, spec) {
            Ok(r) => State::Running(Box::new(r)),
            Err(e) => {
                parsers.insert(key, State::Stopped(Stop::Start));
                return Err(e);
            }
        };
        parsers.insert(key.clone(), state);
    }
    let r = match parsers.get_mut(&key) {
        Some(State::Running(r)) => r,
        Some(State::Stopped(stop)) => {
            return Err(ParseFailure::Stopped {
                ext: spec.ext.clone(),
                stop: *stop,
            });
        }
        // Never: it was inserted above.
        None => {
            return Err(ParseFailure::Stopped {
                ext: spec.ext.clone(),
                stop: Stop::Start,
            });
        }
    };
    match ask(r, spec, rel, text) {
        Ok(parts) => {
            r.failures_in_a_row = 0;
            Ok(parts)
        }
        Err(e) => {
            r.failures_in_a_row += 1;
            let failures = r.failures_in_a_row;
            if failures >= FAILURES_TO_STOP {
                stop(&mut r.child);
                parsers.insert(key, State::Stopped(Stop::Failures(failures)));
            }
            Err(e)
        }
    }
}

/// Stop a parser for good: kill it and reap it.
#[expect(
    clippy::let_underscore_must_use,
    reason = "a parser being stopped already failed, and one that is already gone has nothing left to report"
)]
fn stop(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

fn start(repo: &Repo, spec: &CustomSpec) -> Result<Running, ParseFailure> {
    let Some((program, args)) = spec.command.split_first() else {
        return Err(fail(spec, "no command to start"));
    };
    let resolved = if program.contains('/') {
        repo.root.join(program)
    } else {
        PathBuf::from(program)
    };
    let mut child = Command::new(resolved)
        .args(args)
        .current_dir(&repo.root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            fail(
                spec,
                format!("cannot start `{}`: {e}", spec.command.join(" ")),
            )
        })?;
    let (Some(stdin), Some(stdout), Some(mut stderr)) =
        (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        return Err(fail(
            spec,
            "the parser's standard streams could not be opened",
        ));
    };
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            match line {
                Ok(l) => {
                    if tx.send(l).is_err() {
                        break;
                    }
                }
                Err(_) => break,
            }
        }
    });
    let (said_tx, said) = mpsc::channel();
    std::thread::spawn(move || {
        let mut kept = Vec::new();
        let mut buf = [0u8; 1024];
        while let Ok(n) = stderr.read(&mut buf)
            && let Some(read) = buf.get(..n)
            && !read.is_empty()
        {
            kept.extend_from_slice(read);
            let over = kept.len().saturating_sub(STDERR_KEPT);
            kept.drain(..over);
        }
        #[expect(
            clippy::let_underscore_must_use,
            reason = "once the run is over nobody listens for what the parser said"
        )]
        let _ = said_tx.send(String::from_utf8_lossy(&kept).trim().to_owned());
    });
    let mut r = Running {
        child,
        stdin,
        lines: rx,
        said,
        next_id: 1,
        failures_in_a_row: 0,
    };
    send(&mut r, spec, &json!({"hello": {"protocol": PROTOCOL}}))?;
    let line = receive(&r, spec)?;
    let hello: serde_json::Value =
        serde_json::from_str(&line).map_err(|e| fail(spec, format!("a malformed hello: {e}")))?;
    if hello.pointer("/hello/protocol") != Some(&json!(PROTOCOL)) {
        // A parser that speaks another protocol never answers right; stop it now.
        stop(&mut r.child);
        return Err(fail(
            spec,
            format!("the parser answered hello with {hello}, not protocol {PROTOCOL}"),
        ));
    }
    Ok(r)
}

fn send(r: &mut Running, spec: &CustomSpec, msg: &serde_json::Value) -> Result<(), ParseFailure> {
    writeln!(r.stdin, "{msg}")
        .and_then(|()| r.stdin.flush())
        .map_err(|e| fail(spec, format!("cannot write to the parser: {e}")))
}

fn receive(r: &Running, spec: &CustomSpec) -> Result<String, ParseFailure> {
    match r.lines.recv_timeout(spec.timeout) {
        Ok(l) => Ok(l),
        Err(RecvTimeoutError::Timeout) => Err(fail(
            spec,
            format!("no answer within {} ms", spec.timeout.as_millis()),
        )),
        Err(RecvTimeoutError::Disconnected) => {
            // What the parser said on stderr, if it said anything in time.
            let said = r
                .said
                .recv_timeout(STDERR_WAIT)
                .ok()
                .filter(|s| !s.is_empty());
            Err(fail(
                spec,
                match said {
                    None => "the parser exited".to_owned(),
                    Some(said) => format!("the parser exited, saying: {said}"),
                },
            ))
        }
    }
}

fn ask(
    r: &mut Running,
    spec: &CustomSpec,
    rel: &str,
    text: &str,
) -> Result<Vec<Part>, ParseFailure> {
    let id = r.next_id;
    r.next_id += 1;
    send(
        r,
        spec,
        &json!({"read": {"id": id, "path": rel, "text": text}}),
    )?;
    loop {
        let line = receive(r, spec)?;
        let answer: Answer = serde_json::from_str(&line)
            .map_err(|e| fail(spec, format!("a malformed answer: {e}")))?;
        if answer.id != id {
            // A late answer to an earlier request that timed out.
            continue;
        }
        return match (answer.parts, answer.error) {
            (_, Some(e)) => Err(fail(spec, e)),
            (Some(parts), None) => Ok(parts
                .into_iter()
                .map(|p| {
                    let mut text = p.tokens.join("\n");
                    text.push('\n');
                    Part {
                        path: p.path,
                        kind: PartKind::Other,
                        first_line: p.first_line,
                        last_line: p.last_line,
                        test: p.test,
                        text,
                    }
                })
                .collect()),
            (None, None) => Err(fail(spec, "an answer with neither parts nor error")),
        };
    }
}
