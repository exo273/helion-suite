#!/usr/bin/env bash
# Ejecutar con xvfb-run -a bash tests/ventanas.sh o en una sesión gráfica de prueba.
set -euo pipefail
cd "$(dirname "$0")/.."
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export XDG_CONFIG_HOME="$tmp/config" XDG_DATA_HOME="$tmp/data" HELION_TEST_DESKTOP=1
export GSETTINGS_BACKEND=memory GTK_A11Y=none GSK_RENDERER=cairo
dbus-run-session -- cargo test --locked --offline library::windows_and_recovery -- --ignored --nocapture
