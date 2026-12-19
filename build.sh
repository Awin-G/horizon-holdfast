#!/usr/bin/env bash
# Stage Holdfast into the local Horizon checkout and build the native .hmod.
# A local build uses the prepared SDK's slices (default ~/.cache/horizon-sdk);
# the launcher builds the same source against its own signed SDK.
set -euo pipefail
here="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd -- "$here/../.." && pwd)"
horizon="$root/Horizon"
export HORIZON_PREBUILT_SDK="${HORIZON_PREBUILT_SDK:-$HOME/.cache/horizon-sdk}"
export RUSTUP_TOOLCHAIN="${HORIZON_RUST_TOOLCHAIN:-1.99.1}"

stage="$horizon/.local/holdfast-build"
rm -rf "$stage"
mkdir -p "$stage"
cp -a "$here/horizon-mod.toml" "$here/Cargo.toml" "$here/src" "$stage/"
if [ -d "$here/assets" ]; then cp -a "$here/assets" "$stage/"; fi
if [ -d "$here/data" ]; then cp -a "$here/data" "$stage/"; fi
if [ -d "$here/licenses" ]; then cp -a "$here/licenses" "$stage/"; fi

# Build against the local checkout's API crate so `cargo horizon-mod` takes
# the game-checkout route instead of fetching a signed SDK release.
python3 - "$stage/Cargo.toml" <<'PY'
import pathlib, sys
p = pathlib.Path(sys.argv[1])
text = p.read_text()
text = text.replace(
    ".horizon/sdk/api/crates/horizon-mod-api",
    "../../crates/horizon-mod-api",
)
p.write_text(text)
PY

(cd "$stage" && cargo horizon-mod build)
mkdir -p "$here/target/horizon-mod"
cp "$stage/target/horizon-mod/holdfast.hmod" "$here/target/horizon-mod/holdfast.hmod"
echo "Built $here/target/horizon-mod/holdfast.hmod"
