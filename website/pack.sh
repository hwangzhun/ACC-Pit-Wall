#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
node_modules/.bin/vite build website
mkdir -p website/delivery
out=$(mktemp -d)
trap 'rmdir "$out"' EXIT
(
  cd website/dist
  zip -qr "$out/ACC-Pitwall-EdgeOne.zip" .
)
unzip -tq "$out/ACC-Pitwall-EdgeOne.zip"
mv "$out/ACC-Pitwall-EdgeOne.zip" website/delivery/
