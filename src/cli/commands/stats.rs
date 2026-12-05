//! `stats on-behalf|active`: the decisions an agent took for an owner (least sure first), and the
//! active time of each owner.

use serde::Serialize;

use super::super::{CliError, Env, OutputFormat};
use crate::auto::activity;
use crate::auto::config::ActivitySection;
use crate::auto::stats::{hours_minutes, on_behalf};
use crate::cli::output::stdoutln;
use crate::model::Spec;
use crate::store::load::{Outcome, load};

/// Which report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Report {
    /// The decisions an agent took for an owner, least sure first.
    OnBehalf,
    /// The active time of each owner, from the activity log.
    Active,
}

/// Arguments of `stats`.
#[derive(Debug, clap::Args)]
pub struct StatsArgs {
    /// The report.
    #[arg(value_enum)]
    pub report: Report,
}

fn json_line(v: &impl Serialize) -> Result<(), CliError> {
    let line = serde_json::to_string(v).map_err(crate::auto::AutoError::from)?;
    stdoutln!("{line}")?;
    Ok(())
}

/// Run `stats`.
///
/// # Errors
///
/// Fails outside a repository, without one spec, or when the configuration or its `[activity]`
/// does not read; with `CliError::Usage` when the spec cannot be read; and with `CliError::Auto`
/// when the activity log does not read, the clock is out of range, or a row cannot be turned into
/// JSON.
pub fn run(env: &Env, args: StatsArgs) -> Result<u8, CliError> {
    let repo = env.repo()?;
    let dir = env.one_spec(&repo)?;
    let config = env.config(&repo, &dir)?;
    let settings = ActivitySection::of(&config)?;
    let shown = repo.relative(&dir).to_owned();
    let spec: Spec = match load(&dir, &shown)? {
        Outcome::Loaded(l) => l.spec,
        Outcome::Unreadable(_) => {
            return Err(CliError::Usage(
                "the spec cannot be read; run `spottor check` for the reasons".into(),
            ));
        }
    };
    let json = env.format == OutputFormat::Json;
    match args.report {
        Report::OnBehalf => {
            let rows = on_behalf(&spec);
            for r in &rows {
                if json {
                    json_line(r)?;
                } else {
                    let likelihood = r
                        .assessment
                        .likelihood()
                        .map_or_else(String::new, |l| format!("/{}", l.as_str()));
                    let risk = r.area_risk.map_or_else(String::new, |k| {
                        format!(", area risk {}", format!("{k:?}").to_lowercase())
                    });
                    stdoutln!(
                        "{} {}{likelihood} for {}{risk}: {}\n    {}",
                        r.id,
                        r.assessment.confidence().as_str(),
                        r.of,
                        r.title,
                        r.why
                    )?;
                }
            }
            if !json {
                stdoutln!("{} decision(s) taken for the owner", rows.len())?;
            }
        }
        Report::Active => {
            let log = activity::readable(&spec.activity)?;
            let time =
                activity::active_time(log, settings.timeout, activity::to_the_second(env.now)?);
            for (owner, d) in &time {
                if json {
                    json_line(&serde_json::json!({"owner": owner, "seconds": d.as_secs()}))?;
                } else {
                    stdoutln!("{owner} active {}", hours_minutes(*d))?;
                }
            }
            if !json && time.is_empty() {
                stdoutln!("no activity recorded")?;
            }
        }
    }
    Ok(0)
}
