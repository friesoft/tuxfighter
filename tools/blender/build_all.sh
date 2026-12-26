#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

echo "==> Running headless Blender 3D asset generators..."
blender --background --python-exit-code 1 --python "$SCRIPT_DIR/gen_heroes.py"
blender --background --python-exit-code 1 --python "$SCRIPT_DIR/gen_enemies.py"
blender --background --python-exit-code 1 --python "$SCRIPT_DIR/gen_props_and_world.py"
blender --background --python-exit-code 1 --python "$SCRIPT_DIR/gen_environments.py"
blender --background --python-exit-code 1 --python "$SCRIPT_DIR/gen_weapons.py"
blender --background --python-exit-code 1 --python "$SCRIPT_DIR/gen_ui_art.py"

echo "==> Summary of generated assets:"
COUNT="$(find "$REPO_ROOT/assets/models" -type f -name '*.glb' | wc -l)"
UI_COUNT="$(find "$REPO_ROOT/assets/ui" -type f -name '*.png' | wc -l)"
echo "Total .glb files: $COUNT"
du -sh "$REPO_ROOT/assets/models"
echo "Total UI .png files: $UI_COUNT"
du -sh "$REPO_ROOT/assets/ui"
