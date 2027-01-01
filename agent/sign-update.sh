#!/usr/bin/env bash
# Sign a reviewed Windows release outside Cargo. Never copy the key into the workspace.
set -euo pipefail
cd "$(dirname "$0")"
exe=${1:?usage: sign-update.sh path/to/ACCPitWallAgent.exe}
key=${PITWALL_SIGNING_KEY:-$HOME/.local/share/acc-pitwall/agent-update.pem}
version=$(sed -n 's/^version="\([^"]*\)"/\1/p' Cargo.toml)
test -n "$version" && test "$(head -c2 "$exe")" = MZ || exit 1
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
{ printf 'PitWall-Agent-win64-v1 %s\n' "$version"; cat "$exe"; } > "$tmp/release"
openssl pkeyutl -sign -rawin -inkey "$key" -in "$tmp/release" -out "$tmp/signature"
openssl pkeyutl -verify -rawin -pubin -inkey update-public.pem -in "$tmp/release" -sigfile "$tmp/signature"
cp "$tmp/signature" "$exe.sig"
