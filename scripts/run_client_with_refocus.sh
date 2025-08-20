#!/usr/bin/env bash
set -euo pipefail

BUNDLE_ID="com.jetbrains.rustrover"

# How many times to retry, and how long to wait between tries
TRIES="${TRIES:-5}"
DELAY="${DELAY:-0.5}"   # seconds

refocus() {
  /usr/bin/osascript -e "tell application id \"$BUNDLE_ID\" to activate" || true
}

# Fire background refocus loop
(
  for i in $(seq 1 "$TRIES"); do
    sleep "$DELAY"
    refocus
  done
) &

# Replace shell with cargo (so bacon can kill it cleanly)
exec cargo run -- client