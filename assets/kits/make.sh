#!/bin/bash
# Renders every layer, cuts it out against an empty render, and packs two sprite sheets.
# Columns: plain body, the sixteen teams, then looks for single players (17: the star
# of Prima Donna FC). Rows: behind the body, the body, in front.
#   bash assets/kits/make.sh      everything
#   bash assets/kits/make.sh 3    only column 3, the rest as rendered before
# Needs sculta and ffmpeg. Set OUT to keep the single layers somewhere else.
command -v sculta >/dev/null || export PATH="$PATH:$HOME/src/sculta/target/release"
cd "$(dirname "$0")" || exit 1
last=17
out=${OUT:-${TMPDIR:-/tmp}/first-kick-kits}
mkdir -p "$out"
sculta render --scene --camera cam.json -o "$out/empty.png" empty.sculta >/dev/null || exit 1
one() {
  local n=$1 k="255*gt(r(X,Y)+g(X,Y)+b(X,Y),0)" s
  sculta render --scene --smooth 40 --camera cam.json -o "$out/$n.raw.png" "$n.sculta" >"$out/$n.log" 2>&1 ||
    { echo "Could not render $n"; tail -4 "$out/$n.log"; return 1; }
  for s in 320 128; do
    ffmpeg -v error -y -i "$out/$n.raw.png" -i "$out/empty.png" -filter_complex "[0]format=gbrp,split[a0][b];[a0]lutrgb=r='255*pow(val/255,0.80)':g='255*pow(val/255,0.80)':b='255*pow(val/255,0.80)'[a];[1]format=gbrp[e];[b][e]blend=all_mode=difference,geq=r='$k':g='$k':b='$k',format=gray[m];[a][m]alphamerge,format=gbrap,premultiply=inplace=1,scale=$s:$s:flags=area,unpremultiply=inplace=1,format=rgba" "$out/$n.$s.png"
  done
}
jobs=0
for f in ${1:-*}_*.sculta; do
  one "$(basename "$f" .sculta)" &
  # A few at a time, or the renderer fills the memory.
  jobs=$((jobs + 1)); [ $((jobs % 6)) = 0 ] && wait
done
wait
for s in 320 128; do
  ffmpeg -v error -y -f lavfi -i "color=c=black@0:s=${s}x${s},format=rgba" -frames:v 1 "$out/blank.$s.png"
  in=() rows="" stack="" n=0
  for row in back body front; do
    for team in $(seq 0 $last); do
      f="$out/${team}_$row.$s.png"
      [ -f "$f" ] || f="$out/blank.$s.png"
      in+=(-i "$f"); rows+="[$n]"; n=$((n + 1))
    done
    rows+="hstack=$((last + 1))[$row];"; stack+="[$row]"
  done
  ffmpeg -v error -y "${in[@]}" -filter_complex "${rows}${stack}vstack=3,format=rgba" -compression_level 9 "../sprites/kits_$s.png"
done
ls -la ../sprites/kits_*.png
