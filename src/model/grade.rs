//! Grades: the two IPCC measures, confidence and likelihood, and the review point of each grade.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

use super::point::Point;

/// How strong the evidence for a statement is, and how far its sources agree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Confidence {
    /// Very low.
    VeryLow,
    /// Low.
    Low,
    /// Medium.
    Medium,
    /// High: a likelihood may be given from here.
    High,
    /// Very high.
    VeryHigh,
}

impl Confidence {
    /// The word as written in files.
    pub fn as_str(self) -> &'static str {
        match self {
            Confidence::VeryLow => "very_low",
            Confidence::Low => "low",
            Confidence::Medium => "medium",
            Confidence::High => "high",
            Confidence::VeryHigh => "very_high",
        }
    }

    /// Parse the file word.
    pub fn parse(s: &str) -> Option<Confidence> {
        [
            Confidence::VeryLow,
            Confidence::Low,
            Confidence::Medium,
            Confidence::High,
            Confidence::VeryHigh,
        ]
        .into_iter()
        .find(|c| c.as_str() == s)
    }
}

/// The IPCC likelihood words, least likely first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Likelihood {
    /// 0-1%.
    ExceptionallyUnlikely,
    /// 0-10%.
    VeryUnlikely,
    /// 0-33%.
    Unlikely,
    /// 33-66%.
    AboutAsLikelyAsNot,
    /// 66-100%.
    Likely,
    /// 90-100%.
    VeryLikely,
    /// 99-100%.
    VirtuallyCertain,
}

impl Likelihood {
    const ALL: [Likelihood; 7] = [
        Likelihood::ExceptionallyUnlikely,
        Likelihood::VeryUnlikely,
        Likelihood::Unlikely,
        Likelihood::AboutAsLikelyAsNot,
        Likelihood::Likely,
        Likelihood::VeryLikely,
        Likelihood::VirtuallyCertain,
    ];

    /// The word as written in files.
    pub fn as_str(self) -> &'static str {
        match self {
            Likelihood::ExceptionallyUnlikely => "exceptionally_unlikely",
            Likelihood::VeryUnlikely => "very_unlikely",
            Likelihood::Unlikely => "unlikely",
            Likelihood::AboutAsLikelyAsNot => "about_as_likely_as_not",
            Likelihood::Likely => "likely",
            Likelihood::VeryLikely => "very_likely",
            Likelihood::VirtuallyCertain => "virtually_certain",
        }
    }

    /// Parse the file word.
    pub fn parse(s: &str) -> Option<Likelihood> {
        Likelihood::ALL.into_iter().find(|l| l.as_str() == s)
    }
}

/// A confidence, with a likelihood only where the confidence is high or very high.
///
/// A likelihood below high confidence has no value of this type. On disk it is
/// `{"confidence": "...", "likelihood": "..."}`; a file that pairs a likelihood with a lower
/// confidence is refused when read.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "RawAssessment", into = "RawAssessment")]
pub enum Assessment {
    /// Very low confidence.
    VeryLow,
    /// Low confidence.
    Low,
    /// Medium confidence.
    Medium,
    /// High confidence, with an optional likelihood.
    High(Option<Likelihood>),
    /// Very high confidence, with an optional likelihood.
    VeryHigh(Option<Likelihood>),
}

impl Assessment {
    /// The confidence part.
    pub fn confidence(self) -> Confidence {
        match self {
            Assessment::VeryLow => Confidence::VeryLow,
            Assessment::Low => Confidence::Low,
            Assessment::Medium => Confidence::Medium,
            Assessment::High(_) => Confidence::High,
            Assessment::VeryHigh(_) => Confidence::VeryHigh,
        }
    }

    /// The likelihood part, if any.
    pub fn likelihood(self) -> Option<Likelihood> {
        match self {
            Assessment::High(l) | Assessment::VeryHigh(l) => l,
            _ => None,
        }
    }

    /// Combine the two measures; `None` when a likelihood is given below high confidence.
    pub fn new(confidence: Confidence, likelihood: Option<Likelihood>) -> Option<Assessment> {
        match (confidence, likelihood) {
            (Confidence::VeryLow, None) => Some(Assessment::VeryLow),
            (Confidence::Low, None) => Some(Assessment::Low),
            (Confidence::Medium, None) => Some(Assessment::Medium),
            (Confidence::High, l) => Some(Assessment::High(l)),
            (Confidence::VeryHigh, l) => Some(Assessment::VeryHigh(l)),
            (_, Some(_)) => None,
        }
    }

    /// Whether `self` is lower than `before` in either measure (a fall brings citers back).
    pub fn fell_from(self, before: Assessment) -> bool {
        if self.confidence() < before.confidence() {
            return true;
        }
        match (before.likelihood(), self.likelihood()) {
            (Some(_), None) => true,
            (Some(b), Some(a)) => a < b,
            _ => false,
        }
    }
}

/// Why a written grade is not a grade.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "a likelihood ({likelihood}) is given at {confidence} confidence; a likelihood needs high confidence or above"
)]
pub struct LikelihoodBelowHigh {
    /// The confidence written.
    pub confidence: &'static str,
    /// The likelihood written.
    pub likelihood: &'static str,
}

#[derive(Serialize, Deserialize)]
struct RawAssessment {
    confidence: Confidence,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    likelihood: Option<Likelihood>,
}

impl TryFrom<RawAssessment> for Assessment {
    type Error = LikelihoodBelowHigh;
    fn try_from(raw: RawAssessment) -> Result<Self, Self::Error> {
        Assessment::new(raw.confidence, raw.likelihood).ok_or(LikelihoodBelowHigh {
            confidence: raw.confidence.as_str(),
            likelihood: raw.likelihood.map_or("none", Likelihood::as_str),
        })
    }
}

impl From<Assessment> for RawAssessment {
    fn from(a: Assessment) -> Self {
        RawAssessment {
            confidence: a.confidence(),
            likelihood: a.likelihood(),
        }
    }
}

impl fmt::Display for Assessment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.confidence().as_str())?;
        if let Some(l) = self.likelihood() {
            write!(f, "/{}", l.as_str())?;
        }
        Ok(())
    }
}

/// Why a command-line grade does not parse.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum GradeTextError {
    /// A word that is not a confidence or not a likelihood.
    #[error("`{word}` {why}")]
    Word {
        /// The word as written.
        word: String,
        /// What it should have been.
        why: GradeWord,
    },
    /// Likelihood at too low a confidence.
    #[error(transparent)]
    BelowHigh(#[from] LikelihoodBelowHigh),
    /// The review point is missing or wrong.
    #[error("a grade needs its review point after `@`, as `high/likely@2027-01-25`")]
    Point,
}

/// Which word of a command-line grade is not one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum GradeWord {
    /// Unknown confidence word.
    #[error("is not a confidence: very_low, low, medium, high or very_high")]
    Confidence,
    /// Unknown likelihood word.
    #[error("is not an IPCC likelihood word (for example likely, very_likely)")]
    Likelihood,
}

impl GradeWord {
    /// This word, not one.
    fn at(self, word: &str) -> GradeTextError {
        GradeTextError::Word {
            word: word.to_owned(),
            why: self,
        }
    }
}

impl FromStr for Assessment {
    type Err = GradeTextError;
    /// `CONFIDENCE[/LIKELIHOOD]`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (c, l) = match s.split_once('/') {
            Some((c, l)) => (c, Some(l)),
            None => (s, None),
        };
        let confidence = Confidence::parse(c).ok_or_else(|| GradeWord::Confidence.at(c))?;
        let likelihood = l
            .map(|l| Likelihood::parse(l).ok_or_else(|| GradeWord::Likelihood.at(l)))
            .transpose()?;
        Ok(RawAssessment {
            confidence,
            likelihood,
        }
        .try_into()?)
    }
}

/// A grade: an assessment and the point at which it comes back for review.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawGrade", into = "RawGrade")]
pub struct Grade {
    /// Confidence and likelihood.
    pub assessment: Assessment,
    /// When the grade comes back for review.
    pub review: Point,
}

#[derive(Serialize, Deserialize)]
struct RawGrade {
    confidence: Confidence,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    likelihood: Option<Likelihood>,
    review: Point,
}

impl TryFrom<RawGrade> for Grade {
    type Error = LikelihoodBelowHigh;
    fn try_from(raw: RawGrade) -> Result<Self, Self::Error> {
        let assessment = RawAssessment {
            confidence: raw.confidence,
            likelihood: raw.likelihood,
        }
        .try_into()?;
        Ok(Grade {
            assessment,
            review: raw.review,
        })
    }
}

impl From<Grade> for RawGrade {
    fn from(g: Grade) -> Self {
        RawGrade {
            confidence: g.assessment.confidence(),
            likelihood: g.assessment.likelihood(),
            review: g.review,
        }
    }
}

impl FromStr for Grade {
    type Err = GradeTextError;
    /// `CONFIDENCE[/LIKELIHOOD]@YYYY-MM-DD`.
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (a, p) = s.split_once('@').ok_or(GradeTextError::Point)?;
        let date: jiff::civil::Date = p.parse().map_err(|_| GradeTextError::Point)?;
        Ok(Grade {
            assessment: a.parse()?,
            review: Point::Date(date),
        })
    }
}

/// Find each object in a raw JSON file that pairs a likelihood with a confidence below high.
/// Returns the JSON pointer of each, so the error names where it is.
pub fn likelihoods_below_high(value: &serde_json::Value) -> Vec<String> {
    let mut found = Vec::new();
    walk(value, String::new(), &mut found);
    found
}

fn walk(value: &serde_json::Value, at: String, found: &mut Vec<String>) {
    match value {
        serde_json::Value::Object(map) => {
            let confidence = map
                .get("confidence")
                .and_then(|c| c.as_str())
                .and_then(Confidence::parse);
            let has_likelihood = map.get("likelihood").is_some_and(|l| !l.is_null());
            if let Some(c) = confidence
                && has_likelihood
                && c < Confidence::High
            {
                found.push(if at.is_empty() {
                    "/".to_owned()
                } else {
                    at.clone()
                });
            }
            for (k, v) in map {
                walk(v, format!("{at}/{k}"), found);
            }
        }
        serde_json::Value::Array(items) => {
            for (i, v) in items.iter().enumerate() {
                walk(v, format!("{at}/{i}"), found);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_likelihood_below_high_confidence_does_not_read() {
        let text =
            r#"{"confidence":"medium","likelihood":"likely","review":{"date":"2027-01-01"}}"#;
        let err = serde_json::from_str::<Grade>(text).unwrap_err();
        assert!(err.to_string().contains("needs high confidence"), "{err}");
        assert!("low/likely@2027-01-01".parse::<Grade>().is_err());
    }

    #[test]
    fn a_likelihood_at_high_confidence_reads() {
        let g: Grade = "high/very_likely@2027-01-01".parse().unwrap();
        assert_eq!(g.assessment, Assessment::High(Some(Likelihood::VeryLikely)));
        let back: Grade = serde_json::from_str(&serde_json::to_string(&g).unwrap()).unwrap();
        assert_eq!(back, g);
    }

    #[test]
    fn a_fall_in_either_measure_is_a_fall() {
        let a = |s: &str| s.parse::<Assessment>().unwrap();
        assert!(a("medium").fell_from(a("high")));
        assert!(a("high").fell_from(a("high/likely")));
        assert!(a("high/likely").fell_from(a("high/very_likely")));
        assert!(a("very_high").fell_from(a("high/likely")));
        assert!(!a("high/very_likely").fell_from(a("high/likely")));
    }

    #[test]
    fn raw_scan_finds_a_nested_bad_grade() {
        let v: serde_json::Value = serde_json::from_str(
            r#"{"serves":{"GROUP-901":{"grade":{"confidence":"low","likelihood":"likely"}}}}"#,
        )
        .unwrap();
        assert_eq!(
            likelihoods_below_high(&v),
            vec!["/serves/GROUP-901/grade".to_owned()]
        );
    }
}
