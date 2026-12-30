#!/usr/bin/env bash
# Puts the files of one platform in the GitHub release of RELEASE_TAG, without
# waiting for the other platforms: GitHub can take hours to find a Mac.
#   RELEASE_TAG=v1.2.3 GH_REPO=owner/repo publish-release.sh <folder>
set -euo pipefail

folder="$1"
version="${RELEASE_TAG#v}"
notes=".github/release-notes/${RELEASE_TAG}.md"
body="$(mktemp)"

# The network of a runner can fail for a moment.
again() {
  local try
  for try in 1 2 3 4; do
    "$@" && return 0
    [ "$try" -eq 4 ] || sleep $((try * ${PAUSE:-10}))
  done
  return 1
}

names() { again gh release view "$RELEASE_TAG" --json assets --jq '.assets[].name'; }

# The platforms that have no file yet.
waiting() {
  local listed="$1" left=() platform file
  while read -r platform file; do
    grep -qxF "GarlicTransferEnhanced-$version-$file" <<< "$listed" || left+=("$platform")
  done <<'END'
Windows Windows-Setup-x64.exe
Linux Linux-x64.AppImage
Chromebook-ARM Chromebook-RaspberryPi-arm64.deb
macOS macOS-universal.dmg
Android Android.apk
iOS ios-unsigned.ipa
END
  local IFS=,
  echo "${left[*]-}" | sed 's/,/, /g'
}

# The notes of the version, then the credits. While a platform is missing, a
# line at the top says so.
write_notes() {
  : > "$body"
  if [ -n "$1" ]; then
    printf '> **Still being built: %s.** The files are added here as soon as they are ready.\n\n' "$1" >> "$body"
  fi
  cat "$notes" >> "$body"
  printf '\n\n' >> "$body"
  cat .github/release-notes/credits.md >> "$body"
  again gh release edit "$RELEASE_TAG" --title "$RELEASE_TAG" --notes-file "$body" > /dev/null
}

# The app shows the "### In short" section in its update window.
grep -q '^### In short' "$notes" || { echo "::error::$notes is missing or has no '### In short' section"; exit 1; }
files=("$folder"/GarlicTransferEnhanced-*)
[ -e "${files[0]}" ] || { echo "::error::No file to publish in $folder"; exit 1; }
for list in "$folder"/latest*.yml "$folder"/altstore-source.json; do
  if [ -e "$list" ]; then files+=("$list"); fi
done

# Two platforms can end at the same time: the other one may have created it.
if ! gh release view "$RELEASE_TAG" > /dev/null 2>&1; then
  gh release create "$RELEASE_TAG" --verify-tag --title "$RELEASE_TAG" --notes-file "$notes" \
    || again gh release view "$RELEASE_TAG" > /dev/null
fi
# The iPhone app looks for its update under the old name: only the name shown on the
# page changes. Its next versions know both (ios/Sources/GarlicCore/AppUpdateCheck.swift).
again gh release upload "$RELEASE_TAG" "${files[@]/%-ios-unsigned.ipa/-ios-unsigned.ipa#GarlicTransferEnhanced-$version-iPhone-iPad.ipa}" --clobber

# SideStore and AltStore read altstore-source.json in the latest release. Until
# the iOS app is there, they keep the file of the release before.
if ! names | grep -qx 'altstore-source.json'; then
  before="$(gh release list --exclude-drafts --exclude-pre-releases --limit 10 --json tagName --jq '.[].tagName' | grep -vxF "$RELEASE_TAG" | head -n 1 || true)"
  kept="$(mktemp -d)"
  if [ -n "$before" ] && gh release download "$before" --pattern altstore-source.json --dir "$kept"; then
    # Not --clobber: the real one may have come in the meantime.
    gh release upload "$RELEASE_TAG" "$kept/altstore-source.json" || true
  fi
fi

# Again if a file of another platform came while the notes were written.
listed="$(names)"
for _ in 1 2 3 4 5; do
  left="$(waiting "$listed")"
  write_notes "$left"
  sleep "${PAUSE:-10}"
  listed="$(names)"
  [ "$(waiting "$listed")" != "$left" ] || break
done
echo "Published: ${files[*]##*/}"
echo "Still missing: ${left:-nothing}"
