#!/usr/bin/env bash

set -uo pipefail

INPUT=$(cat)
FILE=$(printf '%s' "$INPUT" | python3 -c "import sys,json; d=json.load(sys.stdin); print(d.get('tool_input',{}).get('file_path',''))" 2>/dev/null)

[ -z "$FILE" ] && exit 0

BASE=$(basename "$FILE")

case "$BASE" in
  .env.example|.env.exp|.env.sample|*.env.example|*.env.exp|*.env.sample)
    exit 0
    ;;
  Cargo.lock)
    printf 'BLOCKED: %s is the cargo lockfile and must not be hand-edited. Change Cargo.toml and let cargo regenerate it (cargo build / cargo update -p <crate>).\n' "$FILE" >&2
    exit 2
    ;;
  .env|.env.*|*.env)
    printf 'BLOCKED: %s is a real environment file that may hold live secrets. Edit .env.example instead.\n' "$FILE" >&2
    exit 2
    ;;
esac

exit 0
