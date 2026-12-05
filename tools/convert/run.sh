#!/bin/sh
# Convert the spec once: toulmin 0.6.0's docs/spec/ to spottor's format.
# Usage: tools/convert/run.sh OUTPUT_DIR NOTES_FILE CONFIG_FILE [CORE_TERMS]
# CORE_TERMS: toulmin 0.6.0's built-in terms (default: its source, /root/toulmin-old).
# OUTPUT_DIR replaces docs/spec/; CONFIG_FILE is the new spottor.toml for the repository root.
# The input must be committed: dates and the baseline come from git.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
(cd "$here" && cargo remote build --release)
# cargo remote puts the binary in the checkout's target/host; a local cargo in the package's own.
bin="$root/target/host/release/spottor-convert"
[ -x "$bin" ] || bin="$here/target/release/spottor-convert"
"$bin" \
  --input "$root/docs/spec" \
  --data "$here/data" \
  --output "$1" \
  --notes "$2" \
  --config "$3" \
  --core-terms "${4:-/root/toulmin-old/src/core_terms.json}"
