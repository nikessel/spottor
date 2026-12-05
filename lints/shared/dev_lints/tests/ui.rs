//! Every `ui/<lint>/*.rs` fixture of `dev_lints`, run through the dylint driver with the lint its
//! directory names. `scripts/test.sh` builds the library and driver and exports where they are.
use std::path::Path;

#[test]
fn ui_fixtures_fire_exactly_where_marked() {
    fixture_harness::run_ui_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("ui"));
}
