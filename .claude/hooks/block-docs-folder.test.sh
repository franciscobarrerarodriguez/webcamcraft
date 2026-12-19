#!/usr/bin/env bash

HOOK="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/block-docs-folder.sh"
ROOT="$(git -C "$(dirname "$HOOK")" rev-parse --show-toplevel 2>/dev/null || (cd "$(dirname "$HOOK")/../.." && pwd))"
OUTSIDE="$(mktemp -d)"
trap 'rm -rf "$OUTSIDE"' EXIT

FAIL=0
run() {
  local payload rc
  payload=$(python3 -c '
import json, sys
tool, value, cwd = sys.argv[1], sys.argv[2], sys.argv[3]
key = "command" if tool == "Bash" else ("notebook_path" if tool == "NotebookEdit" else "file_path")
print(json.dumps({"cwd": cwd, "tool_name": tool, "tool_input": {key: value}}))
' "$2" "$3" "$ROOT")
  printf '%s' "$payload" | bash "$HOOK" >/dev/null 2>&1
  rc=$?
  if [ "$rc" = "$1" ]; then
    printf '  ok   (exit %s)  %s %s\n' "$rc" "$2" "$3"
  else
    printf '  FAIL (exit %s, want %s)  %s %s\n' "$rc" "$1" "$2" "$3"
    FAIL=1
  fi
}

D='do''cs'

echo "== blocked: a file inside a docs folder =="
run 2 Write "$ROOT/$D/qa/specs/new-feature.md"
run 2 Write "$D/notes.md"
run 2 Edit "$ROOT/resources/$D/setup.md"
run 2 MultiEdit "$ROOT/src/Doc/readme.md"
run 2 Write "$ROOT/Documentation/guide.md"
run 2 NotebookEdit "$ROOT/$D/analysis.ipynb"

echo "== blocked: mkdir of a docs folder =="
run 2 Bash "mkdir $D"
run 2 Bash "mkdir -p $D/qa/specs"
run 2 Bash "mkdir -p resources/$D"
run 2 Bash "cd $ROOT && mkdir -p \"$ROOT/$D\""

echo "== allowed: resources and look-alike names =="
run 0 Write "$ROOT/resources/qa/specs/new-feature.md"
run 0 Write "$ROOT/resources/img/flow.png"
run 0 Write "$ROOT/$D.md"
run 0 Write "$ROOT/src/${D}_viewer/viewer.rs"
run 0 Edit "$ROOT/README.md"

echo "== allowed: build output, dependencies and paths outside a repo =="
run 0 Write "$ROOT/target/$D/webcamcraft/index.html"
run 0 Write "$ROOT/node_modules/some-lib/$D/readme.md"
run 0 Write "$ROOT/vendor/some/lib/$D/readme.md"
run 0 Write "$OUTSIDE/$D/readme.md"

echo "== allow file: listed product folders pass, the rest is still blocked =="
REPO="$OUTSIDE/repo"
mkdir -p "$REPO/.git" "$REPO/.claude/hooks"
printf '# public /%s route\nsrc/pages/%s/\n' "$D" "$D" > "$REPO/.claude/hooks/block-docs-folder.allow"
run 0 Write "$REPO/src/pages/$D/index.astro"
run 2 Write "$REPO/src/content/$D/guide.mdx"
run 2 Write "$REPO/$D/notes.md"

echo "== allowed: everyday commands =="
run 0 Bash "ls $D"
run 0 Bash "mkdir -p resources/qa/specs"
run 0 Bash "git mv a.md resources/a.md"
run 0 Bash "echo mkdir $D"
run 0 Bash "cargo doc --no-deps"

if [ "$FAIL" = 0 ]; then
  echo "ALL PASS"
else
  echo "FAILURES"
fi
exit "$FAIL"
