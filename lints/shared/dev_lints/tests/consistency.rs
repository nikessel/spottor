//! The library's bookkeeping: every lint file declares exactly one lint, named after the file and
//! declared `Deny`; `lib.rs` declares its module and calls its `register_lints`; it has a fixture
//! directory; and every fixture directory belongs to a declared lint.
use std::collections::BTreeSet;
use std::path::Path;

/// Modules of `src/` that hold helpers, not lints.
const HELPERS: &[&str] = &["lib"];

fn manifest_dir() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|err| panic!("read {}: {err}", path.display()))
}

fn stems(dir: &Path, want_dirs: bool) -> BTreeSet<String> {
    std::fs::read_dir(dir)
        .unwrap_or_else(|err| panic!("read {}: {err}", dir.display()))
        .map(|entry| entry.unwrap_or_else(|err| panic!("{err}")).path())
        .filter(|path| path.is_dir() == want_dirs)
        .filter(|path| want_dirs || path.extension().is_some_and(|ext| ext == "rs"))
        .filter_map(|path| path.file_stem().and_then(|s| s.to_str()).map(str::to_owned))
        .collect()
}

/// The `(NAME, Level)` pairs of a file's `declare_*_lint!` and `impl_*_lint!` calls.
fn declarations(source: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut rest = source;
    while let Some(at) = rest.find("_lint! {") {
        let (before, after) = rest.split_at(at);
        rest = &after[1..];
        if !before
            .rsplit('\n')
            .next()
            .is_some_and(|line| line.contains("declare_") || line.contains("impl_"))
        {
            continue;
        }
        let body: Vec<&str> = after
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with("///"))
            .skip(1)
            .take(2)
            .collect();
        let name = body
            .first()
            .and_then(|line| line.strip_prefix("pub "))
            .map(|name| name.trim_end_matches(',').to_owned())
            .unwrap_or_default();
        let level = body
            .get(1)
            .map(|l| l.trim_end_matches(',').to_owned())
            .unwrap_or_default();
        found.push((name, level));
    }
    found
}

#[test]
fn every_lint_is_declared_deny_registered_and_has_fixtures() {
    let src = manifest_dir().join("src");
    let lib = read(&src.join("lib.rs"));
    let ui_dirs: BTreeSet<String> = stems(&manifest_dir().join("ui"), true)
        .into_iter()
        .filter(|name| name != "auxiliary")
        .collect();
    let mut problems = Vec::new();
    let mut lints = BTreeSet::new();
    for module in stems(&src, false) {
        if HELPERS.contains(&module.as_str()) {
            continue;
        }
        let declared = declarations(&read(&src.join(format!("{module}.rs"))));
        if declared.is_empty() {
            // A helper module of the library, not a lint.
            continue;
        }
        if declared.len() != 1 {
            problems.push(format!(
                "{module}.rs declares {} lints, not one",
                declared.len()
            ));
        }
        for (name, level) in declared {
            let lint = name.to_lowercase();
            if lint != module {
                problems.push(format!(
                    "{module}.rs declares `{name}`, not `{}`",
                    module.to_uppercase()
                ));
            }
            if level != "Deny" {
                problems.push(format!("`{lint}` is declared `{level}`, not `Deny`"));
            }
            lints.insert(lint);
        }
        if !lib.contains(&format!("mod {module};")) {
            problems.push(format!("lib.rs does not declare `mod {module};`"));
        }
        if !lib.contains(&format!("{module}::register_lints(sess, lint_store);")) {
            problems.push(format!("lib.rs does not call `{module}::register_lints`"));
        }
    }
    problems.extend(
        lints
            .difference(&ui_dirs)
            .map(|lint| format!("`{lint}` has no ui/{lint}/")),
    );
    problems.extend(
        ui_dirs
            .difference(&lints)
            .map(|dir| format!("ui/{dir}/ names no declared lint")),
    );
    assert!(lints.len() > 0, "no lint declared in {}", src.display());
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
