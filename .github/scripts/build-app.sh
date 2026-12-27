#!/usr/bin/env bash
# npx tauri build, asked again when a tool could not be downloaded: the bundler
# gets AppRun, linuxdeploy and NSIS from GitHub, which can answer 502 for a
# moment (v0.6.5 on Linux). Any other error stops at once. The app is already
# compiled then: another try only takes seconds.
#   build-app.sh [options of tauri build]
set -uo pipefail

log="$(mktemp)"
for try in 1 2 3 4; do
  npx tauri build "$@" 2>&1 | tee "$log"
  status=${PIPESTATUS[0]}
  [ "$status" -eq 0 ] && exit 0
  # Only the last lines: they hold the error.
  tail -n 15 "$log" | grep -qiE 'http status: (429|5[0-9][0-9])|timed? ?out|connection (reset|refused|closed)|dns error|failed to (download|lookup)|error sending request' || exit "$status"
  [ "$try" -lt 4 ] || break
  echo "::warning::A download failed (try $try of 4): again in $((try * ${PAUSE:-30})) s"
  sleep $((try * ${PAUSE:-30}))
done
exit "$status"
