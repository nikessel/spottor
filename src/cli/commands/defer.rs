//! `defer <ID|AREA> --act ACT --until POINT --reason SENTENCE`: put off one act to a point.

use super::super::{CliError, Env};
use super::apply::current_target;
use super::review::{DeclareArgs, write_change};
use crate::model::point::{Act, Deferral};
use crate::model::text::NonEmptyText;
use crate::review::change;
use crate::review::points::{PointText, TargetText, act_word};
use crate::review::text::{parse_act, parse_point, parse_target};

/// Arguments of `defer`.
#[derive(Debug, clap::Args)]
pub struct DeferArgs {
    /// The item or area whose act waits.
    pub target: String,
    /// The act that waits: decide, build, review (a snooze of a due review) or refine.
    #[arg(long, value_parser = parse_act_arg)]
    pub act: Act,
    /// When it comes back: a date, a named event, or TARGET:WORD (see `spottor guide`).
    #[arg(long, value_name = "POINT")]
    pub until: String,
    /// One sentence on why the act waits.
    #[arg(long, value_name = "SENTENCE")]
    pub reason: NonEmptyText,
    /// Declare the named event `--until` names.
    #[command(flatten)]
    pub declare: DeclareArgs,
}

fn parse_act_arg(s: &str) -> Result<Act, NotAnAct> {
    parse_act(s).ok_or_else(|| NotAnAct(s.to_owned()))
}

/// A name that is no act.
#[derive(Debug, thiserror::Error)]
#[error("`{0}` is not an act: decide, build, review or refine")]
pub(crate) struct NotAnAct(String);

/// Run `defer`.
///
/// # Errors
///
/// Fails with `CliError::Usage` when the target or the point does not parse, and as
/// `review::write_change` does otherwise: the change refuses when the target does not exist, is
/// retired or has no such act, the reason is not one sentence, the point does not fit, or the
/// event to declare cannot be.
pub fn run(env: &Env, args: DeferArgs) -> Result<u8, CliError> {
    let target = parse_target(&args.target).map_err(CliError::usage)?;
    let until = parse_point(&args.until).map_err(CliError::usage)?;
    let today = env.today;
    let describe = format!(
        "deferred {} of {} until {}",
        act_word(args.act),
        TargetText(&target),
        PointText(&until)
    );
    let deferral = Deferral {
        act: args.act,
        until: until.clone(),
        reason: args.reason,
    };
    write_change(env, &describe, |spec, _| {
        let target = current_target(spec, &target)?;
        let mut touches = args.declare.apply(spec, Some(&until), today)?;
        touches.extend(change::defer(spec, &target, deferral, today)?);
        Ok(touches)
    })
}
