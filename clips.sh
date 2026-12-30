#!/bin/bash
# Makes the moving pictures in media/ out of the app's own drawings: ./clips.sh, in Git Bash. With Rust and ffmpeg.
set -eo pipefail
cd "$(dirname "$0")"
cargo build --locked
APP=${CARGO_TARGET_DIR:-target}/debug/ChuckAndHolly.exe
mkdir -p media
one() { # its name, its size, and how many seconds of it are in the README
  local raw; raw=$(mktemp)
  "$APP" --film "$1" > "$raw"
  local in=(-loglevel error -y -f rawvideo -pix_fmt rgba -s "$2" -r 20 -i "$raw")
  # For the README. All of them load at once there, so they're small: a GIF is five times as big.
  ffmpeg "${in[@]}" -t "$3" -vf "fps=12,scale=760:-2:flags=lanczos,format=yuva420p" -c:v libwebp_anim -lossless 0 -q:v 45 -compression_level 5 -loop 0 "media/$1.webp"
  # For the website, which loads one at a time.
  ffmpeg "${in[@]}" -an -c:v libx264 -preset slow -crf 23 -pix_fmt yuv420p -movflags +faststart "media/$1.mp4"
  ffmpeg "${in[@]}" -frames:v 1 -update 1 "media/$1-still.webp"
  rm -f "$raw"
}
one hero 1200x460 17.4 &
for c in mouse pc games help animals; do one $c 1140x536 5.8 & done
one music 1140x280 5.8 &
for j in $(jobs -p); do wait "$j"; done
ls -la media
