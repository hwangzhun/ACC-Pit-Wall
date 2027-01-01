#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
target=x86_64-pc-windows-gnu
if [[ -n ${CARGO_TARGET_DIR:-} ]]; then
 export CARGO_TARGET_DIR="$(realpath -m "$CARGO_TARGET_DIR")"
fi
desktop=${CARGO_TARGET_DIR:-src-tauri/target}/$target/release
agent_dir=$(realpath -m "${PITWALL_AGENT_TARGET_DIR:-agent/target}")
export PITWALL_AGENT_TARGET_DIR="$agent_dir"
binary="$agent_dir/$target/release/ACCPitWallAgent.exe"
app_version=$(python3 -c 'import json; print(json.load(open("package.json"))["version"])')
out=${PITWALL_DELIVERY_DIR:-agent/target/delivery-$app_version}
mkdir -p "$out"
if [[ ${1:-} != --package-only ]]; then
 npm ci
 npm run build
 (cd agent && cargo build --workspace --release --locked --target "$target" --target-dir "$agent_dir")
 if [[ -n ${PITWALL_SIGNING_KEY:-} ]]; then bash agent/sign-update.sh "$binary"; fi
 # tauri-build 2.5.6 scans this directory with Cargo's nested build layout.
 # The loader for the ZIP is located separately below.
 mkdir -p "$desktop/build/build"
 (cd src-tauri && PITWALL_PREBUILT_AGENT=1 CARGO_PROFILE_RELEASE_OPT_LEVEL=1 CARGO_PROFILE_RELEASE_STRIP=symbols cargo build --release --target "$target" --features custom-protocol --locked)
fi
loader=$(find "$desktop/build" -path '*/out/x64/WebView2Loader.dll' -print -quit)
test -f "$loader"
python3 - "$desktop/acc-pitwall.exe" "$binary" "$out" "$loader" "$app_version" <<'PY'
import sys, hashlib, subprocess, tempfile, zipfile, re
from pathlib import Path
out, loader, app_version = Path(sys.argv[3]), Path(sys.argv[4]), sys.argv[5]
exe = Path(sys.argv[1]).read_bytes()
for field in ("FileVersion", "ProductVersion"):
    # Windows string resources align their values on a DWORD boundary.
    if not any((field + pad + app_version + "\0").encode("utf-16le") in exe
               for pad in ("\0", "\0\0")):
        raise SystemExit(f"Desktop {field} does not match {app_version}")
for pattern in ["index-*.js", "index-*.css"]:
    asset, = Path("dist/assets").glob(pattern)
    if asset.name.encode() not in exe:
        raise SystemExit(f"Rebuild desktop with current {asset}")
for item in [sys.argv[2], "agent/windows/Bootstrap.ps1", "agent/windows/Install.ps1", "agent/windows/Upgrade.ps1", sys.argv[2]+".sig","src-tauri/resources/WinSW-x64.exe"]:
    if Path(item).read_bytes() not in exe:
        raise SystemExit(f"Rebuild desktop with current {item}")
if hashlib.sha256(Path("acc-server.zip").read_bytes()).hexdigest() not in Path("agent/protocol.rs").read_text():
    raise SystemExit("ACC package mismatch")
binary = Path(sys.argv[2]).read_bytes()
version = re.search(r'^version="([^"]+)"', Path('agent/Cargo.toml').read_text(), re.M)[1]
with tempfile.NamedTemporaryFile() as release:
    release.write(f"PitWall-Agent-win64-v1 {version}\n".encode()+binary)
    release.flush()
    subprocess.run(["openssl","pkeyutl","-verify","-rawin","-pubin","-inkey","agent/update-public.pem","-in",release.name,"-sigfile",sys.argv[2]+".sig"], check=True)
script = Path("agent/windows/Upgrade.ps1").read_bytes()
launcher = Path("agent/windows/Migrate-Agent.cmd").read_text().replace("@AGENT_HASH@",hashlib.sha256(binary).hexdigest()).replace("@SCRIPT_HASH@",hashlib.sha256(script).hexdigest())
name = f"PitWall-Agent-{version}-Win64-Migration"
migration = out / (name + ".zip")
with zipfile.ZipFile(migration,"w",compression=zipfile.ZIP_DEFLATED) as z:
    z.writestr(name+"/Migrate-Agent.cmd",launcher.replace("\n","\r\n"))
    z.writestr(name+"/Upgrade.ps1",script)
    z.writestr(name+"/ACCPitWallAgent.exe",binary)
    z.write("LICENSE",name+"/LICENSE")

# Keep relative documentation links usable in the extracted portable release.
artifact = out / f"ACC-Pitwall-{app_version}-Win64.zip"
files = {
    "acc-pitwall.exe": Path(sys.argv[1]),
    "WebView2Loader.dll": loader,
    migration.name: migration,
    "agent/Check-PitWall.cmd": Path("agent/windows/Check-PitWall.cmd"),
}
for path in (
    "acc-server.zip", "LICENSE", "README.md", "agent/README.md",
    "Entrylist_CSV_Guide.md", "entrylist_sample.csv", "id_reference.md",
    "src/assets/logo-horizontal-black.svg", "src/assets/logo-horizontal-white.svg",
    "src-tauri/resources/LICENSE-WinSW.txt",
):
    files[path] = Path(path)
with zipfile.ZipFile(artifact, "w", compression=zipfile.ZIP_DEFLATED) as z:
    for relative, source in files.items():
        z.write(source, f"{artifact.stem}/{relative}")

checksums = []
for archive in (artifact, migration):
    with zipfile.ZipFile(archive) as z:
        bad = z.testzip()
        if bad:
            raise SystemExit(f"CRC check failed for {bad}")
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    checksums.append(f"{digest}  {archive.name}\n")
    (out / (archive.name + ".sha256")).write_text(checksums[-1])
    print(f"{archive}  SHA256 {digest}")
(out / "SHA256SUMS").write_text("".join(checksums))
PY
cd "$out"
sha256sum -c SHA256SUMS
