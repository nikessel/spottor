//! A unified diff of two texts, for `--dry-run`.

use std::fmt::Write as _;

const CONTEXT: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Op {
    Same,
    Del,
    Add,
}

/// The longest-common-subsequence table of two line lists.
struct Lcs(Vec<Vec<usize>>);

impl Lcs {
    fn new(a: &[&str], b: &[&str]) -> Self {
        let mut below = vec![0usize; b.len() + 1];
        let mut rows = Vec::with_capacity(a.len() + 1);
        for x in a.iter().rev() {
            let mut row = vec![0usize; b.len() + 1];
            let mut right = 0;
            let next = below.iter().zip(below.iter().skip(1));
            for ((cell, y), (down, diag)) in row.iter_mut().zip(b).zip(next).rev() {
                right = if x == y { diag + 1 } else { (*down).max(right) };
                *cell = right;
            }
            rows.push(std::mem::replace(&mut below, row));
        }
        rows.push(below);
        rows.reverse();
        Self(rows)
    }

    /// The common-subsequence length of `a[i..]` and `b[j..]`; 0 past the end of either.
    fn at(&self, i: usize, j: usize) -> usize {
        self.0
            .get(i)
            .and_then(|row| row.get(j))
            .copied()
            .unwrap_or(0)
    }
}

/// The line-by-line edit script from `a` to `b` (longest common subsequence).
fn script<'a>(a: &[&'a str], b: &[&'a str]) -> Vec<(Op, &'a str)> {
    let lcs = Lcs::new(a, b);
    let (mut i, mut j, mut out) = (0, 0, Vec::new());
    loop {
        match (a.get(i), b.get(j)) {
            (Some(x), Some(y)) if x == y => {
                out.push((Op::Same, *x));
                i += 1;
                j += 1;
            }
            (Some(x), y) if y.is_none() || lcs.at(i + 1, j) >= lcs.at(i, j + 1) => {
                out.push((Op::Del, *x));
                i += 1;
            }
            (_, Some(y)) => {
                out.push((Op::Add, *y));
                j += 1;
            }
            (_, None) => break,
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
    // Changed lines whose context would touch or overlap share one hunk.
    let mut hunks: Vec<(usize, usize)> = Vec::new();
    for (c, _) in ops
        .iter()
        .enumerate()
        .filter(|(_, (op, _))| *op != Op::Same)
    {
        let end = (c + CONTEXT + 1).min(ops.len());
        match hunks.last_mut() {
            Some((_, last)) if c <= *last + CONTEXT => *last = end,
            _ => hunks.push((c.saturating_sub(CONTEXT), end)),
        }
    }
    for (start, end) in hunks {
        let (mut a_line, mut b_line) = (1, 1);
        for (op, _) in ops.iter().take(start) {
            match op {
                Op::Same => {
                    a_line += 1;
                    b_line += 1;
                }
                Op::Del => a_line += 1,
                Op::Add => b_line += 1,
            }
        }
        let hunk = ops.iter().take(end).skip(start);
        let a_len = hunk.clone().filter(|(op, _)| *op != Op::Add).count();
        let b_len = hunk.clone().filter(|(op, _)| *op != Op::Del).count();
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
