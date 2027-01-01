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

"$h" --version | grep -F '1.0.0-rc.2'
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

# No real printer is needed, even on a machine with CUPS installed.
mkdir -p "$XDG_CONFIG_HOME/helion-core"
printf '%s' '{"printer":"Office","duplex":true,"grayscale":true}' >"$XDG_CONFIG_HOME/helion-core/print.json"
"$h" print a.docx --dry-run >prefs
grep -q '"printer":"Office"' prefs
grep -q '"color":"monochrome"' prefs
grep -q 'two-sided-long-edge' prefs
"$h" --headless --pt Proof a.mslide --dry-run --copies 3 --duplex short --paper Letter >proof
grep -q '"printer":"Proof"' proof
grep -q '"copies":3' proof
grep -q 'two-sided-short-edge' proof
"$h" -p sample.xlsx a.json --dry-run >jobs
test "$(wc -l <jobs)" = 2
reject print a.docx --copies 0 --dry-run
reject print a.docx --duplex unknown --dry-run

printf "Skip\n00123|'pi\361\363n|A'|=1+1\n" >legacy.csv
"$h" convert legacy.csv quoted.csv --input-delimiter pipe --input-quote "'" --skip-rows 1 \
    --as-text --input-encoding windows-1252 --output-encoding utf-16 --quote-all --delimiter comma --line-ending crlf
"$h" convert quoted.csv round.xlsx --as-text
"$h" text round.xlsx >result
grep -F $'00123\tpiñón|A\t=1+1' result
"$h" --headless --infilter="Text - txt - csv (StarCalc):124,39,1,2" \
    --convert-to "csv:Text - txt - csv (StarCalc):44,34,76,1" --outdir exported --as-text legacy.csv
grep -F '00123,piñón|A,=1+1' exported/legacy.csv
"$h" convert sample.xlsx utf8.csv --quote-all --line-ending crlf --bom
printf '\357\273\277"Product";"Units"\r\n"Árbol";"23"\r\n' >expected
cmp utf8.csv expected
reject convert legacy.csv bad.xlsx
reject convert sample.csv bad.tsv --input-delimiter ';' --input-quote ';'
reject convert sample.xlsx bad.csv --encoding unavailable
reject convert a.docx bad.pdf --delimiter pipe
test ! -e bad.csv
reject convert sample.xlsx ascii.csv --encoding ascii
"$h" convert legacy.csv auto.tsv --skip-rows 1 --input-encoding windows-1252 --input-quote "'" --as-text
cmp auto.tsv result
# Capture the exact CUPS arguments and job without touching the host scheduler.
mkdir mock
cat >mock/lp <<'LP'
#!/bin/sh
printf '%s\n' "$@" >args
cat >job.pdf
exit "${LP_RESULT:-0}"
LP
chmod +x mock/lp
export PATH="$D/mock:$PATH"
"$h" print a.docx --printer Proof --copies 3 --duplex short --paper Letter --color color
grep -Fxq Proof args
grep -Fxq 3 args
grep -Fxq sides=two-sided-short-edge args
grep -Fxq media=Letter args
grep -Fxq print-color-mode=color args
head -c4 job.pdf | grep -q '^%PDF'
export LP_RESULT=1
reject print a.docx
rm job.pdf
reject print a.docx --title --dry-run
test ! -e job.pdf

sheets() { "$h" sheets "$@"; }
invalid() {
    local status=0
    sheets "$@" >failure.json || status=$?
    test "$status" = 3
    grep -q '"ok":false' failure.json
}
cp a.xlsx original.xlsx
sheets set a.xlsx A1 8 A2 4 B1 '=SUMA(A1:A2)' B2 '=B1*2' C1 '=A1/A2' --json >edit.json
cmp original.xlsx a.xlsx
test "$(sheets get a.edited.xlsx B2 --raw)" = 24
test "$(sheets get a.edited.xlsx B1 --formula)" = '=SUMA(A1:A2)'
sheets formulas a.edited.xlsx --range B1:B2 --json | grep -q '"count":2'
sheets get a.edited.xlsx 'Hoja1!$B$1:$B$2' --json | grep -q '"value":24.0'
sheets set a.edited.xlsx A2 2 -o updated.xlsx --index 1
sheets recalc updated.xlsx --strict --json >recalc.json
test "$(sheets get updated.recalculated.xlsx B2 --sheet Hoja1 --raw)" = 20
sheets recalc updated.xlsx -o updated.ods
test "$(sheets get updated.ods B2 --raw)" = 20
sheets clear updated.xlsx B1:B2 -o cleared.xlsx
test -z "$(sheets get cleared.xlsx B1)"
sheets set a.xlsx A1 1.5 B1 '=SUM(A1,2)' --english --dry-run --json | grep -q '"value":3.5'
sheets set a.xlsx A1 00123 A2 '=2+2' --literal -o ids.xlsx
test "$(sheets get ids.xlsx A1)" = 00123
test "$(sheets get ids.xlsx A2)" = '=2+2'
invalid set updated.xlsx A2 0 -o blocked.xlsx --json
test ! -e blocked.xlsx
grep -q '#DIV/0!' failure.json
sheets set updated.xlsx A2 0 A3 '=A3' A4 '=INDEX(A1:A2,9)' A5 '=1+' --allow-errors -o invalid.xlsx
invalid validate invalid.xlsx --json
for code in '#DIV/0!' '#CIRC!' '#REF!' '#ERROR!';do grep -Fq "$code" failure.json;done
sheets validate invalid.xlsx --range B1:B2
sheets set a.xlsx A1 '=FORECAST.ETS(4,{1,2,3},{1,2,3})' --english -o ets.xlsx
sheets validate ets.xlsx --json | grep -q '"warnings":1'
invalid validate ets.xlsx --strict --json
reject sheets set a.xlsx A1 10 XFE2 3 -o partial.xlsx
test ! -e partial.xlsx
reject sheets get a.xlsx A1 --index 0
reject sheets set a.xlsx A1 10 -o a.xlsx
reject sheets get a.xlsx A1:XFD1048576
cmp a.xlsx original.xlsx

cp "$examples/../../docs/sales-plan.json" plan.json
sheets create sales.xlsx plan.json --json >created.json
grep -q '"value":7.0' created.json
test "$(sheets get sales.xlsx Sales!A2)" = 0012
test "$(sheets get sales.xlsx Sales!A3)" = '=text'
sheets get sales.xlsx Summary!B4 --json | grep -q '"value":true'
sheets tabs sales.xlsx --json | grep -q '"name":"Summary"'
sheets duplicate sales.xlsx Sales Backup -o backup.xlsx
test "$(sheets get backup.xlsx Backup!C2 --raw)" = 2.5
sheets rename backup.xlsx Backup Archive -o archive.xlsx
sheets delete archive.xlsx Archive -o trimmed.xlsx
sheets add trimmed.xlsx New -o extra.xlsx
sheets tabs extra.xlsx | grep New
sheets style extra.xlsx Sales!B2:B3 'format=0.00' italic=true -o styled.xlsx
test "$(sheets get styled.xlsx Sales!B2)" != 3
sheets batch styled.xlsx - -o final.ods <<'PLAN'
[{"op":"clear","range":"Sales!B2"},{"op":"fill","range":"Sales!B3","value":12}]
PLAN
test "$(sheets get final.ods Summary!A1 --raw)" = 12
invalid delete sales.xlsx Sales --json -o refs.xlsx
test ! -e refs.xlsx
grep -Fq '#REF!' failure.json
reject sheets delete a.xlsx Hoja1
reject sheets create sales.xlsx
reject sheets add sales.xlsx sales
reject sheets style sales.xlsx A1 color=bad
reject sheets batch sales.xlsx - -o partial.xlsx <<'PLAN'
[{"op":"add","name":"Temp"},{"op":"write","at":"Temp!XFD1","rows":[[1,2]]}]
PLAN
test ! -e partial.xlsx
invalid batch sales.xlsx - --json -o broken.xlsx <<'PLAN'
[{"op":"fill","range":"Sales!C3","value":{"formula":"=1/0"}}]
PLAN
test ! -e broken.xlsx

# JSON authoring exercises the same examples as the CLI guide.
plans="$examples/../../docs"
"$h" docs create report.docx "$plans/report-plan.json" --json | grep -q '"pages":2'
"$h" docs create preview.pdf "$plans/report-plan.json" --dry-run | grep -q '"output":null'
test ! -e preview.pdf
cp report.docx before.docx
"$h" docs batch report.docx - -o edited.odt <<'PLAN'
[{"op":"paragraph","text":"Follow-up notes"}]
PLAN
"$h" text edited.odt >edited.txt
grep -q 'January' edited.txt
grep -q 'Follow-up notes' edited.txt
cmp before.docx report.docx
reject docs create report.docx "$plans/report-plan.json"
reject docs create invalid.docx - <<'PLAN'
[{"op":"heading","text":"First"},{"op":"table","rows":[[1,2],[3]]}]
PLAN
test ! -e invalid.docx
"$h" slides create results.pptx "$plans/presentation-plan.json" --json | grep -q '"slides":2'
"$h" slides batch results.pptx - -o copy.mslide <<'PLAN'
[{"op":"select","index":2},{"op":"text","text":"Approved","bounds":[50,600,300,50]},{"op":"slide","title":"Questions"}]
PLAN
"$h" info copy.mslide | grep -q '"slides":3'
"$h" text copy.mslide >deck.txt
grep -q 'Approved' deck.txt
grep -q 'Quarterly results' deck.txt
"$h" slides create results.odp "$plans/presentation-plan.json"
"$h" info results.odp | grep -q '"slides":2'
reject slides batch results.pptx - -o invalid.pptx <<'PLAN'
[{"op":"select","index":3}]
PLAN
test ! -e invalid.pptx
for app in docs slides; do
    "$h" "$app" schema >"$app.schema.json"
    grep -q 'replace' "$app.schema.json"
done
cat > vars.json <<'JSON'
{"customer":"Ana & José","amount":125,"size":22}
JSON
"$h" docs create letter.docx - --vars vars.json <<'JSON'
[
 {"op":"heading","text":"For {{customer}}","style":{"size":"{{size}}"}},
 {"op":"paragraph","text":"Año 😀 {{customer}}"},
 {"op":"table","rows":[["Item","Price"],["Tea","{{amount}}"]]}
]
JSON
"$h" docs inspect letter.docx >details.json
grep -Fq 'Ana & José' details.json
"$h" docs find letter.docx JOSÉ | grep -q '"count":2'
"$h" docs batch letter.docx - -o reply.docx --json >reply.json <<'JSON'
[
 {"op":"edit","paragraph":2,"start":4,"end":5,"text":"2027","style":{"bold":true}},
 {"op":"replace","query":"José","with":"María","paragraph":2,"whole_word":true},
 {"op":"set-cell","paragraph":4,"column":2,"text":"150"},
 {"op":"insert-paragraph","before":2,"text":"Draft"},
 {"op":"delete-paragraph","paragraph":2},
 {"op":"find","query":"2027"}
]
JSON
grep -q '"count":1' reply.json
"$h" text reply.docx >reply.txt
grep -Fq 'Año 2027 Ana & María' reply.txt
grep -Fq 'For Ana & José' reply.txt
grep -Fq $'Tea\t150' reply.txt
reject docs batch letter.docx - -o unusable.docx <<'JSON'
[{"op":"edit","paragraph":4,"text":"would flatten the table"}]
JSON
test ! -e unusable.docx
"$h" docs create template.docx - <<'JSON'
[{"op":"paragraph","text":"Hello {{cus","runs":[{"text":"tomer}}!","style":{"bold":true}}]}]
JSON
"$h" docs render template.docx vars.json -o rendered.docx
"$h" text rendered.docx | grep -Fq 'Hello Ana & José!'
reject docs render template.docx - -o missing.docx <<<'{}'
test ! -e missing.docx
"$h" slides create template.pptx - <<'JSON'
[{"op":"slide","title":"Hello {{customer}}","notes":"{{amount}}"},{"op":"slide","title":"Second"}]
JSON
"$h" slides render template.pptx vars.json -o filled.pptx
"$h" slides find filled.pptx 'José' | grep -q '"count":1'
"$h" slides batch filled.pptx - --json -o edited.mslide >edited.json <<'JSON'
[
 {"op":"duplicate-slide","index":1,"to":3},
 {"op":"move-slide","index":3,"to":1},
 {"op":"edit-object","index":1,"text":"Overview","size":42},
 {"op":"update-slide","index":1,"notes":"Ready"},
 {"op":"delete-slide","index":3},
 {"op":"slide","at":2,"title":"Forecast"},
 {"op":"text","text":"temporary","bounds":[0,0,100,50]},
 {"op":"delete-object","index":2},
 {"op":"replace","query":"Hello","with":"Welcome","slide":3},
 {"op":"inspect"}
]
JSON
"$h" slides inspect edited.mslide >view.json
grep -q '"notes":"Ready"' view.json
grep -q '"notes":"125"' view.json
grep -q '"slides":3' view.json
"$h" text edited.mslide >order.txt
test "$(sed '/^$/d' order.txt)" = $'Overview\nForecast\nWelcome Ana & José'
reject slides batch edited.mslide - -o removed.pptx <<'JSON'
[{"op":"delete-slide","index":2},{"op":"delete-slide","index":2},{"op":"delete-slide","index":1}]
JSON
test ! -e removed.pptx
"$h" docs replace reply.docx 'María' 'Zoë' -o renamed.docx --json | grep -q '"count":1'
"$h" text renamed.docx | grep -Fq 'Ana & Zoë'
"$h" slides replace edited.mslide Welcome Greetings -o audience.pptx
"$h" text audience.pptx | grep -Fq 'Greetings Ana & José'
reject docs create missing-value.docx - --vars vars.json <<'JSON'
[{"op":"heading","text":"{{undefined}}"}]
JSON
test ! -e missing-value.docx
reject docs batch reply.docx - -o no-paragraph.docx <<'JSON'
[{"op":"edit","paragraph":1,"start":0,"end":9999,"text":"outside"}]
JSON
test ! -e no-paragraph.docx

"$h" sheets records "$plans/recipients.csv" >records.json
grep -q '"id":"001"' records.json
"$h" docs merge "$plans/letter-plan.json" "$plans/recipients.csv" --outdir letters --name 'member-{{id}}' --json >merge.json
grep -q '"records":2' merge.json
"$h" text letters/member-001.docx | grep -Fq 'Priority support'
"$h" text letters/member-002.docx | grep -Fq 'help center'
"$h" sheets create audience.xlsx - <<'JSON'
[{"op":"rename","name":"Hoja1","to":"Members"},{"op":"write","at":"A1","rows":[["customer","id","plan"],["Jane","010","Pro"],["Günter","011","Basic"]]}]
JSON
"$h" slides merge "$plans/roster-plan.json" audience.xlsx --sheet Members --combined roster.pptx
"$h" info roster.pptx | grep -q '"slides":3'
"$h" text roster.pptx >roster.txt
grep -q 'Günter' roster.txt
test "$(grep -c 'Priority support' roster.txt)" = 1
"$h" docs merge template.docx audience.xlsx --index 1 --outdir personalized --name '{{id}}' --format odt
"$h" text personalized/011.odt | grep -Fq 'Hello Günter!'
"$h" slides merge "$plans/roster-plan.json" "$plans/recipients.csv" --combined dry.pdf --dry-run --json
test ! -e dry.pdf
reject docs merge template.docx audience.xlsx --outdir dup --name same
test ! -e dup/same.docx
reject docs merge template.docx audience.xlsx --outdir dup --name '../{{id}}'
test ! -e 010.docx
reject docs merge template.docx audience.xlsx --outdir personalized --name '{{id}}' --format odt
printf 'customer,customer\nx,y\n' >bad-head.csv
reject sheets records bad-head.csv
printf 'customer,plan\nfirst,Pro\nsecond,Basic\n' >fail.csv
echo '[{"op":"if","var":"plan","equals":"Pro","then":[{"op":"paragraph","text":"ok"}],"else":[{"op":"paragraph","text":"{{missing}}"}]}]' >fail.json
reject docs merge fail.json fail.csv --outdir partial
test ! -e partial/record-0001.docx
printf 'customer,id\n=1+1,002\n' >literal.csv
"$h" sheets records literal.csv |grep -Fq '=1+1'

"$h" mcp >mcp.jsonl <<'RPC'
{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}
{"jsonrpc":"2.0","method":"notifications/initialized"}
{"jsonrpc":"2.0","id":2,"method":"tools/list"}
{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"helion_docs","arguments":{"action":"create","args":["mcp.docx","-","--json"],"stdin":[{"op":"heading","text":"MCP example"}]}}}
{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"helion_cli","arguments":{"action":"text","args":["mcp.docx"]}}}
{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"helion_slides","arguments":{"action":"create","args":["mcp.pptx","-"],"stdin":[{"op":"slide","title":"Agent"}]}}}
{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"helion_sheets","arguments":{"action":"records","args":["audience.xlsx"]}}}
{"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"helion_notes","arguments":{"action":"info","args":["a.json"]}}}
{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"helion_cli","arguments":{"action":"print","args":[]}}}
RPC
test "$(wc -l <mcp.jsonl)" = 8
test "$(grep -Fc '"isError":false' mcp.jsonl)" = 5
grep -Fq 'Physical printing disabled' mcp.jsonl
grep -Fq 'MCP example' mcp.jsonl
"$h" text mcp.pptx | grep -Fq 'Agent'

cat >members.json <<'JSON'
{"rows":[{"customer":"Ana","plan":"Pro","tags":["A","β"]},{"customer":"José","plan":"Basic","tags":[]}]}
JSON
cat >native-doc.json <<'JSON'
[
 {"op":"heading","text":"Guests"},
 {"op":"paragraph","text":"{{#ea","runs":[{"text":"ch rows as row}}","style":{"bold":true}}]},
 {"op":"paragraph","text":"{{row.customer}} {{#if row.plan == Pro}}VIP{{else}}Standard{{/if}}"},
 {"op":"paragraph","text":"{{#if row.tags}}"},
 {"op":"paragraph","text":"Tags {{#each row.tags}}[{{item}}]{{/each}}"},
 {"op":"paragraph","text":"{{else}}"},
 {"op":"paragraph","text":"No tags"},
 {"op":"paragraph","text":"{{/if}}"},
 {"op":"paragraph","text":"{{/each}}"}
]
JSON
for ext in docx odt;do
 "$h" docs create "native-letter.$ext" native-doc.json
 "$h" docs render "native-letter.$ext" members.json -o "native-out.$ext"
 "$h" text "native-out.$ext" >native-doc.txt
 grep -Fq 'Ana VIP' native-doc.txt
 grep -Fq 'Tags [A][β]' native-doc.txt
 grep -Fq 'José Standard' native-doc.txt
 test "$(grep -c 'No tags' native-doc.txt)" = 1
 ! grep -Fq '{{' native-doc.txt || exit 1
done
cat >native-deck.json <<'JSON'
[
 {"op":"slide","title":"Guests"},
 {"op":"slide","title":"{{#each rows as row}}"},
 {"op":"slide","title":"{{row.customer}}","subtitle":"{{#if row.plan == Pro}}VIP{{else}}Standard{{/if}}","notes":"Plan {{row.plan}}"},
 {"op":"slide","title":"{{#if row.plan == Pro}}"},
 {"op":"slide","title":"Benefits for {{row.customer}}"},
 {"op":"slide","title":"{{/if}}"},
 {"op":"slide","title":"{{/each}}"}
]
JSON
for ext in pptx odp mslide;do
 "$h" slides create "deck-native.$ext" native-deck.json
 "$h" slides merge "deck-native.$ext" audience.xlsx --combined "native-out.$ext"
 "$h" info "native-out.$ext" | grep -q '"slides":4'
 "$h" text "native-out.$ext" >native-slides.txt
 grep -Fq 'Benefits for Jane' native-slides.txt
 grep -Fq 'Günter' native-slides.txt
 grep -Fq 'Standard' native-slides.txt
 ! grep -Fq '{{' native-slides.txt || exit 1
done
"$h" docs create native-broken.docx - <<'JSON'
[{"op":"paragraph","text":"{{#if active}}"},{"op":"paragraph","text":"{{/each}}"}]
JSON
reject docs render native-broken.docx members.json -o broken-out.docx
test ! -e broken-out.docx
reject slides render deck-native.pptx - -o native-invalid.pptx <<<'{"rows":"not an array"}'
test ! -e native-invalid.pptx

for pair in docs:docx slides:pptx; do
    app=${pair%:*}
    ext=${pair#*:}
    "$h" "$app" merge "$plans/members.$ext" "$plans/recipients.csv" --combined "members-list.$ext"
    "$h" text "members-list.$ext" >members-list.txt
    grep -Fq 'Members (2)' members-list.txt
    grep -Fq 'Ana García, SpA · Priority' members-list.txt
    grep -Fq 'José Pérez · Standard' members-list.txt
done
