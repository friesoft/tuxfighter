#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

echo "==> Cleaning platforms/web/dist..."
rm -rf dist
mkdir -p dist/webgpu dist/webgl2

echo "==> Building pure WebGPU WASM bundle..."
trunk build webgpu.html --release --dist dist/webgpu --public-url ./webgpu/

echo "==> Building pure WebGL2 WASM bundle..."
trunk build webgl2.html --release --dist dist/webgl2 --public-url ./webgl2/

WEBGPU_JS="$(find dist/webgpu -maxdepth 1 -type f -name '*.js' -exec basename {} \; | head -n 1)"
WEBGPU_WASM="$(find dist/webgpu -maxdepth 1 -type f -name '*_bg.wasm' -exec basename {} \; | head -n 1)"
WEBGL2_JS="$(find dist/webgl2 -maxdepth 1 -type f -name '*.js' -exec basename {} \; | head -n 1)"
WEBGL2_WASM="$(find dist/webgl2 -maxdepth 1 -type f -name '*_bg.wasm' -exec basename {} \; | head -n 1)"

if [ -z "$WEBGPU_JS" ] || [ -z "$WEBGPU_WASM" ]; then
  echo "ERROR: Missing generated WebGPU JS/WASM artifacts in dist/webgpu" >&2
  ls -la dist/webgpu >&2
  exit 1
fi

if [ -z "$WEBGL2_JS" ] || [ -z "$WEBGL2_WASM" ]; then
  echo "ERROR: Missing generated WebGL2 JS/WASM artifacts in dist/webgl2" >&2
  ls -la dist/webgl2 >&2
  exit 1
fi

# Remove unused stub HTML emitted by Trunk for the sub-bundles.
rm -f dist/webgpu/index.html dist/webgl2/index.html

CARGO_VER="$(grep '^version = ' ../../Cargo.toml | head -n1 | cut -d'"' -f2)"
VERSION="${RELEASE_VERSION:-v${CARGO_VER}}"
RELEASE_DATE="${RELEASE_DATE:-$(date -u +%Y-%m-%d)}"
COMMIT_SHA="$(git rev-parse --short HEAD 2>/dev/null || echo "")"
CHANNEL="${RELEASE_CHANNEL:-release}"

cat > dist/manifest.json <<EOF
{
  "version": "${VERSION}",
  "releaseDate": "${RELEASE_DATE}",
  "commit": "${COMMIT_SHA}",
  "channel": "${CHANNEL}",
  "webgpu": {
    "js": "webgpu/${WEBGPU_JS}",
    "wasm": "webgpu/${WEBGPU_WASM}"
  },
  "webgl2": {
    "js": "webgl2/${WEBGL2_JS}",
    "wasm": "webgl2/${WEBGL2_WASM}"
  }
}
EOF

cp index.html icon-64.png icon-192.png apple-touch-icon.png dist/
cp -r ../../assets dist/assets
touch dist/.nojekyll

echo "==> Dual WebGPU + WebGL2 bundle ready:"
cat dist/manifest.json
ls -lh dist/webgpu dist/webgl2
