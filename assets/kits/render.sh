# Shared by the kits and the keepers' gear. Renders a layer with sculta, cuts it out
# against an empty render, and packs sprite sheets. Needs sculta and ffmpeg.
command -v sculta >/dev/null || export PATH="$PATH:$HOME/src/sculta/target/release"
camera=../kits/cam.json
mkdir -p "$out"
sculta render --scene --camera $camera -o "$out/empty.png" ../kits/empty.sculta >/dev/null || exit 1

one() {
  local n=$1 k="255*gt(r(X,Y)+g(X,Y)+b(X,Y),0)" s
  sculta render --scene --smooth 40 --camera $camera -o "$out/$n.raw.png" "$n.sculta" >"$out/$n.log" 2>&1 ||
    { echo "Could not render $n"; tail -4 "$out/$n.log"; return 1; }
  for s in 320 128; do
    ffmpeg -v error -y -i "$out/$n.raw.png" -i "$out/empty.png" -filter_complex "[0]format=gbrp,split[a0][b];[a0]lutrgb=r='255*pow(val/255,0.80)':g='255*pow(val/255,0.80)':b='255*pow(val/255,0.80)'[a];[1]format=gbrp[e];[b][e]blend=all_mode=difference,geq=r='$k':g='$k':b='$k',format=gray[m];[a][m]alphamerge,format=gbrap,premultiply=inplace=1,scale=$s:$s:flags=area,unpremultiply=inplace=1,format=rgba" "$out/$n.$s.png"
  done
}

# Every file that matches, a few at a time, or the renderer fills the memory.
render_all() {
  local jobs=0 f
  for f in $1; do
    one "$(basename "$f" .sculta)" &
    jobs=$((jobs + 1)); [ $((jobs % 6)) = 0 ] && wait
  done
  wait
}

# pack SHEET "column names" "row names" [HOW MANY TO A LINE]
pack() {
  local s in rows stack n row name f lines k from all=($2) wide
  wide=${4:-${#all[@]}}
  for s in 320 128; do
    ffmpeg -v error -y -f lavfi -i "color=c=black@0:s=${s}x${s},format=rgba" -frames:v 1 "$out/blank.$s.png"
    in=() rows="" stack="" n=0 lines=0
    for ((from = 0; from < ${#all[@]}; from += wide)); do
      for row in $3; do
        for ((k = from; k < from + wide; k++)); do
          name=${all[k]:-nobody}
          f="$out/${name}_$row.$s.png"
          [ -f "$f" ] || f="$out/blank.$s.png"
          in+=(-i "$f"); rows+="[$n]"; n=$((n + 1))
        done
        rows+="hstack=$wide[l$lines];"; stack+="[l$lines]"; lines=$((lines + 1))
      done
    done
    ffmpeg -v error -y "${in[@]}" -filter_complex "${rows}${stack}vstack=$lines,format=rgba" -compression_level 9 "../sprites/$1_$s.png"
  done
  ls -la ../sprites/$1_*.png
}
