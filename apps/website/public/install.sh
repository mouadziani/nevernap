#!/bin/sh
set -eu

fail() {
  echo "NeverNap: $1" >&2
  exit 1
}

main() {
  releases=${NEVERNAP_RELEASES:-https://github.com/mouadziani/nevernap/releases}
  apps=${NEVERNAP_APPLICATIONS:-/Applications}
  [ "$(uname -s)" = Darwin ] || fail "This command is for macOS. Other systems: https://nevernap.app/downloads"
  if [ "$(sysctl -n hw.optional.arm64 2>/dev/null || true)" = 1 ]; then arch=aarch64; else arch=x64; fi
  if pgrep -x nevernap-desktop >/dev/null; then
    fail "NeverNap is open. Quit it from its menu, then run this again."
  fi
  [ -w "$apps" ] || fail "You cannot write to $apps. Use an administrator account."

  work=$(mktemp -d)
  trap 'hdiutil detach "$work/disk" >/dev/null 2>&1 || true; rm -rf "$work" "$apps/.NeverNap.new"' EXIT
  trap 'exit 1' HUP INT TERM

  version=$(curl -fsSL "$releases/latest/download/release.json" | sed -n 's/^ *"version": *"\([0-9.]*\)".*/\1/p' | head -n 1)
  [ -n "$version" ] || fail "The latest version could not be found. Try again later."
  file="NeverNap_${version}_$arch.dmg"
  echo "Downloading NeverNap $version"
  curl -fsSL "$releases/download/v$version/SHA256SUMS" -o "$work/SHA256SUMS" || fail "The download failed."
  curl -f -L --progress-bar "$releases/download/v$version/$file" -o "$work/$file" || fail "The download failed."

  expected=$(awk -v file="$file" '$2 == file { print $1 }' "$work/SHA256SUMS")
  actual=$(shasum -a 256 "$work/$file" | cut -d ' ' -f 1)
  [ -n "$expected" ] && [ "$expected" = "$actual" ] || fail "The download does not match its checksum. Nothing was installed."

  hdiutil attach -nobrowse -readonly -mountpoint "$work/disk" "$work/$file" >/dev/null || fail "The download could not be opened."
  rm -rf "$apps/.NeverNap.new"
  ditto "$work/disk/NeverNap.app" "$apps/.NeverNap.new" || fail "NeverNap could not be copied to $apps."
  codesign --verify --deep --strict "$apps/.NeverNap.new" 2>/dev/null || fail "The app is damaged. Nothing was installed."
  if [ -e "$apps/NeverNap.app" ]; then mv "$apps/NeverNap.app" "$work/old.app"; fi
  if ! mv "$apps/.NeverNap.new" "$apps/NeverNap.app"; then
    if [ -e "$work/old.app" ]; then mv "$work/old.app" "$apps/NeverNap.app"; fi
    fail "NeverNap could not be installed."
  fi
  echo "NeverNap $version is installed in $apps."
  [ -n "${NEVERNAP_APPLICATIONS:-}" ] || open "$apps/NeverNap.app"
}

main
