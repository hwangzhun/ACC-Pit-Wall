#!/usr/bin/env bash
# Linux release build: install NSIS 3 and set PITWALL_SIGNING_KEY for the Agent.
# Use --package-only with existing signed Windows builds and matching dist/assets.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v makensis >/dev/null || { echo "Install NSIS 3 (makensis) first" >&2; exit 1; }
version=$(node -p 'require("./package.json").version')
agent_version=$(sed -n 's/^version="\([^"]*\)"/\1/p' agent/Cargo.toml)
[[ $version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ && $agent_version =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]] || {
  echo "Expected stable x.y.z desktop and Agent versions" >&2
  exit 1
}
out=${PITWALL_DELIVERY_DIR:-agent/target/delivery-$version}
stage=$(mktemp -d)
trap 'rm -r -- "$stage"' EXIT
# Reuse the verified payload and migration package without publishing a portable ZIP.
PITWALL_DELIVERY_DIR="$stage" bash agent/package-linux.sh "$@"
base="ACC-Pitwall-$version-Win64"
python3 -m zipfile -e "$stage/$base.zip" "$stage"
cp src-tauri/icons/icon.ico agent/windows/setup.nsi "$stage/"
(
  cd "$stage"
  makensis -V2 -DAPP_VERSION="$version" -DAGENT_VERSION="$agent_version" setup.nsi
  sha256sum "$base-Setup.exe" > "$base-Setup.exe.sha256"
)
mkdir -p "$out"
mv "$stage/$base-Setup.exe" "$stage/$base-Setup.exe.sha256" "$out/"
(cd "$out" && sha256sum -c "$base-Setup.exe.sha256")
echo "$out/$base-Setup.exe"
