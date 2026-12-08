#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
out="$(realpath -m "$1")"
mkdir -p "$out"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
ref=dad7aa1d01efaa408ffa85910e44985a1c5a0b11
git init -q "$tmp/upstream"
git -C "$tmp/upstream" fetch --depth=1 https://github.com/earthonion/GarlicTransfer.git "$ref"
test "$(git -C "$tmp/upstream" rev-parse FETCH_HEAD)" = "$ref"
git -C "$tmp/upstream" archive FETCH_HEAD poc/local_worker | tar -xf - -C "$tmp"
src="$tmp/poc/local_worker"
python3 "$root/Scripts/PrepareLocalHelper.py" "$src"
rm -f "$src/garlic-local-worker.elf"
curl -fL --retry 3 https://github.com/ps5-payload-dev/sdk/releases/download/v0.50/ps5-payload-sdk.zip -o "$tmp/sdk.zip"
echo "2993a69e52fea04a32bf1753318fc60b3f918ab635bdf946870e7d1849557bb2  $tmp/sdk.zip" | sha256sum -c -
unzip -q "$tmp/sdk.zip" -d "$tmp/sdk"
sdk="$(find "$tmp/sdk" -name prospero-clang -type f | head -n 1)"
test -n "$sdk"
sdk="$(dirname "$(dirname "$sdk")")"
export LLVM_CONFIG="$(command -v llvm-config-19)"
test -x "$LLVM_CONFIG"
"$LLVM_CONFIG" --version
clang-19 --version
python3 "$root/NativeHelper/TestOriginalCowTree.py"
python3 -m unittest discover -s "$src/tests" -p 'test_native.py'
make -C "$src" -B PS5_PAYLOAD_SDK="$sdk"
file "$src/garlic-local-worker.elf"
llvm-readelf-19 -h "$src/garlic-local-worker.elf"
cp "$src/garlic-local-worker.elf" "$out/garlic-local-worker-experimental.elf"
cp "$src/LICENSE" "$out/garlic-local-worker-experimental-LICENSE.txt"
cp "$src/GARLICTRANSFER-IOS-PROVENANCE.txt" "$out/garlic-local-worker-experimental-source.txt"
python3 - "$out" <<'PY'
import hashlib,json,pathlib,sys
root=pathlib.Path(sys.argv[1])
p=root/"garlic-local-worker-experimental.elf"
data=p.read_bytes()
assert data[:4]==b"\x7fELF" and 4096<len(data)<2*1024*1024
(root/"garlic-local-worker-experimental.json").write_text(json.dumps({
    "version":"v1.7.5-local-ios3","bytes":len(data),"sha256":hashlib.sha256(data).hexdigest()
},indent=2)+"\n")
PY
rm "$src/garlic-local-worker.elf"
tar -czf "$out/garlic-local-worker-experimental-source.tar.gz" -C "$tmp/poc" local_worker
