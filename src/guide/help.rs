//! The rules at the end of the help of each command that writes.

use super::{Topic, rules_of, section};

/// What the help of a command ends with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Help {
    /// The command writes: its help ends with these rules.
    Writes(&'static str),
    /// The command only reads.
    Reads,
    /// A command this table does not know yet: classify it in [`help_of`].
    Unknown,
}

/// The rules section of `guides/commands.md` for a command.
fn command_rules(name: &str) -> Help {
    match section(Topic::Commands.text(), name) {
        Some(text) => Help::Writes(text),
        None => Help::Unknown,
    }
}

fn kind_rules(topic: Topic) -> Help {
    match rules_of(topic) {
        Some(text) => Help::Writes(text),
        None => Help::Unknown,
    }
}

/// What the help of the command at `path` (as `["new", "requirement"]`) ends with.
pub fn help_of(path: &[&str]) -> Help {
    match path {
        // clap's own `help` subcommand, and the names it takes.
        _ if path.contains(&"help") => Help::Reads,
        ["new", kind] => match *kind {
            "need" => kind_rules(Topic::Need),
            "non-goal" => kind_rules(Topic::NonGoal),
            "group" => kind_rules(Topic::Group),
            "dimension" => kind_rules(Topic::Dimension),
            "report" => kind_rules(Topic::Report),
            "requirement" => kind_rules(Topic::Requirement),
            "decision" => kind_rules(Topic::Decision),
            "question" => kind_rules(Topic::Question),
            "assumption" => kind_rules(Topic::Assumption),
            "spike" => kind_rules(Topic::Spike),
            "check-in" => kind_rules(Topic::CheckIn),

            "area" => kind_rules(Topic::Area),
            // `new spec` is `init` in a named directory.
            "spec" => command_rules("init"),
            _ => Help::Unknown,
        },
        // Each subcommand of `amend` keeps the rules of its command.
        ["amend", "item" | "area" | "spec"] => command_rules("amend"),
        [
            name @ ("init" | "new" | "amend" | "link" | "unlink" | "status" | "review" | "defer"
            | "fire" | "move" | "term" | "word" | "fmt" | "render" | "active" | "anchor"
            | "check" | "context" | "options" | "release"),
        ] => command_rules(name),
        // Each subcommand of `release` keeps the rules of its command.
        ["release", "plan" | "unplan" | "answer"] => command_rules("release"),
        // Each subcommand of `term` and `word` keeps the rules of its command.
        [name @ ("term" | "word"), _] => command_rules(name),
        // `allow-parser` writes the user's trust list, not the spec.
        ["show" | "lint-text" | "guide" | "stats" | "which" | "allow-parser"] => Help::Reads,
        _ => Help::Unknown,
    }
}

fn add_rules(cmd: clap::Command, path: &mut Vec<String>) -> clap::Command {
    path.push(cmd.get_name().to_owned());
    let names: Vec<&str> = path.iter().skip(1).map(String::as_str).collect();
    let mut cmd = match help_of(&names) {
        Help::Writes(rules) => cmd.after_help(format!("Rules for what it writes:\n\n{rules}")),
        Help::Reads | Help::Unknown => cmd,
    };
    let mut subs = Vec::new();
    for sub in cmd.get_subcommands() {
        subs.push(add_rules(sub.clone(), path));
    }
    if !subs.is_empty() {
        cmd =
            cmd.mut_subcommands(
                |s| match subs.iter().position(|x| x.get_name() == s.get_name()) {
                    Some(i) => subs.swap_remove(i),
                    None => s,
                },
            );
    }
    path.pop();
    cmd
}

/// The command line with the rules at the end of the help of every command that writes.
pub fn with_rules(cmd: clap::Command) -> clap::Command {
    add_rules(cmd, &mut Vec::new())
}
