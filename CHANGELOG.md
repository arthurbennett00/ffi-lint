# Changelog

## 0.2.0 - 2026-05-18
* gen: write the manifest from the scanned
  surface (committed, like the seam .d.ts);
  the membership check is now a safety net
* the CI runs gen + git diff --exit-code on the
  manifest, so a stale manifest fails the PR

## 0.1.0 - 2025-04-28
* check: documented, manifest, unique codes; ci.sh