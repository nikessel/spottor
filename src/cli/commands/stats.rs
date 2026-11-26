//! `stats on-behalf|modes|active`: the decisions an agent took for a human (least sure first),
//! what each mode later cost, and the active time of each human.

use std::collections::BTreeSet;

use serde::Serialize;

use super::super::{CliError, Env, OutputFormat};
use crate::auto::activity;
use crate::auto::config::ActivitySection;
use crate::auto::stats::{ModeCost, costs, hours_minutes, on_behalf};
use crate::model::Spec;
use crate::store::load::{Outcome, load};

/// Which report.
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Report {
    /// The decisions an agent took for a human, least sure first.
    OnBehalf,
    /// Items created at each mode, with how many were amended or retired later; the anchored code
    /// of each mode; and active time.
    Modes,
    /// The active time of each human, from the activity log.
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
    println!("{line}");
    Ok(())
}

/// Run `stats`.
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
                    println!(
                        "{} {}{likelihood} for {}{risk}: {}\n    {}",
                        r.id,
                        r.assessment.confidence().as_str(),
                        r.of,
                        r.title,
                        r.why
                    );
                }
            }
            if !json {
                println!("{} decision(s) taken for a human", rows.len());
            }
        }
        Report::Modes => {
            let c = costs(&spec);
            let log = activity::readable(&spec.activity)?;
            let time = activity::active_time(log, settings.timeout, activity::now()?);
            if json {
                json_line(&c)?;
            } else {
                println!("mode                    items  amended  retired  changed    code");
                let none = ModeCost::default();
                let modes: BTreeSet<&String> = c.modes.keys().chain(c.code.keys()).collect();
                for mode in modes {
                    let m = c.modes.get(mode).unwrap_or(&none);
                    let share = m
                        .share_changed()
                        .map_or_else(String::new, |s| format!("{s}%"));
                    println!(
                        "{mode:<22} {:>6} {:>8} {:>8} {:>8} {:>7}",
                        m.items,
                        m.amended,
                        m.retired_total(),
                        share,
                        c.code.get(mode).copied().unwrap_or(0)
                    );
                }
                if c.unrecorded > 0 {
                    println!("{} item(s) with no recorded creation", c.unrecorded);
                }
                for (human, d) in &time {
                    println!("{human} active {}", hours_minutes(*d));
                }
            }
        }
        Report::Active => {
            let log = activity::readable(&spec.activity)?;
            let time = activity::active_time(log, settings.timeout, activity::now()?);
            for (human, d) in &time {
                if json {
                    json_line(&serde_json::json!({"human": human, "seconds": d.as_secs()}))?;
                } else {
                    println!("{human} active {}", hours_minutes(*d));
                }
            }
            if !json && time.is_empty() {
                println!("no activity recorded");
            }
        }
    }
    Ok(0)
}
