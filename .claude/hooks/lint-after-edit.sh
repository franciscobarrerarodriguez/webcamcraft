#!/usr/bin/env bash

set -uo pipefail

INPUT=$(cat)
FILE=$(printf '%s' "$INPUT" | python3 -c "import sys,json; d=json.load(sys.stdin); print(d.get('tool_input',{}).get('file_path',''))" 2>/dev/null)

[ -z "$FILE" ] && exit 0
[ ! -f "$FILE" ] && exit 0

REPO_ROOT=$(cd "$(dirname "$0")/../.." && pwd -P) || exit 0
FILE_DIR=$(cd "$(dirname "$FILE")" 2>/dev/null && pwd -P) || exit 0
FILE="$FILE_DIR/$(basename "$FILE")"

case "$FILE" in
  "$REPO_ROOT"/target/*|"$REPO_ROOT"/*/target/*)
    exit 0
    ;;
  "$REPO_ROOT"/*.rs)
    ;;
  *)
    exit 0
    ;;
esac

cd "$REPO_ROOT" || exit 0
[ -f Cargo.toml ] || exit 0
command -v rustfmt >/dev/null 2>&1 || exit 0
command -v cargo >/dev/null 2>&1 || exit 0

OUT=$(rustfmt --edition 2024 "$FILE" 2>&1)
if [ $? -ne 0 ]; then
  printf 'rustfmt failed on %s:\n%s\n' "$FILE" "$OUT" >&2
  exit 2
fi

OUT=$(cargo clippy --quiet --all-targets -- -D warnings 2>&1)
if [ $? -ne 0 ]; then
  printf 'Clippy found issues after editing %s:\n%s\n' "$FILE" "$OUT" >&2
  exit 2
fi

exit 0
