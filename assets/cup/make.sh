#!/bin/bash
# The trophies. `cup.png` is the Moth Cup, turning: 24 pictures of half a turn, eight to a
# row, and the other half looks the same. `trophies.png` has those of the leagues, from the
# front. Needs sculta and ffmpeg.
#   bash assets/cup/make.sh           everything
#   bash assets/cup/make.sh leagues   only those of the leagues
command -v sculta >/dev/null || export PATH="$PATH:$HOME/src/sculta/target/release"
cd "$(dirname "$0")" || exit 1
out=${OUT:-${TMPDIR:-/tmp}/first-kick-cup}
mkdir -p "$out"
# one MODEL TURN NAME: a cut-out picture, seen from this 24th of half a turn.
one() {
  local model=$1 n=$2 name=$3 k="255*gt(r(X,Y)+g(X,Y)+b(X,Y),0)" cam="$out/cam_$3.json"
  perl -e '$a = $ARGV[0] * 3.14159265 / 24; printf q({"eye":[%.4f,%.4f,1.6],"target":[0,0,0.36],"up":[0,0,1],"width":960,"height":960,"ortho_height":4.2}), 10 * sin $a, -10 * cos $a' "$n" >"$cam"
  sculta render --scene --smooth 40 --camera "$cam" -o "$out/$name.raw.png" "$model.sculta" >"$out/$name.log" 2>&1 ||
    { echo "Could not render $model"; tail -4 "$out/$name.log"; return 1; }
  sculta render --scene --camera "$cam" -o "$out/$name.empty.png" ../kits/empty.sculta >/dev/null
  ffmpeg -v error -y -i "$out/$name.raw.png" -i "$out/$name.empty.png" -filter_complex "[0]format=gbrp,split[a0][b];[a0]lutrgb=r='255*pow(val/255,0.80)':g='255*pow(val/255,0.80)':b='255*pow(val/255,0.80)'[a];[1]format=gbrp[e];[b][e]blend=all_mode=difference,geq=r='$k':g='$k':b='$k',format=gray[m];[a][m]alphamerge,format=gbrap,premultiply=inplace=1,scale=320:320:flags=area,unpremultiply=inplace=1,format=rgba" "$out/$name.png"
}
if [ "$1" != leagues ]; then
  for n in $(seq 0 23); do
    one cup "$n" "cup$(printf %02d "$n")" &
    [ $((n % 6)) = 5 ] && wait
  done
  wait
  ffmpeg -v error -y -i "$out/cup%02d.png" -vf "tile=8x3:color=black@0,format=rgba" -frames:v 1 -compression_level 9 ../sprites/cup.png
fi
for model in sunday county moonlight; do one $model 0 $model & done
wait
ffmpeg -v error -y -i "$out/sunday.png" -i "$out/county.png" -i "$out/moonlight.png" -filter_complex "hstack=3,format=rgba" -compression_level 9 ../sprites/trophies.png
ls -la ../sprites/cup.png ../sprites/trophies.png
