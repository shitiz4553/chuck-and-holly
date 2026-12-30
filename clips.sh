#!/bin/bash
# Makes the moving pictures in media/ out of the app's own drawings: ./clips.sh, in Git Bash. With Rust and ffmpeg.
set -eo pipefail
cd "$(dirname "$0")"
cargo build --locked
APP=${CARGO_TARGET_DIR:-target}/debug/ChuckAndHolly.exe
mkdir -p media
one() { # its name, its size, and how wide the GIF is
  local raw; raw=$(mktemp)
  "$APP" --film "$1" > "$raw"
  local in=(-loglevel error -y -f rawvideo -pix_fmt rgba -s "$2" -r 20 -i "$raw")
  ffmpeg "${in[@]}" -vf "scale=$3:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=128:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle" "media/$1.gif"
  ffmpeg "${in[@]}" -an -c:v libx264 -preset slow -crf 23 -pix_fmt yuv420p -movflags +faststart "media/$1.mp4"
  ffmpeg "${in[@]}" -frames:v 1 -update 1 "media/$1.webp"
  rm -f "$raw"
}
one hero 1200x460 880 &
for c in mouse pc games help animals; do one $c 1140x536 900 & done
one music 1140x280 900 &
for j in $(jobs -p); do wait "$j"; done
ls -la media
