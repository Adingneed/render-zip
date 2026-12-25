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

# Cara cepat: stream copy (tanpa re-encode). Chunk dari render yang sama
# seharusnya identik codec/resolusi/fps sehingga ini berhasil.
if ffmpeg -y -v error -f concat -safe 0 -i "$LIST_FILE" -c copy "$OUTPUT"; then
  echo "Merge stream-copy berhasil."
else
  echo "Stream copy gagal, fallback re-encode libx264 + AAC..." >&2
  ffmpeg -y -v error -f concat -safe 0 -i "$LIST_FILE" \
    -c:v libx264 -pix_fmt yuv420p -crf 18 -preset medium \
    -c:a aac -b:a 192k -movflags +faststart "$OUTPUT"
  echo "Merge re-encode berhasil."
fi

echo "Verifikasi ffprobe:"
ffprobe -v error -show_entries format=duration,size \
  -show_entries stream=codec_name,width,height,r_frame_rate \
  -of default=noprint_wrappers=1 "$OUTPUT"
