//! `[activity]` in `spottor.toml`: the timeout, enforcement, the current spec and check-ins.

use std::fmt;
use std::num::NonZeroU32;
use std::str::FromStr;

use jiff::SignedDuration;
use serde::{Deserialize, Deserializer};

use crate::store::{Config, ConfigError};

/// How long an open period lasts after its last toggle on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Timeout {
    /// Periods end only by a toggle.
    Off,
    /// Periods end this many minutes after the last toggle on.
    Minutes(NonZeroU32),
}

impl Timeout {
    /// The default: thirty minutes.
    pub const DEFAULT: Timeout = Timeout::Minutes(match NonZeroU32::new(30) {
        Some(n) => n,
        None => unreachable!(),
    });

    /// The span, or `None` when off.
    pub fn span(self) -> Option<SignedDuration> {
        match self {
            Timeout::Off => None,
            Timeout::Minutes(m) => Some(SignedDuration::from_mins(i64::from(m.get()))),
        }
    }
}

/// Why a timeout text does not parse.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not a timeout: `off`, or minutes or hours above zero as `30m` or `2h`")]
pub struct TimeoutError(String);

impl FromStr for Timeout {
    type Err = TimeoutError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = || TimeoutError(s.to_owned());
        if s == "off" {
            return Ok(Timeout::Off);
        }
        let (n, unit) = s.split_at(s.char_indices().last().map_or(0, |(i, _)| i));
        let n: u32 = n.parse().map_err(|_| err())?;
        let minutes = match unit {
            "m" => Some(n),
            "h" => n.checked_mul(60),
            _ => None,
        };
        minutes
            .and_then(NonZeroU32::new)
            .map(Timeout::Minutes)
            .ok_or_else(err)
    }
}

impl fmt::Display for Timeout {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Timeout::Off => f.write_str("off"),
            Timeout::Minutes(m) => write!(f, "{m}m"),
        }
    }
}

impl<'de> Deserialize<'de> for Timeout {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

/// What a write at a mode other than autonomous meets while no owner is active.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Enforce {
    /// Nothing: activity is not enforced.
    #[default]
    Off,
    /// A warning after the write.
    Warn,
    /// The write is refused.
    Refuse,
}

/// What a write to a spec other than the current one does.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OtherSpec {
    /// The write goes ahead and the spec it wrote to becomes the current spec.
    #[default]
    Switch,
    /// The write is refused until the owner switches with `spottor active on`.
    Refuse,
}

/// `[activity]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ActivitySection {
    /// The timeout of a period.
    #[serde(default = "default_timeout")]
    pub timeout: Timeout,
    /// Whether writes need an active owner.
    #[serde(default)]
    pub enforce: Enforce,
    /// What a write to another spec does.
    #[serde(default)]
    pub other_spec: OtherSpec,
    /// Remind the author after this many writes above recommend since the last check-in.
    #[serde(default)]
    pub checkin_after: Option<NonZeroU32>,
}

fn default_timeout() -> Timeout {
    Timeout::DEFAULT
}

impl Default for ActivitySection {
    fn default() -> Self {
        ActivitySection {
            timeout: Timeout::DEFAULT,
            enforce: Enforce::Off,
            other_spec: OtherSpec::Switch,
            checkin_after: None,
        }
    }
}

impl ActivitySection {
    /// The section in force: as configured, or every default when no file sets it.
    pub fn of(config: &Config) -> Result<ActivitySection, ConfigError> {
        // An absent section means its defaults; a malformed one is the error above.
        Ok(config
            .section::<ActivitySection>("activity")?
            .unwrap_or_else(ActivitySection::default))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeouts_read_in_minutes_or_hours_or_off() {
        assert_eq!("30m".parse::<Timeout>().unwrap(), Timeout::DEFAULT);
        assert_eq!(
            "2h".parse::<Timeout>().unwrap().span(),
            Some(SignedDuration::from_mins(120))
        );
        assert_eq!("off".parse::<Timeout>().unwrap(), Timeout::Off);
        for bad in ["0m", "30", "m", "3d", "-5m", "5é", "é"] {
            assert!(bad.parse::<Timeout>().is_err(), "{bad}");
        }
    }
}
