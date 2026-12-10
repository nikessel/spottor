#!/bin/sh
# Convert the spec once: toulmin 0.6.0's docs/spec/ to spottor's format.
# Usage: tools/convert/run.sh OUTPUT_DIR NOTES_FILE CONFIG_FILE CORE_TERMS
# CORE_TERMS: toulmin 0.6.0's built-in terms, src/core_terms.json in its source.
# OUTPUT_DIR replaces docs/spec/; CONFIG_FILE is the new spottor.toml for the repository root.
# The input must be committed: dates and the baseline come from git.
# The conversion has been run; the converter is kept as a record and no longer builds against the
# current library.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../.." && pwd)
(cd "$here" && cargo build --release)
"$here/target/release/spottor-convert" \
  --input "$root/docs/spec" \
  --data "$here/data" \
  --output "$1" \
  --notes "$2" \
  --config "$3" \
  --core-terms "$4"
