#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

# Publish only the prebuilt game and its public assets from one commit.
revision=$(git rev-parse --verify HEAD)
mkdir -p target
site=$(mktemp -d target/roc-site.XXXXXXXX)
trap 'rm -rf -- "$site"' EXIT
git archive "$revision" -- index.html demo.html web/game.js 'web/*.css' \
  'web/art/*.jpg' 'web/art/*.png' 'web/art/*.svg' 'web/art/*.webp' \
  'web/fonts/*.woff2' 'web/fonts/OFL*.txt' | tar -xf - -C "$site"

# Use the card crest for the browser's default icon request on both pages.
printf '%s\n' '/favicon.ico /web/art/crest.svg 200' > "$site/_redirects"

# Give each address time to connect on high-latency networks, keeping IPv6 enabled.
NODE_OPTIONS="--network-family-autoselection-attempt-timeout=2000 ${NODE_OPTIONS:-}" \
  cf deploy "$site" --message "roc ${revision:0:7}" "$@"
