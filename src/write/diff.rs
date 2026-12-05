//! A unified diff of two texts, for `--dry-run`.

use std::fmt::Write as _;

const CONTEXT: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Op {
    Same,
    Del,
    Add,
}

/// The line-by-line edit script from `a` to `b` (longest common subsequence).
fn script<'a>(a: &[&'a str], b: &[&'a str]) -> Vec<(Op, &'a str)> {
    let (n, m) = (a.len(), b.len());
    let mut lcs = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i][j] = if a[i] == b[j] {
                lcs[i + 1][j + 1] + 1
            } else {
                lcs[i + 1][j].max(lcs[i][j + 1])
            };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    while i < n || j < m {
        if i < n && j < m && a[i] == b[j] {
            out.push((Op::Same, a[i]));
            i += 1;
            j += 1;
        } else if i < n && (j == m || lcs[i + 1][j] >= lcs[i][j + 1]) {
            out.push((Op::Del, a[i]));
            i += 1;
        } else {
            out.push((Op::Add, b[j]));
            j += 1;
        }
    }
    out
}

/// A unified diff from `old` to `new`, labelled with `path`; empty when they are equal.
pub fn unified(path: &str, old: Option<&str>, new: Option<&str>) -> String {
    let a: Vec<&str> = old.map_or_else(Vec::new, |t| t.lines().collect());
    let b: Vec<&str> = new.map_or_else(Vec::new, |t| t.lines().collect());
    let ops = script(&a, &b);
    if ops.iter().all(|(op, _)| *op == Op::Same) && old.is_some() == new.is_some() {
        return String::new();
    }
    let mut out = String::new();
    let from = if old.is_some() {
        format!("a/{path}")
    } else {
        "/dev/null".to_owned()
    };
    let to = if new.is_some() {
        format!("b/{path}")
    } else {
        "/dev/null".to_owned()
    };
    let _ = writeln!(out, "--- {from}\n+++ {to}");
    let changed: Vec<usize> = ops
        .iter()
        .enumerate()
        .filter(|(_, (op, _))| *op != Op::Same)
        .map(|(i, _)| i)
        .collect();
    let mut k = 0;
    while k < changed.len() {
        let start = changed[k].saturating_sub(CONTEXT);
        let mut end = (changed[k] + CONTEXT + 1).min(ops.len());
        while k + 1 < changed.len() && changed[k + 1] <= end + CONTEXT {
            k += 1;
            end = (changed[k] + CONTEXT + 1).min(ops.len());
        }
        let (mut a_line, mut b_line) = (1, 1);
        for (op, _) in &ops[..start] {
            match op {
                Op::Same => {
                    a_line += 1;
                    b_line += 1;
                }
                Op::Del => a_line += 1,
                Op::Add => b_line += 1,
            }
        }
        let hunk = &ops[start..end];
        let a_len = hunk.iter().filter(|(op, _)| *op != Op::Add).count();
        let b_len = hunk.iter().filter(|(op, _)| *op != Op::Del).count();
        let a_start = if a_len == 0 { a_line - 1 } else { a_line };
        let b_start = if b_len == 0 { b_line - 1 } else { b_line };
        let _ = writeln!(out, "@@ -{a_start},{a_len} +{b_start},{b_len} @@");
        for (op, line) in hunk {
            let sign = match op {
                Op::Same => ' ',
                Op::Del => '-',
                Op::Add => '+',
            };
            let _ = writeln!(out, "{sign}{line}");
        }
        k += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_changed_line_shows_as_removed_and_added() {
        let d = unified("x.json", Some("a\nb\nc\n"), Some("a\nB\nc\n"));
        assert_eq!(
            d,
            "--- a/x.json\n+++ b/x.json\n@@ -1,3 +1,3 @@\n a\n-b\n+B\n c\n"
        );
    }

    #[test]
    fn a_new_file_diffs_from_dev_null() {
        let d = unified("n.json", None, Some("{}\n"));
        assert_eq!(d, "--- /dev/null\n+++ b/n.json\n@@ -0,0 +1,1 @@\n+{}\n");
        assert_eq!(unified("s", Some("same\n"), Some("same\n")), "");
    }
}
