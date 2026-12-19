#!/usr/bin/env bash

set -uo pipefail

INPUT=$(cat)

FILE=$(printf '%s' "$INPUT" | python3 -c "import sys,json; d=json.load(sys.stdin); print(d.get('tool_input',{}).get('file_path',''))" 2>/dev/null)

BASE=$(basename "$FILE")
case "$BASE" in
  *.md|*.mdx|.env.example|.env.exp|.env.sample|*.env.example|*.env.exp|*.env.sample|Cargo.lock)
    exit 0
    ;;
esac

CONTENT=$(printf '%s' "$INPUT" | python3 -c "
import sys, json
d = json.load(sys.stdin)
ti = d.get('tool_input', {}) or {}
parts = []
if isinstance(ti.get('content'), str):
    parts.append(ti['content'])
if isinstance(ti.get('new_string'), str):
    parts.append(ti['new_string'])
for e in ti.get('edits', []) or []:
    if isinstance(e, dict) and isinstance(e.get('new_string'), str):
        parts.append(e['new_string'])
sys.stdout.write('\n'.join(parts))
" 2>/dev/null)

[ -z "$CONTENT" ] && exit 0

if printf '%s' "$CONTENT" | grep -Eq 'sk-[A-Za-z0-9]{20,}|AKIA[0-9A-Z]{16}'; then
  printf 'BLOCKED: %s contains what looks like a hardcoded secret (sk-... OpenAI key or AKIA... AWS access key id). Read it from the environment or the macOS Keychain at runtime instead of inlining it.\n' "$FILE" >&2
  exit 2
fi

exit 0
