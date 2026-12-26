#!/bin/bash
# What keepers wear and put up, rendered like the kits next door and packed into two
# sheets. Columns in the order of `names`, rows: behind the body, in front.
#   bash assets/gear/make.sh          everything
#   bash assets/gear/make.sh kraken   only that one, the rest as rendered before
cd "$(dirname "$0")" || exit 1
names="mitts hopper periscope cone box honey horn octopus kraken portal wormhole ice mammoth twin cube ram bin laser beret comet meteor"
out=${OUT:-${TMPDIR:-/tmp}/first-kick-gear}
source ../kits/render.sh
render_all "${1:-*}_*.sculta"
pack gear "$names" "back front"
