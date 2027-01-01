#!/bin/bash
set -eu
cd "$(dirname "$0")"
modules=$(realpath "${1:-node_modules}")
mkdir -p assets
cp "$modules"/mathjax-full/es5/tex-svg-full.js assets/math.js
cp "$modules"/mermaid/dist/mermaid.min.js assets/flow.js
cp -r "$modules"/@excalidraw/excalidraw/dist/prod/fonts assets/
cp "$modules"/@excalidraw/excalidraw/dist/prod/index.css assets/board.css
for i in board; do
NODE_PATH="$modules" "$modules"/.bin/esbuild "$i.jsx" --bundle --minify --define:process.env.NODE_ENV='"production"' --outfile=assets/"$i".js --legal-comments=eof
done
mkdir -p licenses
find "$modules" -type f \( -iname 'license*' -o -iname 'ofl.txt' -o -iname 'notice*' \) -print0 | while IFS= read -r -d '' f; do
name=${f#"$modules"/}; cp "$f" "licenses/${name//\//_}"
done
