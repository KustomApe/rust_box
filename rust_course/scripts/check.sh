#!/usr/bin/env bash
# 使い方:
#   ./scripts/check.sh 3            # 第3章の演習をテスト
#   ./scripts/check.sh 3 --solution # 第3章の模範解答をテスト
#   ./scripts/check.sh all          # 全章の演習をテスト（進捗確認）
set -u
cd "$(dirname "$0")/.."

crate_for() {
  local n
  n=$(printf "%02d" "$1")
  ls -d ch${n}_* 2>/dev/null | head -1
}

run_one() {
  local crate="$1"; shift
  echo "=== ${crate} ==="
  cargo test -q -p "$crate" "$@" 2>&1
}

if [ $# -eq 0 ]; then
  sed -n '2,5p' "$0"; exit 1
fi

if [ "$1" = "all" ]; then
  shift
  pass=0; fail=0
  for d in ch*_*/; do
    c="${d%/}"
    if cargo test -q -p "$c" "$@" >/dev/null 2>&1; then
      echo "✅ $c"; pass=$((pass+1))
    else
      echo "⬜ $c"; fail=$((fail+1))
    fi
  done
  echo "完了: ${pass} / $((pass+fail)) 章"
  exit 0
fi

crate=$(crate_for "$1"); shift
[ -z "$crate" ] && { echo "章が見つかりません"; exit 1; }
if [ "${1:-}" = "--solution" ]; then
  run_one "$crate" --features solution
else
  run_one "$crate"
fi
