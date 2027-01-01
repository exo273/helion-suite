#!/usr/bin/env bash
set -eu
unset DISPLAY WAYLAND_DISPLAY
h=$(command -v "${HELION_BIN:-helion}")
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
