#!/usr/bin/env bash
# Writes licenses.json, the crate licenses the credits page shows, with
# cargo-about from the dev shell. Run from the repo root after changing
# dependencies; the licenses test fails until it is rerun.
set -euo pipefail

out=crates/rivet-app/credits/licenses.json
raw="$(mktemp)"
trap 'rm -f "$raw"' EXIT

cargo about generate --format json --output-file "$raw"
jq '[.licenses[] | {
  id,
  name,
  text,
  crates: [.used_by[].crate | {name, version, repository}] | unique_by(.name + " " + .version)
}]' "$raw" >"$out"
