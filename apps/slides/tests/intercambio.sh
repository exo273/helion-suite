#!/usr/bin/env bash
# Uso: bash tests/intercambio.sh /ruta/a/SampleShow.pptx
set -euo pipefail
sample="$(realpath "${1:?Indica la ruta de SampleShow.pptx de Apache POI}")"
cd "$(dirname "$0")/.."
export SLIDES_TEST="$(mktemp -d)"
echo "Resultados en $SLIDES_TEST"
cp "$sample" "$SLIDES_TEST/SampleShow.pptx"
cargo test --offline --locked
convertir() {
  soffice "-env:UserInstallation=file://$SLIDES_TEST/profile" --headless --convert-to "$@"
}
soffice --version
(
 cd "$SLIDES_TEST"
 mkdir lo
 convertir odp --outdir lo Basic.odp Datos.odp SampleShow.pptx
 convertir pptx --outdir lo Datos.odp
)
cargo test --offline --locked office::exchange::interoperability -- --ignored --nocapture
(
 cd "$SLIDES_TEST"
 mkdir pdf-odp pdf-pptx
 convertir pdf --outdir pdf-odp Datos.odp return-*.odp
 convertir pdf --outdir pdf-pptx Datos.pptx Formas.pptx return-*.pptx
 for f in pdf-odp/return-lo-Datos.pdf pdf-pptx/return-lo-Datos.pdf; do
   for page in 2 3; do
     pdftotext -f "$page" -l "$page" "$f" - | grep -w 31
   done
 done
)
