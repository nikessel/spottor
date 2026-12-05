//! `fire <EVENT>`: a named event happened today; whatever waits on it comes back.

use super::super::{CliError, Env};
use super::review::write_change;
use crate::model::point::EventName;
use crate::review::change;

/// Arguments of `fire`.
#[derive(Debug, clap::Args)]
pub struct FireArgs {
    /// The named event, as declared in spec.json.
    #[arg(value_parser = parse_name)]
    pub event: EventName,
}

fn parse_name(s: &str) -> Result<EventName, String> {
    EventName::parse(s).map_err(|e| e.to_string())
}

/// Run `fire`.
///
/// # Errors
///
/// Fails as `review::write_change` does, the change refusing when the event is not declared or
/// has already fired.
pub fn run(env: &Env, args: FireArgs) -> Result<u8, CliError> {
    let today = env.today;
    let describe = format!("fired `{}` on {today}", args.event);
    write_change(env, &describe, |spec, _| {
        change::fire(spec, &args.event, today)
    })
}
