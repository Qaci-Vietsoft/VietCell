#!/usr/bin/env bash
# Chạy mọi probe CLI trong probes/ và ghi kết quả vào out/.
# Dùng: bash run-probes.sh <đường-dẫn-vietcell-cli.exe> <thư-mục-làm-việc-tạm (dạng C:/...)>
# Mỗi probe chạy trong một tiến trình `vietcell-cli script --json` mới (sổ tính mới, trang "Trang 1").
# `script` dừng ở lệnh thất bại đầu tiên, nên lệnh bị kỳ vọng từ chối luôn đặt ở cuối probe.
set -u
CLI="$1"; WORK="$2"
HERE="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$HERE/out"
for p in "$HERE"/probes/p*.txt; do
  name="$(basename "$p" .txt)"
  sed "s#OUTDIR#$WORK#g" "$p" > "$HERE/out/$name.script.txt"
  ( cd "$WORK" && "$CLI" script --json < "$HERE/out/$name.script.txt" ) > "$HERE/out/$name.json" 2>&1
  code=$?
  echo "exit=$code" >> "$HERE/out/$name.json"
  rm -f "$HERE/out/$name.script.txt"
  printf '%-55s exit=%s  last: %s\n' "$name" "$code" "$(grep -v '^exit=' "$HERE/out/$name.json" | tail -1 | cut -c1-220)"
done
