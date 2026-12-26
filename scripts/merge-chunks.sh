#!/usr/bin/env bash
# Gabung chunk MP4 jadi satu video final.
# Pemakaian: scripts/merge-chunks.sh <folder-chunk> <output.mp4>
set -euo pipefail

CHUNK_DIR="${1:?folder chunk wajib diisi}"
OUTPUT="${2:?path output wajib diisi}"

# Urut numerik berdasarkan nomor chunk di nama file (chunk-0.mp4, chunk-1.mp4, ...)
mapfile -t CHUNKS < <(find "$CHUNK_DIR" -name 'chunk-*.mp4' | sort -t- -k2 -n)

if [ "${#CHUNKS[@]}" -eq 0 ]; then
  echo "ERROR: tidak ada file chunk-*.mp4 di $CHUNK_DIR" >&2
  exit 1
fi

echo "Menggabung ${#CHUNKS[@]} chunk:"
printf '  %s\n' "${CHUNKS[@]}"

LIST_FILE="$(mktemp)"
trap 'rm -f "$LIST_FILE"' EXIT
for chunk in "${CHUNKS[@]}"; do
  # Path absolut + escape tanda kutip tunggal untuk format concat demuxer
  abs="$(cd "$(dirname "$chunk")" && pwd)/$(basename "$chunk")"
  printf "file '%s'\n" "${abs//\'/\'\\\'\'}" >> "$LIST_FILE"
done

mkdir -p "$(dirname "$OUTPUT")"

# Gabung dengan concat FILTER + re-encode, timestamp dinormalisasi.
# Concat demuxer stream-copy terbukti merusak timestamp chunk Remotion
# (durasi final menyusut ~separuh, video ngebut 2x) — jangan dipakai.
FPS="$(ffprobe -v error -select_streams v:0 -show_entries stream=avg_frame_rate -of csv=p=0 "${CHUNKS[0]}" | awk -F/ '{if ($2>0) printf "%.0f", $1/$2; else print 30}')"
[ -z "$FPS" ] && FPS=30
echo "FPS chunk terdeteksi: $FPS"
# Chunk tanpa audio (mis. VFX saja) tidak punya stream :a — deteksi dulu,
# jangan asumsikan audio selalu ada (penyebab gagal merge run #24).
HAS_AUDIO="$(ffprobe -v error -select_streams a -show_entries stream=index -of csv=p=0 "${CHUNKS[0]}" | head -1)"
INPUTS=(); FILTER=""
for i in "${!CHUNKS[@]}"; do
  INPUTS+=(-i "${CHUNKS[$i]}")
  FILTER+="[$i:v]setpts=PTS-STARTPTS,fps=$FPS[v$i];"
  [ -n "$HAS_AUDIO" ] && FILTER+="[$i:a]asetpts=PTS-STARTPTS[a$i];"
done
if [ -n "$HAS_AUDIO" ]; then
  for i in "${!CHUNKS[@]}"; do FILTER+="[v$i][a$i]"; done
  FILTER+="concat=n=${#CHUNKS[@]}:v=1:a=1[vout][aout]"
  ffmpeg -y -v error "${INPUTS[@]}" -filter_complex "$FILTER" \
    -map "[vout]" -map "[aout]" -r "$FPS" \
    -c:v libx264 -pix_fmt yuv420p -crf 16 -preset medium \
    -c:a aac -b:a 192k -movflags +faststart "$OUTPUT"
else
  echo "Chunk tanpa audio: merge video saja."
  for i in "${!CHUNKS[@]}"; do FILTER+="[v$i]"; done
  FILTER+="concat=n=${#CHUNKS[@]}:v=1:a=0[vout]"
  ffmpeg -y -v error "${INPUTS[@]}" -filter_complex "$FILTER" \
    -map "[vout]" -r "$FPS" \
    -c:v libx264 -pix_fmt yuv420p -crf 16 -preset medium \
    -movflags +faststart "$OUTPUT"
fi
echo "Merge concat-filter berhasil."

echo "Verifikasi ffprobe:"
ffprobe -v error -show_entries format=duration,size \
  -show_entries stream=codec_name,width,height,r_frame_rate \
  -of default=noprint_wrappers=1 "$OUTPUT"
