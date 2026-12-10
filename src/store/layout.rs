//! Where each file of a spec lives, relative to the spec directory.
//!
//! ```text
//! spec.json  dictionary.json  findings.md  code.json
//! needs/NNN.json  non-goals/NNN.json  groups/NNN.json  dimensions/NNN.json  reports/NNN.json (+ .md)
//! check-ins/NNN.json

//! areas/CODE/area.json  dictionary.json  findings.md
//! areas/CODE/{requirements,decisions,questions,assumptions,spikes,reports}/NNN.json
//! .retired/<kind>.json
//! ```

use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};

use crate::model::ItemKind;
use crate::model::id::{AreaCode, ItemId, Number, ReportId};

/// `spec.json`.
pub const SPEC_JSON: &str = "spec.json";
/// `dictionary.json`.
pub const DICTIONARY_JSON: &str = "dictionary.json";
/// `findings.md`.
pub const FINDINGS_MD: &str = "findings.md";
/// `code.json`: the records of anchored code, by selector.
pub const CODE_JSON: &str = "code.json";
/// `area.json`.
pub const AREA_JSON: &str = "area.json";
/// The areas directory.
pub const AREAS_DIR: &str = "areas";
/// The hidden directory of retired items and tombstones.
pub const RETIRED_DIR: &str = ".retired";

/// The directory of a spec-wide kind, if the kind can be spec-wide.
pub fn spec_dir(kind: ItemKind) -> Option<&'static str> {
    match kind {
        ItemKind::Need => Some("needs"),
        ItemKind::NonGoal => Some("non-goals"),
        ItemKind::Group => Some("groups"),
        ItemKind::Dimension => Some("dimensions"),
        ItemKind::Report => Some("reports"),
        ItemKind::CheckIn => Some("check-ins"),
        _ => None,
    }
}

/// The directory of an area kind, if the kind can be in an area.
pub fn area_dir(kind: ItemKind) -> Option<&'static str> {
    match kind {
        ItemKind::Requirement => Some("requirements"),
        ItemKind::Decision => Some("decisions"),
        ItemKind::Question => Some("questions"),
        ItemKind::Assumption => Some("assumptions"),
        ItemKind::Spike => Some("spikes"),
        ItemKind::Report => Some("reports"),
        _ => None,
    }
}

/// The file name of an item number.
pub fn number_file(n: Number) -> String {
    format!("{n}.json")
}

/// Read an item number from a file name `NNN.json`.
pub fn parse_number_file(name: &str) -> Option<Number> {
    let digits = name.strip_suffix(".json")?;
    Number::parse(digits, name).ok()
}

/// The directory of an area.
pub fn area_path(code: &AreaCode) -> PathBuf {
    PathBuf::from(AREAS_DIR).join(code.as_str())
}

/// The areas a spec in `dir` holds: each directory of `areas/` named by a code and holding
/// `area.json`.
///
/// # Errors
///
/// Fails when `areas/` or one of its entries cannot be read.
pub fn held_areas(dir: &Path) -> io::Result<BTreeSet<AreaCode>> {
    let areas = dir.join(AREAS_DIR);
    if !areas.is_dir() {
        return Ok(BTreeSet::new());
    }
    let mut held = BTreeSet::new();
    for entry in std::fs::read_dir(&areas)? {
        let entry = entry?;
        let code = AreaCode::parse(&entry.file_name().to_string_lossy());
        if let Ok(code) = code
            && entry.path().join(AREA_JSON).is_file()
        {
            held.insert(code);
        }
    }
    Ok(held)
}

/// The file of a live item.
pub fn item_path(id: &ItemId) -> PathBuf {
    let file = number_file(id.number());
    let in_area = |area: &AreaCode, dir: &str| area_path(area).join(dir).join(&file);
    match id {
        ItemId::Need(_) => PathBuf::from("needs").join(&file),
        ItemId::NonGoal(_) => PathBuf::from("non-goals").join(&file),
        ItemId::Group(_) => PathBuf::from("groups").join(&file),
        ItemId::Dimension(_) => PathBuf::from("dimensions").join(&file),
        ItemId::Report(ReportId::Spec(_)) => PathBuf::from("reports").join(&file),
        ItemId::Report(ReportId::Area(i)) => in_area(i.area(), "reports"),
        ItemId::Requirement(i) => in_area(i.area(), "requirements"),
        ItemId::Decision(i) => in_area(i.area(), "decisions"),
        ItemId::Question(i) => in_area(i.area(), "questions"),
        ItemId::Assumption(i) => in_area(i.area(), "assumptions"),
        ItemId::Spike(i) => in_area(i.area(), "spikes"),
        ItemId::CheckIn(_) => PathBuf::from("check-ins").join(&file),
    }
}

/// The retired file of a kind.
pub fn retired_path(kind: ItemKind) -> PathBuf {
    PathBuf::from(RETIRED_DIR).join(format!("{}.json", kind.name()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn items_live_where_the_layout_says() {
        let p = |s: &str| item_path(&ItemId::parse(s).unwrap());
        assert_eq!(p("NEED-907"), PathBuf::from("needs/907.json"));
        assert_eq!(p("WONT-901"), PathBuf::from("non-goals/901.json"));
        assert_eq!(p("EV-902"), PathBuf::from("reports/902.json"));
        assert_eq!(
            p("XMPL-R012"),
            PathBuf::from("areas/XMPL/requirements/012.json")
        );
        assert_eq!(p("XMPL-E001"), PathBuf::from("areas/XMPL/reports/001.json"));
        assert_eq!(
            retired_path(ItemKind::NonGoal),
            PathBuf::from(".retired/non-goal.json")
        );
    }
}
