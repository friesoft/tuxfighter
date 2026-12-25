#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

echo "==> Running headless Blender 3D asset generators..."
blender --background --python-exit-code 1 --python "$SCRIPT_DIR/gen_heroes.py"
blender --background --python-exit-code 1 --python "$SCRIPT_DIR/gen_enemies.py"
blender --background --python-exit-code 1 --python "$SCRIPT_DIR/gen_props_and_world.py"

echo "==> Summary of generated .glb assets:"
COUNT="$(find "$REPO_ROOT/assets/models" -type f -name '*.glb' | wc -l)"
echo "Total .glb files: $COUNT"
du -sh "$REPO_ROOT/assets/models"
