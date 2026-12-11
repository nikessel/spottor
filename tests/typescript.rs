//! The built-in TypeScript and JavaScript parser: parts by path, what never drifts and what
//! does, files that do not parse, tests and their names, the default extensions, and the fixed
//! form across upgrades of oxc.
#![expect(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "test helpers fail loudly"
)]

#[expect(
    dead_code,
    reason = "each test crate uses only some of the shared fixtures"
)]
mod fixtures;
#[expect(
    dead_code,
    reason = "each test crate uses only some of the shared support"
)]
mod support;

use spottor::anchor::hash::Format;
use spottor::diag::Code;
use spottor::parse::ecma::{self, Dialect};
use support::{Lab, codes, text};

/// A TypeScript file written the way no formatter leaves it, and Prettier 3.10's output for it.
const LOCK: &str = include_str!("fixtures/ecma/lock.ts");
const LOCK_PRETTIER: &str = include_str!("fixtures/ecma/lock.prettier.ts");
const LOCK_TEST: &str = include_str!("fixtures/ecma/lock.test.ts");
const LOCK_TEST_PRETTIER: &str = include_str!("fixtures/ecma/lock.test.prettier.ts");
const VIEW: &str = include_str!("fixtures/ecma/view.jsx");
const VIEW_PRETTIER: &str = include_str!("fixtures/ecma/view.prettier.jsx");

fn lab() -> Lab {
    let lab = Lab::new();
    lab.write("src/lock.ts", LOCK);
    lab.write("tests/lock.test.ts", LOCK_TEST);
    lab.write("src/view.jsx", VIEW);
    lab.commit();
    lab
}

fn anchor_all(lab: &Lab, sels: &[&str]) {
    let mut args = Vec::new();
    for s in sels {
        args.extend(["--impl", s]);
    }
    let o = lab.anchor(&args);
    assert!(o.status.success(), "{}", text(&o));
    assert_eq!(lab.content_diags(), vec![]);
}

#[test]
fn a_typescript_part_is_found_by_its_path_within_the_file() {
    let lab = lab();
    for sel in [
        "src/lock.ts::Held",
        "src/lock.ts::Mode",
        "src/lock.ts::State",
        "src/lock.ts::State::Held",
        "src/lock.ts::acquire",
        "src/lock.ts::release",
        "src/lock.ts::retries",
        "src/lock.ts::backoff",
        "src/lock.ts::Lock",
        "src/lock.ts::Lock::path",
        "src/lock.ts::Lock::#since",
        "src/lock.ts::Lock::constructor",
        "src/lock.ts::Lock::held",
        "src/lock.ts::Locks",
        "src/lock.ts::Locks::all",
        "src/lock.ts::Locks::count",
        "src/lock.ts::default",
        "src/view.jsx::View",
    ] {
        let o = lab.anchor(&["--impl", sel]);
        assert!(o.status.success(), "{sel}: {}", text(&o));
    }
    // Nothing inside a function has a path.
    let o = lab.anchor(&["--impl", "src/lock.ts::acquire::handle"]);
    assert!(text(&o).contains("has no part"), "{}", text(&o));
    assert_eq!(lab.content_diags(), vec![]);
}

#[test]
fn a_prettier_run_is_never_drift() {
    let lab = lab();
    anchor_all(
        &lab,
        &[
            "src/lock.ts::Held",
            "src/lock.ts::Mode",
            "src/lock.ts::State",
            "src/lock.ts::acquire",
            "src/lock.ts::release",
            "src/lock.ts::retries",
            "src/lock.ts::backoff",
            "src/lock.ts::Lock",
            "src/lock.ts::Locks",
            "src/lock.ts::default",
            "tests/lock.test.ts::Lock::acquires twice",
            "src/view.jsx::View",
            "src/view.jsx::style",
            "src/view.jsx::label",
        ],
    );
    lab.write("src/lock.ts", LOCK_PRETTIER);
    lab.write("tests/lock.test.ts", LOCK_TEST_PRETTIER);
    lab.write("src/view.jsx", VIEW_PRETTIER);
    assert_eq!(lab.content_diags(), vec![]);
}

#[test]
fn a_comment_change_in_typescript_is_never_drift() {
    let lab = lab();
    anchor_all(&lab, &["src/lock.ts::release"]);
    lab.write(
        "src/lock.ts",
        &LOCK
            .replace(
                "export const release",
                "/** Lets go. */\nexport const release",
            )
            .replace("close() ;", "close() /* now */ ;")
            .replace("export let retries", "// Tries.\nexport let retries"),
    );
    assert_eq!(lab.content_diags(), vec![]);
    lab.write("src/lock.ts", &LOCK.replace("close()", "close(1)"));
    assert_eq!(codes(&lab.content_diags()), vec![Code::AnchorDrift]);
}

#[test]
fn a_change_to_jsx_or_template_text_is_drift() {
    for (from, to) in [
        ("<b>Welcome</b>", "<b>Welcome!</b>"),
        ("Hello,   {name}", "Hi,   {name}"),
        ("`${n} items`", "`${n} things`"),
    ] {
        let lab = lab();
        anchor_all(&lab, &["src/view.jsx::View", "src/view.jsx::label"]);
        lab.write("src/view.jsx", &VIEW.replace(from, to));
        assert_eq!(
            codes(&lab.content_diags()),
            vec![Code::AnchorDrift],
            "{from} -> {to}"
        );
    }
    // A template Prettier formats as CSS is not text that is shown.
    let lab = lab();
    anchor_all(&lab, &["src/view.jsx::style"]);
    lab.write(
        "src/view.jsx",
        &VIEW.replace(".view { color: red; }`", ".view {color:red}`"),
    );
    assert_eq!(lab.content_diags(), vec![]);
}

#[test]
fn a_type_change_is_drift() {
    let lab = lab();
    anchor_all(&lab, &["src/lock.ts::release", "src/lock.ts::Held"]);
    lab.write(
        "src/lock.ts",
        &LOCK.replace("(lock : Lock)", "(lock : Lock | null)"),
    );
    assert_eq!(codes(&lab.content_diags()), vec![Code::AnchorDrift]);
}

#[test]
fn a_typescript_file_that_does_not_parse_makes_its_anchors_unreadable() {
    let lab = lab();
    anchor_all(&lab, &["src/lock.ts::release"]);
    lab.write(
        "src/lock.ts",
        &LOCK.replace("(lock : Lock)", "((lock : Lock)"),
    );
    let d = lab.content_diags();
    assert_eq!(codes(&d), vec![Code::UnreadableAnchor], "{d:#?}");
    assert!(d[0].message.contains("does not parse"), "{}", d[0].message);
}

#[test]
fn a_call_of_it_or_test_is_a_test() {
    let lab = lab();
    let why = "It shows only when it runs.";
    for sel in [
        "test:tests/lock.test.ts::Lock::acquires twice",
        "test:tests/lock.test.ts::Lock::releases",
        "test:tests/lock.test.ts::adds %i",
    ] {
        let o = lab.anchor(&["--enforcer", sel, "--why", why]);
        assert!(o.status.success(), "{sel}: {}", text(&o));
    }
    let o = lab.anchor(&[
        "--enforcer",
        "test:tests/lock.test.ts::helper",
        "--why",
        why,
    ]);
    assert_eq!(o.status.code(), Some(2));
    assert!(text(&o).contains("is not a test"), "{}", text(&o));
}

#[test]
fn a_test_call_is_named_by_the_describe_calls_around_it() {
    let parts = ecma::parts(LOCK_TEST, Dialect::Ts).unwrap();
    let tests: Vec<String> = parts
        .iter()
        .filter(|p| p.test)
        .map(spottor::parse::Part::display_path)
        .collect();
    assert_eq!(
        tests,
        [
            "Lock::acquires twice",
            "Lock::releases",
            "Lock::with %i::handles ${n}",
            "adds %i",
        ]
    );
}

#[test]
fn a_test_name_that_is_not_a_plain_string_is_named_as_written() {
    let lab = lab();
    let why = "It shows only when it runs.";
    let o = lab.anchor(&[
        "--enforcer",
        "test:tests/lock.test.ts::Lock::with %i::handles ${n}",
        "--why",
        why,
    ]);
    assert!(o.status.success(), "{}", text(&o));
}

#[test]
fn typescript_and_javascript_are_read_by_default() {
    let lab = Lab::new();
    let typed = "export const A = (x: number) => x\n";
    let jsx = "export const A = () => <p>a</p>\n";
    for (ext, body) in [
        ("ts", typed),
        ("tsx", jsx),
        ("mts", typed),
        ("cts", typed),
        ("js", jsx),
        ("jsx", jsx),
        ("mjs", jsx),
        ("cjs", "const A = () => <p>a</p>\nmodule.exports = { A }\n"),
    ] {
        lab.write(&format!("src/a.{ext}"), body);
    }
    lab.commit();
    for ext in ["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"] {
        let sel = format!("src/a.{ext}::A");
        let o = lab.anchor(&["--impl", &sel]);
        assert!(o.status.success(), "{sel}: {}", text(&o));
    }
    // The configuration can still map an extension to bytes.
    lab.write("spottor.toml", "[parsers]\nts = \"bytes\"\n");
    lab.write("src/b.ts", "export const B = 1\n");
    let o = lab.anchor(&["--impl", "src/b.ts::B"]);
    assert!(text(&o).contains("read as bytes"), "{}", text(&o));
}

/// The fixed form of every part of the fixtures, pinned: an upgrade of oxc that changes the
/// ESTree form changes this digest, and needs a new `ECMA_FORM` in `src/parse/cache.rs`.
#[test]
fn the_fixed_form_is_unchanged() {
    let mut all = String::new();
    for (src, dialect) in [
        (LOCK, Dialect::Ts),
        (LOCK_TEST, Dialect::Ts),
        (VIEW, Dialect::Jsx),
    ] {
        for p in ecma::parts(src, dialect).unwrap() {
            all.push_str(&format!(
                "{} {} {}-{} {}\n",
                p.display_path(),
                p.test,
                p.first_line,
                p.last_line,
                p.id(Format::Sha1).hex()
            ));
        }
    }
    assert_eq!(
        Format::Sha1.blob(all.as_bytes()).hex(),
        "5e24d902f08860a8ee0bbe7b55150c22d817156d",
        "{all}"
    );
}
