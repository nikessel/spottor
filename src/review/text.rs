//! The command-line forms of points, acts and grades.
//!
//! A point is a date (`2027-01-25`), a named event (`second-user`), or a target and a word:
//! `ID:active|retired|answered|finished|confirmed|refuted` (the item reaches the state),
//! `REPORT:written`, `ID:very_low|low|medium|high|very_high` (the grade reaches the confidence),
//! `AREA:built`, and `ID:ACT-back` or `AREA:ACT-back` (a deferral of the act comes back).

use std::str::FromStr;

use jiff::civil::Date;

use super::config::{DateOverflow, ReviewSection};
use crate::model::ItemKind;
use crate::model::grade::{Assessment, Confidence, Grade, GradeTextError};
use crate::model::id::{AreaCode, ItemId};
use crate::model::point::{Act, DeferTarget, Event, EventName, Point, StateReached};

/// Why a point does not parse.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{0}` is not a point: write a date (2027-01-25), a named event (second-user), or TARGET:WORD (MODEL-A001:high, MODEL-R001:active, EV-001:written, MODEL:built, MODEL-R001:build-back)"
)]
pub struct PointTextError(pub(crate) String);

/// Parse an act word.
pub fn parse_act(s: &str) -> Option<Act> {
    match s {
        "decide" => Some(Act::Decide),
        "build" => Some(Act::Build),
        "review" => Some(Act::Review),
        "refine" => Some(Act::Refine),
        _ => None,
    }
}

fn parse_state(s: &str) -> Option<StateReached> {
    match s {
        "active" => Some(StateReached::Active),
        "retired" => Some(StateReached::Retired),
        "answered" => Some(StateReached::Answered),
        "finished" => Some(StateReached::Finished),
        "confirmed" => Some(StateReached::Confirmed),
        "refuted" => Some(StateReached::Refuted),
        _ => None,
    }
}

/// Why a deferral target does not parse.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is neither an item id (MODEL-R001, NEED-001) nor an area code (MODEL)")]
pub struct TargetTextError(pub(crate) String);

/// Parse a deferral target: an item id, else an area code.
///
/// # Errors
///
/// Fails when the text is neither an item id nor, when it has no `-`, an area code.
pub fn parse_target(s: &str) -> Result<DeferTarget, TargetTextError> {
    match ItemId::parse(s) {
        Ok(id) => Ok(DeferTarget::Item(id)),
        Err(_) if !s.contains('-') => AreaCode::parse(s)
            .map(DeferTarget::Area)
            .map_err(|_| TargetTextError(s.to_owned())),
        Err(_) => Err(TargetTextError(s.to_owned())),
    }
}

/// Parse a point.
///
/// # Errors
///
/// Fails when the text is not a date, an event name, or `TARGET:WORD` with a word the target can
/// reach (`ACT-back`, `built` for an area, `written` for a report, a state or a confidence for an
/// item).
pub fn parse_point(s: &str) -> Result<Point, PointTextError> {
    let err = || PointTextError(s.to_owned());
    if s.as_bytes().first().is_some_and(u8::is_ascii_digit) {
        return s.parse::<Date>().map(Point::Date).map_err(|_| err());
    }
    let Some((target, word)) = s.split_once(':') else {
        return EventName::parse(s)
            .map(|name| Point::Event(Event::Named { name }))
            .map_err(|_| err());
    };
    let back = word.strip_suffix("-back").and_then(parse_act);
    let event = match (parse_target(target).map_err(|_| err())?, word) {
        (t, _) if back.is_some() => Event::DeferralBack {
            target: t,
            act: back.ok_or_else(err)?,
        },
        (DeferTarget::Area(area), "built") => Event::AreaBuilt { area },
        (DeferTarget::Item(ItemId::Report(report)), "written") => Event::ReportWritten { report },
        (DeferTarget::Item(item), w) => match (parse_state(w), Confidence::parse(w)) {
            (Some(state), _) => Event::Reaches { item, state },
            (None, Some(confidence)) => Event::GradeReaches { item, confidence },
            (None, None) => return Err(err()),
        },
        (DeferTarget::Area(_), _) => return Err(err()),
    };
    Ok(Point::Event(event))
}

/// A grade as given on the command line: `CONFIDENCE[/LIKELIHOOD][@POINT]`. With no point, the
/// configuration gives one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GradeText {
    /// Confidence and likelihood.
    pub assessment: Assessment,
    /// The review point, if given.
    pub review: Option<Point>,
}

/// Why a grade does not parse.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GradeArgError {
    /// The grade part.
    #[error(transparent)]
    Grade(#[from] GradeTextError),
    /// The point part.
    #[error(transparent)]
    Point(#[from] PointTextError),
}

impl FromStr for GradeText {
    type Err = GradeArgError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (a, p) = match s.split_once('@') {
            Some((a, p)) => (a, Some(p)),
            None => (s, None),
        };
        Ok(GradeText {
            assessment: a.parse()?,
            review: p.map(parse_point).transpose()?,
        })
    }
}

impl GradeText {
    /// The grade, with the point the configuration gives an item of `kind` at this confidence
    /// when the text names none.
    ///
    /// # Errors
    ///
    /// Fails when the text names no point and the configured wait from today is past the last date
    /// spottor can hold.
    pub fn resolve(
        &self,
        review: &ReviewSection,
        kind: ItemKind,
        today: Date,
    ) -> Result<Grade, DateOverflow> {
        let point = match &self.review {
            Some(p) => p.clone(),
            None => review.default_point(kind, self.assessment.confidence(), today)?,
        };
        Ok(Grade {
            assessment: self.assessment,
            review: point,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_form_of_point_parses() {
        let p = |s: &str| parse_point(s).unwrap();
        assert_eq!(p("2027-01-25"), Point::Date(Date::constant(2027, 1, 25)));
        assert!(matches!(
            p("second-user"),
            Point::Event(Event::Named { .. })
        ));
        assert!(matches!(
            p("MODEL-A001:high"),
            Point::Event(Event::GradeReaches {
                confidence: Confidence::High,
                ..
            })
        ));
        assert!(matches!(
            p("MODEL-Q001:answered"),
            Point::Event(Event::Reaches {
                state: StateReached::Answered,
                ..
            })
        ));
        assert!(matches!(
            p("EV-001:written"),
            Point::Event(Event::ReportWritten { .. })
        ));
        assert!(matches!(
            p("MODEL:built"),
            Point::Event(Event::AreaBuilt { .. })
        ));
        assert!(matches!(
            p("MODEL:build-back"),
            Point::Event(Event::DeferralBack {
                target: DeferTarget::Area(_),
                act: Act::Build
            })
        ));
        for bad in [
            "2027-13-01",
            "Second",
            "MODEL:active",
            "MODEL-R001:soon",
            "x:y",
        ] {
            assert!(parse_point(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_grade_reads_with_or_without_its_point() {
        let g: GradeText = "high/likely".parse().unwrap();
        assert_eq!(g.review, None);
        let g: GradeText = "low@second-user".parse().unwrap();
        assert!(matches!(g.review, Some(Point::Event(Event::Named { .. }))));
        assert!("low/likely".parse::<GradeText>().is_err());
    }
}
