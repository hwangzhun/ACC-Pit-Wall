#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
target=x86_64-pc-windows-gnu
if [[ -n ${CARGO_TARGET_DIR:-} ]]; then
 export CARGO_TARGET_DIR="$(realpath -m "$CARGO_TARGET_DIR")"
fi
desktop=${CARGO_TARGET_DIR:-src-tauri/target}/$target/release
out=agent/target/delivery-3.1-beta7
mkdir -p "$out"
if [[ ${1:-} != --package-only ]]; then
 npm ci
 npm run build
 # tauri-build 2.5.6 scans this directory with Cargo's nested build layout.
 # The loader for the ZIP is located separately below.
 mkdir -p "$desktop/build/build"
 (cd src-tauri && CARGO_PROFILE_RELEASE_OPT_LEVEL=1 CARGO_PROFILE_RELEASE_STRIP=symbols cargo build --release --target "$target" --features custom-protocol --locked)
fi
loader=$(find "$desktop/build" -path '*/out/x64/WebView2Loader.dll' -print -quit)
test -f "$loader"
python3 - "$desktop/acc-pitwall.exe" "agent/target/$target/release/ACCPitWallAgent.exe" <<'PY'
import sys, hashlib
from pathlib import Path
exe = Path(sys.argv[1]).read_bytes()
for pattern in ["index-*.js", "index-*.css"]:
    asset, = Path("dist/assets").glob(pattern)
    if asset.name.encode() not in exe:
        raise SystemExit(f"Rebuild desktop with current {asset}")
for item in [sys.argv[2], "agent/windows/Bootstrap.ps1", "agent/windows/Install.ps1","agent/windows/Upgrade.ps1","src-tauri/resources/WinSW-x64.exe"]:
    if Path(item).read_bytes() not in exe:
        raise SystemExit(f"Rebuild desktop with current {item}")
if hashlib.sha256(Path("acc-server.zip").read_bytes()).hexdigest() not in Path("agent/protocol.rs").read_text():
    raise SystemExit("ACC package mismatch")
PY
artifact=PitWall-Desktop-3.1.0-beta.7-Windows-x64.zip
zip -j -q -FS "$out/$artifact" "$desktop/acc-pitwall.exe" "$loader" "agent/target/$target/release/PitWallSoak.exe" acc-server.zip agent/SDK.md agent/broadcast_probe.py agent/README.md agent/VERIFICATION.md agent/BETA2-REVIEW.md agent/windows/Soak.ps1 agent/windows/Check-PitWall.cmd agent/windows/Check-SSH-Login.cmd agent/windows/Check-Live-Timing.cmd agent/windows/Watch-Live-Timing.cmd LICENSE src-tauri/resources/LICENSE-WinSW.txt
cd "$out"
unzip -tq "$artifact"
sha256sum "$artifact" > SHA256SUMS
sha256sum -c SHA256SUMS
