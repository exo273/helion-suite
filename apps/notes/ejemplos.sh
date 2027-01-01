#!/bin/bash
set -eu
export HELION_EJEMPLOS=1
exec "$(dirname "$0")/helion-notes"
