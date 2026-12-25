#!/usr/bin/env bash
# Buat inbox/project.zip dari folder demo/ (tanpa node_modules).
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p inbox
rm -f inbox/project.zip
(cd demo && zip -qr ../inbox/project.zip . -x 'node_modules/*' 'out/*' '*.mp4')
echo "Dibuat: inbox/project.zip ($(du -h inbox/project.zip | cut -f1))"
unzip -l inbox/project.zip
