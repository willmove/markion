#!/bin/bash
# Give this comparison app its own identity even when launched via Finder.
set -euo pipefail
cd "$(dirname "$0")/../.."
out=${1:-"$HOME/Applications/Markion Phase 7"}
mkdir -p "$out"
out=$(cd "$out" && pwd -P)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
git archive HEAD | tar -x -C "$work"
cd "$work"
# Only rebrand the disposable source copy. The shipping path and the phase-six
# build remain unchanged. The executable itself chooses the independent profile.
for path in src/app/mod.rs src/paths.rs scripts/phase6/build-preview.sh; do
    grep -q 'Markion Preview' "$path"
    sed -i '' -e 's/Markion Preview/Markion Writing/g' \
        -e 's/dev\.markion\.preview/dev.markion.writing/g' "$path"
done
grep -q 'dev.markion.writing' src/app/mod.rs
grep -q 'dev.markion.writing' scripts/phase6/build-preview.sh
scripts/phase6/build-preview.sh "$out"
