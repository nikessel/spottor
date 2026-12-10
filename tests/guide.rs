//! The guides: printed without a repository, one per kind, the method guide with the configured
//! way to disagree, and the rules at the end of the help of each command that writes.
#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "test helpers fail loudly"
)]

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use clap::CommandFactory;
use spottor::cli::Cli;
use spottor::guide::{Help, Topic, help_of, rules_of, with_rules};
use spottor::model::ItemKind;

fn spottor(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_spottor"))
        .args(args)
        .current_dir(dir)
        .env_remove("SPOTTOR_AGENT")
        .env("NO_COLOR", "1")
        .output()
        .expect("run spottor")
}

fn stdout(o: &Output) -> String {
    assert!(
        o.status.success(),
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8(o.stdout.clone()).unwrap()
}

#[test]
fn guides_print_without_a_repository() {
    let d = tempfile::tempdir().unwrap();
    assert!(!d.path().join(".git").exists());
    let method = stdout(&spottor(d.path(), &["guide"]));
    assert!(method.starts_with("# The spottor method"), "{method}");
    let req = stdout(&spottor(d.path(), &["guide", "requirement"]));
    assert!(req.starts_with("# Requirement"), "{req}");
    assert!(!d.path().join("spottor.toml").exists());
}

#[test]
fn there_is_a_guide_for_each_kind() {
    let d = tempfile::tempdir().unwrap();
    for kind in ItemKind::ALL {
        let out = stdout(&spottor(d.path(), &["guide", kind.name()]));
        assert_eq!(out, Topic::of_kind(kind).text(), "{kind}");
        assert!(out.contains("## What it is"), "{kind}: {out}");
        assert!(out.contains("## Rules for writing one"), "{kind}: {out}");
    }
}

#[test]
fn there_is_a_guide_on_writing_context() {
    let d = tempfile::tempdir().unwrap();
    let out = stdout(&spottor(d.path(), &["guide", "context"]));
    assert_eq!(out, Topic::Context.text());
    for part in [
        "## Principles",
        "## What each level holds, by kind",
        "`summary`",
        "`record`",
    ] {
        assert!(out.contains(part), "{part}: {out}");
    }
    let method = stdout(&spottor(d.path(), &["guide", "method"]));
    assert!(method.contains("`spottor guide context`"), "{method}");
}

#[test]
fn there_is_a_guide_for_a_finding() {
    let d = tempfile::tempdir().unwrap();
    let out = stdout(&spottor(d.path(), &["guide", "finding"]));
    assert_eq!(out, Topic::Finding.text());
    assert!(out.contains("## What it is"), "{out}");
    assert!(out.contains("## Rules for writing one"), "{out}");
}

#[test]
fn the_method_guide_prints_its_principles_and_how_agent_and_owner_work() {
    let d = tempfile::tempdir().unwrap();
    let out = stdout(&spottor(d.path(), &["guide"]));
    for heading in [
        "## Principles of a spec",
        "## How an agent and its owner work together",
        "## The way to disagree",
        "## Check-ins",
        "## How much to ask at once",
        "## Before building",
        "## When spottor pays off",
        "## Hooks and CI",
    ] {
        assert!(out.contains(heading), "no {heading} in the method guide");
    }
    assert!(!out.contains("<!-- the way to disagree -->"), "{out}");
}

#[test]
fn the_method_guide_prints_the_way_to_disagree_the_configuration_sets() {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir(d.path().join(".git")).unwrap();
    let default = stdout(&spottor(d.path(), &["guide"]));
    assert!(
        default.contains("The way to disagree here is **direct**"),
        "{default}"
    );
    assert!(
        default.contains("No configuration sets the way to disagree"),
        "{default}"
    );
    fs::write(
        d.path().join("spottor.toml"),
        "[guide]\ndisagree = \"guided\"\n",
    )
    .unwrap();
    let guided = stdout(&spottor(d.path(), &["guide"]));
    assert!(
        guided.contains("The way to disagree here is **guided**"),
        "{guided}"
    );
    assert!(
        guided.contains("sets `[guide] disagree = \"guided\"`"),
        "{guided}"
    );
    assert!(!guided.contains("is **direct**"), "{guided}");
    fs::write(
        d.path().join("spottor.toml"),
        "[guide]\ndisagree = \"loud\"\n",
    )
    .unwrap();
    let o = spottor(d.path(), &["guide"]);
    assert_eq!(o.status.code(), Some(2));
}

/// A repository with a spec that holds the areas named; the guide reads only which areas exist.
fn spec_with_areas(areas: &[&str], config: &str) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    fs::create_dir(d.path().join(".git")).unwrap();
    fs::create_dir(d.path().join("spec")).unwrap();
    fs::write(d.path().join("spec/spec.json"), "{}").unwrap();
    for code in areas {
        let dir = d.path().join("spec/areas").join(code);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("area.json"), "{}").unwrap();
    }
    fs::write(d.path().join("spottor.toml"), config).unwrap();
    d
}

#[test]
fn an_area_may_set_its_own_way_to_disagree() {
    let d = spec_with_areas(
        &["OPS", "STORE"],
        "[guide]\ndisagree = \"guided\"\n[guide.areas]\nSTORE = \"direct\"\nOPS = \"guided\"\n",
    );
    let out = stdout(&spottor(d.path(), &["guide"]));
    assert!(
        out.contains("The way to disagree here is **guided**"),
        "{out}"
    );
    assert!(
        out.contains("sets `[guide] disagree = \"guided\"`"),
        "{out}"
    );
    assert!(out.contains("### Areas with their own way"), "{out}");
    assert!(out.contains("- OPS: guided\n- STORE: direct\n"), "{out}");
    // The text of each other way follows, once, under the areas that take it.
    assert!(out.contains("#### direct: STORE"), "{out}");
    assert!(
        out.contains("The way to disagree here is **direct**"),
        "{out}"
    );
    assert!(!out.contains("#### guided"), "{out}");
    assert!(!out.contains("no such area"), "{out}");
    // Without areas of its own the section is left out.
    fs::write(
        d.path().join("spottor.toml"),
        "[guide]\ndisagree = \"guided\"\n",
    )
    .unwrap();
    let plain = stdout(&spottor(d.path(), &["guide"]));
    assert!(!plain.contains("Areas with their own way"), "{plain}");
    // A key that is not an area code is an error of the configuration.
    fs::write(
        d.path().join("spottor.toml"),
        "[guide.areas]\nstore = \"direct\"\n",
    )
    .unwrap();
    assert_eq!(spottor(d.path(), &["guide"]).status.code(), Some(2));
}

#[test]
fn an_area_the_spec_lacks_is_flagged_in_the_guide() {
    let d = spec_with_areas(
        &["STORE"],
        "[guide.areas]\nSTORE = \"guided\"\nGONE = \"guided\"\n",
    );
    let out = stdout(&spottor(d.path(), &["guide"]));
    assert!(
        out.contains("- GONE: guided (no such area in this spec)\n- STORE: guided\n"),
        "{out}"
    );
    assert!(out.contains("#### guided: GONE, STORE"), "{out}");
}

#[test]
fn the_method_guide_prints_the_working_modes() {
    // With no spec in reach, the guide says so.
    let d = tempfile::tempdir().unwrap();
    let out = stdout(&spottor(d.path(), &["guide"]));
    assert!(out.contains("## How the owner asks to work here"), "{out}");
    assert!(out.contains("No spec is in reach"), "{out}");
    assert!(!out.contains("<!-- the setup -->"), "{out}");
    let git = Command::new("git")
        .args(["init", "-q", "-b", "main"])
        .current_dir(d.path())
        .output()
        .expect("run git init");
    assert!(git.status.success());
    let write = |args: &[&str]| {
        let mut a = args.to_vec();
        a.extend(["--author", "tester", "--mode", "facts_only"]);
        stdout(&spottor(d.path(), &a));
    };
    write(&[
        "new",
        "spec",
        "spec",
        "--title",
        "Demo",
        "--ceiling",
        "autonomous",
        "--work",
        "recommend:agent_first",
    ]);
    write(&[
        "amend",
        "spec",
        "--kind",
        "decision",
        "--ceiling",
        "options",
        "--work",
        "options:owner_first",
    ]);
    write(&[
        "new",
        "area",
        "STORE",
        "--name",
        "Store",
        "--purpose",
        "Keeps the files.",
        "--risk",
        "high",
        "--work",
        "facts_only",
    ]);
    write(&[
        "new",
        "area",
        "VIEW",
        "--name",
        "View",
        "--purpose",
        "Shows it.",
        "--risk",
        "low",
    ]);
    write(&["amend", "spec", "--context", "--ceiling", "recommend"]);
    let out = stdout(&spottor(d.path(), &["guide"]));
    let want = "The spec in `spec`:\n\n\
        - the spec: work at `recommend:agent_first`, ceiling `autonomous`\n\
        - decisions in the spec: work at `options:owner_first`, ceiling `options`\n\
        - area STORE: work at `facts_only`, ceiling `autonomous`\n\
        - decisions in area STORE: work at `facts_only`, ceiling `options`\n\
        - context in the spec: ceiling `recommend`\n";
    assert!(out.contains(want), "{out}");
    // A scope that holds what the scopes around it hold is not listed.
    assert!(!out.contains("area VIEW"), "{out}");
    assert!(!out.contains("questions in"), "{out}");
}

/// Every command is classified, and each that writes ends its help with its rules.
#[test]
fn the_help_of_each_command_that_writes_ends_with_its_rules() {
    fn walk(cmd: &mut clap::Command, path: &mut Vec<String>, writes: &mut usize) {
        let names: Vec<&str> = path.iter().map(String::as_str).collect();
        if !names.is_empty() {
            match help_of(&names) {
                Help::Writes(rules) => {
                    let help = cmd.render_long_help().to_string();
                    assert!(
                        help.trim_end().ends_with(rules.trim_end()),
                        "the help of `{}` does not end with its rules",
                        names.join(" ")
                    );
                    *writes += 1;
                }
                Help::Reads => {}
                Help::Unknown => panic!(
                    "`spottor {}` is in no class: add it to spottor::guide::help_of, and its rules to guides/",
                    names.join(" ")
                ),
            }
        }
        for sub in cmd.get_subcommands_mut() {
            path.push(sub.get_name().to_owned());
            walk(sub, path, writes);
            path.pop();
        }
    }
    let mut cmd = with_rules(Cli::command());
    cmd.build();
    let mut writes = 0;
    walk(&mut cmd, &mut Vec::new(), &mut writes);
    assert!(writes > 20, "{writes} commands write");
}

#[test]
fn check_help_ends_with_the_rules_of_fix() {
    let d = tempfile::tempdir().unwrap();
    let help = stdout(&spottor(d.path(), &["check", "--help"]));
    assert!(matches!(help_of(&["check"]), Help::Writes(_)));
    assert!(help.contains("Rules for what it writes"), "{help}");
    assert!(help.trim_end().ends_with("could not place."), "{help}");
}

#[test]
fn new_requirement_help_ends_with_the_rules_of_a_requirement() {
    let d = tempfile::tempdir().unwrap();
    let help = stdout(&spottor(d.path(), &["new", "requirement", "--help"]));
    let rules = rules_of(Topic::Requirement).unwrap();
    assert!(help.trim_end().ends_with(rules), "{help}");
    assert!(help.contains("M005 parent-without-reason"), "{help}");
}

#[test]
fn the_guides_say_to_build_a_requirement_in_full() {
    let d = tempfile::tempdir().unwrap();
    let req = stdout(&spottor(d.path(), &["guide", "requirement"]));
    assert!(req.contains("## Building one"), "{req}");
    assert!(req.contains("Build a requirement in full"), "{req}");
    assert!(req.contains("--unbuilt TEXT"), "{req}");
    let method = stdout(&spottor(d.path(), &["guide"]));
    assert!(
        method.contains("Build each requirement in full."),
        "{method}"
    );
    let commands = stdout(&spottor(d.path(), &["guide", "commands"]));
    assert!(commands.contains("`--unbuilt TEXT`"), "{commands}");
}

#[test]
fn the_method_guide_recommends_a_formatter_for_files_read_as_bytes() {
    let d = tempfile::tempdir().unwrap();
    let method = stdout(&spottor(d.path(), &["guide"]));
    let section = method
        .split("\n## ")
        .find(|s| s.starts_with("Files read as bytes"))
        .expect("a section on files read as bytes");
    assert!(
        section.contains("spottor runs no formatter itself"),
        "{section}"
    );
    assert!(section.contains("deterministic"), "{section}");
    assert!(section.contains("before `spottor check`"), "{section}");
    assert!(section.contains("`[parsers]`"), "{section}");
}

#[test]
fn the_method_guide_says_an_agent_runs_spottor_and_a_person_names_the_mode() {
    let d = tempfile::tempdir().unwrap();
    let method = stdout(&spottor(d.path(), &["guide"]));
    let section = method
        .split("\n## ")
        .find(|s| s.starts_with("Who runs spottor"))
        .expect("a section on who runs spottor");
    assert!(section.contains("run by an agent"), "{section}");
    assert!(section.contains("records `autonomous`"), "{section}");
    assert!(
        section.contains("records the person as its author"),
        "{section}"
    );
    assert!(
        section.contains("names the mode of every write with `--mode`"),
        "{section}"
    );
    assert!(section.contains("`facts_only`"), "{section}");
}

#[test]
fn the_method_guide_says_any_program_or_a_viewer_an_agent_writes_can_read_a_spec() {
    let d = tempfile::tempdir().unwrap();
    let method = stdout(&spottor(d.path(), &["guide"]));
    let section = method
        .split("\n## ")
        .find(|s| s.starts_with("Reading the spec"))
        .expect("a section on reading the spec");
    assert!(section.contains("A spec is JSON"), "{section}");
    assert!(
        section.contains("any program can read it without spottor"),
        "{section}"
    );
    assert!(
        section.contains("viewer your agent writes for you"),
        "{section}"
    );
}

/// A part of a guide that a requirement carries out: its opening text (before the first `##`)
/// or one `##` section, with its heading's slug and its lines (1-based, inclusive).
struct Part {
    slug: Option<String>,
    first: usize,
    last: usize,
}

impl Part {
    /// The part as the test names it: `path#slug`, or the lines of the opening text.
    fn label(self, path: &str) -> String {
        match self.slug {
            Some(slug) => format!("{path}#{slug}"),
            None => format!("{path}:{}-{} (the opening text)", self.first, self.last),
        }
    }
}

/// Whether `target` anchors `part` of the guide at `path`, whose title is `title`.
fn anchors_part(
    target: &spottor::anchor::selector::Target,
    path: &str,
    title: &Option<String>,
    part: &Part,
) -> bool {
    use spottor::anchor::selector::Target;
    match target {
        Target::Dir(d) => path.starts_with(&format!("{d}/")),
        Target::File(f) => f.as_str() == path,
        Target::Heading { file, slug } => {
            file.as_str() == path
                && (Some(slug) == part.slug.as_ref() || Some(slug) == title.as_ref())
        }
        Target::Lines { file, first, last } => {
            file.as_str() == path && *first <= part.last && part.first <= *last
        }
        Target::Part { .. } => false,
    }
}

/// The opening text (when it holds more than the title) and each `##` section of a guide;
/// headings inside fenced code are text.
fn parts(text: &str) -> (Option<String>, Vec<Part>) {
    use spottor::anchor::selector::slugify;
    let mut title = None;
    let mut parts = vec![Part {
        slug: None,
        first: 1,
        last: 0,
    }];
    let mut opening_text = false;
    let mut fenced = false;
    for (i, line) in text.lines().enumerate() {
        let n = i + 1;
        if line.starts_with("```") {
            fenced = !fenced;
        }
        if !fenced && let Some(h) = line.strip_prefix("# ") {
            title = Some(slugify(h));
        } else if !fenced && let Some(h) = line.strip_prefix("## ") {
            parts.push(Part {
                slug: Some(slugify(h)),
                first: n,
                last: n,
            });
            continue;
        } else if parts.len() == 1 && !line.trim().is_empty() {
            opening_text = true;
        }
        if let Some(p) = parts.last_mut() {
            p.last = n;
        }
    }
    if !opening_text {
        parts.remove(0);
    }
    (title, parts)
}

#[test]
fn each_section_of_the_guides_is_anchored_by_a_live_requirement() {
    use spottor::anchor::selector::Target;
    use spottor::model::lifecycle::Lifecycle;
    use spottor::store::load::{Outcome, load};

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let Outcome::Loaded(loaded) = load(
        &root.join("docs/spec/spottor"),
        Path::new("docs/spec/spottor"),
    )
    .unwrap() else {
        panic!("spottor's own spec does not load");
    };
    let anchors: Vec<Target> = loaded
        .spec
        .requirements
        .values()
        .filter(|r| matches!(r.core.status, Lifecycle::Active { .. }))
        .flat_map(|r| &r.anchors.implementation)
        .map(|s| Target::parse(s.as_str()).unwrap())
        .collect();
    let mut guides: Vec<_> = fs::read_dir(root.join("guides"))
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .filter(|n| n.ends_with(".md"))
        .collect();
    guides.sort();
    assert!(!guides.is_empty());

    let mut unanchored = Vec::new();
    for name in guides {
        let path = format!("guides/{name}");
        let text = fs::read_to_string(root.join(&path)).unwrap();
        let (title, parts) = parts(&text);
        unanchored.extend(
            parts
                .into_iter()
                .filter(|part| !anchors.iter().any(|a| anchors_part(a, &path, &title, part)))
                .map(|part| part.label(&path)),
        );
    }
    assert!(
        unanchored.is_empty(),
        "no live requirement anchors {unanchored:?}"
    );
}

#[test]
fn the_method_guide_says_owner() {
    let d = tempfile::tempdir().unwrap();
    for way in ["direct", "guided"] {
        fs::write(
            d.path().join("spottor.toml"),
            format!("[guide]\ndisagree = \"{way}\"\n"),
        )
        .unwrap();
        let out = stdout(&spottor(d.path(), &["guide"]));
        assert!(out.contains("the owner"), "{out}");
        assert!(!out.to_lowercase().contains("human"), "{out}");
    }
    for topic in <Topic as clap::ValueEnum>::value_variants() {
        assert!(
            !topic.text().to_lowercase().contains("human"),
            "{topic:?} says human"
        );
    }
}

#[test]
fn the_method_guide_says_spottor_is_not_made_for_edits_by_hand() {
    let d = tempfile::tempdir().unwrap();
    let out = stdout(&spottor(d.path(), &["guide"]));
    assert!(
        out.contains("spottor is not made for edits by hand"),
        "{out}"
    );
    assert!(out.contains("`spottor.toml`"), "{out}");
}

#[test]
fn the_method_guide_says_more_autonomy_leaves_the_owner_knowing_less() {
    let d = tempfile::tempdir().unwrap();
    let method = stdout(&spottor(d.path(), &["guide"]));
    let section = method
        .split("\n## ")
        .find(|s| s.starts_with("Check-ins"))
        .expect("a section on check-ins");
    assert!(
        section.contains("More autonomy means the owner understands less of what is built."),
        "{section}"
    );
    assert!(section.contains("`spottor new check-in`"), "{section}");
    assert!(!section.contains("`spottor checkin`"), "{section}");
}

#[test]
fn the_method_guide_says_how_releases_lock_items() {
    let d = tempfile::tempdir().unwrap();
    let method = stdout(&spottor(d.path(), &["guide"]));
    let section = method
        .split("\n## ")
        .find(|s| s.starts_with("Releases and lock-in"))
        .expect("a section on releases");
    let flat = section.split_whitespace().collect::<Vec<_>>().join(" ");
    for words in [
        "`spottor release VERSION` before tagging it",
        "Every release starts a review of the items it ships that are not locked",
        "How much of that review is automated follows the risk policy of each level",
        "records the version it is at as its first release; nothing is locked",
        "Split a large code base into several specs",
    ] {
        assert!(flat.contains(words), "{words}: {section}");
    }
}
