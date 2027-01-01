#!/usr/bin/env bash
set -euo pipefail
unset DISPLAY WAYLAND_DISPLAY
h=$(realpath "$(command -v "${HELION_BIN:-helion}")")
examples=$(realpath "$(dirname "$0")/../examples/es")
D=$(mktemp -d); cd "$D"
trap 'rm -rf -- "$D"' EXIT
export XDG_CONFIG_HOME=$D/config XDG_DATA_HOME=$D/data
for pair in docs:docx slides:mslide sheets:xlsx notes:json;do
 a=${pair%:*};p=${pair#*:};"$h" $a new a.$p; "$h" $a info a.$p; echo; "$h" $a text a.$p >/dev/null
done
for t in docs:docx:pdf docs:docx:odt slides:mslide:pptx slides:mslide:odp slides:mslide:pdf notes:json:html sheets:xlsx:ods sheets:xlsx:csv;do
 v=${t#*:};"$h" ${t%%:*} convert a.${v%:*} $t.${v#*:}
done
if "$h" docs new a.docx;then exit 1;fi
if "$h" sheets text a.xlsx --index 2;then exit 1;fi
if "$h" notes text a.json --index 2;then exit 1;fi
printf 'Product;Units\nÁrbol;23\n' > sample.csv
"$h" sheets convert sample.csv sample.xlsx
"$h" sheets text sample.xlsx --index 1 | grep -F $'Árbol\t23'
for file in *.pdf; do head -c4 "$file" | grep -q '^%PDF'; done

"$h" --version | grep -F '0.3.'
"$h" --headless --convert-to pdf --outdir="batch output" \
    "$examples/report.docx" "$examples/deck.mslide" "$examples/sales.xlsx" a.json
for f in report deck sales a; do test -s "batch output/$f.pdf"; done
"$h" --cat sample.xlsx | grep -F 'Árbol'
"$h" info "$examples/deck.mslide" | grep -F '"slides":4'
"$h" convert "$examples/deck.mslide" slides.pdf --pages 4,1-2 --title Demo --pdf-version 1.4 --watermark TEST
head -c8 slides.pdf | grep -F '%PDF-1.4'
"$h" thumbnails "$examples/deck.mslide" --pages 1,3 --outdir previews
test -s previews/deck-001.png && test -s previews/deck-003.png
test ! -e previews/deck-002.png
"$h" convert "$examples/sales.xlsx" --to jpg --quality 80 --width 640 --index 1
"$h" convert "$examples/report.docx" page.svg --pages 1 --dpi 96
test -s sales.jpg
grep -q '<svg' page.svg
"$h" convert a.json note.png --width 200
test -s note.png
reject() { if "$h" "$@"; then echo "Unexpected success: $*" >&2; exit 1; fi; }
reject convert "$examples/deck.mslide" bad.pdf --pages 1-5
reject convert a.json bad.png --width 0
reject convert a.json bad.pdf --quality 70
reject convert a.json bad.png --width 50 --dpi 96
reject convert "$examples/deck.mslide" previews/deck.png --pages 2-3
test ! -e previews/deck-002.png
reject convert "$examples/report.docx" "$examples/report.docx" --to pdf
reject convert missing.docx sample.csv --to pdf --outdir partial
test -s partial/sample.pdf
test ! -e bad.pdf

# Check pagination and block content without a desktop or a live Notes library.
{
    printf '%s' '{"spaces":["Personal"],"pages":[{"title":"Informe","blocks":[[0,{"Code":["rust","HELION_BLOCK"]}]],"text":"\ufffc'
    for i in {1..100}; do printf '\\nLine %s' "$i"; done
    printf '%s\n' '"}],"current":0}'
} >long.json
"$h" text long.json >long.txt
grep -q HELION_BLOCK long.txt
"$h" convert long.json long.pdf
if command -v pdfinfo >/dev/null; then
    export LC_ALL=C
    pdfinfo slides.pdf >slides.meta
    grep -Eq '^Pages: +3$' slides.meta
    grep -Eq '^Title: +Demo$' slides.meta
    pdfinfo long.pdf >note.meta
    grep -Eq '^Pages: +3$' note.meta
fi
