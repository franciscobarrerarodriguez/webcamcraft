#!/usr/bin/env bash

set -uo pipefail

INPUT=$(cat)

OFFENDER=$(printf '%s' "$INPUT" | python3 -c '
import sys, json, re

try:
    data = json.load(sys.stdin)
except Exception:
    sys.exit(0)

command = data.get("tool_input", {}).get("command", "")
if not isinstance(command, str) or not command.strip():
    sys.exit(0)

forbidden = {"bun", "bunx", "npm", "npx", "pnpm", "pnpx", "yarn"}
wrappers = {"command", "env", "exec", "nohup", "sudo", "time"}

segments = re.split(r"(?:\|\||&&|[;&|\n()`])", command)
assignment = re.compile(r"^\w+=\S*$")

for segment in segments:
    tokens = segment.strip().split()
    while tokens:
        head = tokens[0]
        if assignment.match(head) or head in wrappers:
            tokens.pop(0)
        elif head == "rtk":
            tokens.pop(0)
            if tokens and tokens[0] == "proxy":
                tokens.pop(0)
        else:
            break
    if not tokens:
        continue
    binary = tokens[0].split("/")[-1]
    if binary in forbidden:
        print(binary)
        break
' 2>/dev/null)

if [ -n "$OFFENDER" ]; then
  printf 'Blocked: "%s" is not allowed — webcamcraft is a cargo-only Rust repo. Use cargo instead (cargo build, cargo run, cargo test, cargo add <crate>).\n' "$OFFENDER" >&2
  exit 2
fi

exit 0
