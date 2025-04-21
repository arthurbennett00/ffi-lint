#!/bin/sh
# ci.sh — the lint as a CI job.
#
# Run on every PR that touches a file with
# #[no_mangle]. The manifest is committed next to
# the source; a new export without a manifest
# update is an error (see check.rs), so the PR
# cannot merge with an unannounced ABI change.
set -eu

for f in $1; do
    case "$f" in
        *.rs) ;;
        *) continue ;;
    esac
    # only files with an actual C surface
    grep -q '#\[no_mangle\]' "$f" || continue
    manifest="${f%.rs}.abi"
    if [ ! -f "$manifest" ]; then
        echo "error: $f has #[no_mangle] but no $manifest"
        exit 1
    fi
    ffi-lint check --src "$f" --manifest "$manifest" || exit 1
done
echo "ffi-lint: clean"
