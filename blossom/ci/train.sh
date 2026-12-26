#!/usr/bin/env bash
# Plays the engine's own benchmark flights on a Windows build machine without a graphics card:
# train.sh GAME SETUP WORK. The software Vulkan driver is Mesa's lavapipe.
set -euo pipefail
game=$(realpath "$1"); setup=$(realpath "$2"); work=$3
mkdir -p "$work"; work=$(realpath "$work"); win() { cygpath -m "$1"; }
MESA=26.3.3 MESA_SHA256=13e1eac06eae95235d9fc539479e76249aae620073db2a9f3724c25a4d92f48c
if [ ! -f "$work/mesa/x64/lvp_icd.x86_64.json" ]; then
  curl -fsSL --retry 3 -o "$work/mesa.7z" "https://github.com/pal1000/mesa-dist-win/releases/download/$MESA/mesa3d-$MESA-release-msvc.7z"
  echo "$MESA_SHA256  $work/mesa.7z" | sha256sum -c -
  7z x -y -o"$(win "$work/mesa")" "$(win "$work/mesa.7z")" > /dev/null
fi
icd=$(find "$work/mesa" -name 'lvp_icd*.json' | grep -i x64 | head -1)
[ -n "$icd" ] || { find "$work/mesa" -name '*.json'; echo "::error::no lavapipe"; exit 1; }
[ -f "$work/minecraft/server.jar" ] || python blossom/ci/fetch_minecraft.py "$(win "$work/minecraft")"
m=$(win "$work/minecraft"); res=$(win "$work/prepared")
# The preparer's own profile is of no use to the game.
LLVM_PROFILE_FILE=NUL "$setup" --prepare --complete --root "$(win "$PWD")" --output "$res" --java-home "$(win "$JAVA_HOME")" \
  --server-jar "$m/server.jar" --version-json "$m/version.json" --client-jar "$m/client.jar" --libraries-dir "$m/libraries" --assets-dir "$m/assets" \
  > "$work/prepare.log" 2>&1 || { tail -40 "$work/prepare.log"; echo "::error::prepare failed"; exit 1; }
tail -2 "$work/prepare.log"
export VK_DRIVER_FILES="$(win "$icd")" VK_ICD_FILENAMES="$(win "$icd")" HORIZON_NO_AUDIO=1 HORIZON_TELEMETRY_URL=off
for scene in ${SCENES:-village forest ocean mountain}; do
  dir="$work/play-$scene"; rm -rf "$dir"; mkdir -p "$dir"; cp -r blossom/defaults/. "$dir/"
  echo "::group::$scene"
  timeout 1200 "$game" --resources "$res" --game-dir "$(win "$dir")" --home "$(win "$dir")" --offscreen --width 480 --height 270 \
    --render-distance "${DISTANCE:-6}" --benchmark "$scene" > "$dir/out.log" 2>&1 && code=0 || code=$?
  tail -15 "$dir/out.log"; echo "exit $code"; echo "::endgroup::"
  report=$(ls "$dir"/benchmarks/*.json 2> /dev/null | head -1 || true)
  [ "$code" = 0 ] && [ -n "$report" ] || { tail -60 "$dir/out.log"; echo "::error::$scene did not finish ($code): $(tail -c 400 "$dir/out.log" | tr '\n' ' ')"; exit 1; }
  python - "$(win "$report")" "$scene" <<'PY'
import json, sys
r = json.load(open(sys.argv[1], encoding="utf8"))
text = json.dumps({k: v for k, v in r.items() if k != "frames"})[:1500]
print(f"::notice title={sys.argv[2]}::{text}")
PY
done
