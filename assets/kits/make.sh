#!/bin/bash
# Renders every layer of the kits and packs two sprite sheets.
# Columns: plain body, the sixteen teams, then looks for single players (17: the star
# of Prima Donna FC). Rows: behind the body, the body, in front.
#   bash assets/kits/make.sh      everything
#   bash assets/kits/make.sh 3    only column 3, the rest as rendered before
# Set OUT to keep the single layers somewhere else.
cd "$(dirname "$0")" || exit 1
out=${OUT:-${TMPDIR:-/tmp}/first-kick-kits}
source ./render.sh
render_all "${1:-*}_*.sculta"
pack kits "$(seq -s ' ' 0 17)" "back body front"
