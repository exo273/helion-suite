#!/usr/bin/env bash
# Run from a graphical session. Each GSK backend needs a fresh process.
set -euo pipefail
cd "$(dirname "$0")/.."
log=$(mktemp)
trap 'rm -f "$log"' EXIT
cargo rustc --locked --profile test --tests --message-format=json -- -C opt-level=2 >"$log"
bin=$(python3 - "$log" <<'PY'
import json, sys
with open(sys.argv[1]) as stream:
    print(next(row["executable"] for row in map(json.loads, stream)
               if row.get("executable") and row["target"]["name"] == "helion-slides"))
PY
)
for backend in auto gl cairo; do
    if [[ $backend == auto ]]; then
        unset GSK_RENDERER
    else
        export GSK_RENDERER="$backend"
    fi
    "$bin" transition_benchmark --ignored --nocapture
done
