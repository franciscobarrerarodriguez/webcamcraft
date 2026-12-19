#!/usr/bin/env bash

set -uo pipefail

INPUT=$(cat)

HOOK_PROJECT_ROOT=$(cd "$(dirname "$0")/../.." 2>/dev/null && pwd) || HOOK_PROJECT_ROOT=""
export HOOK_PROJECT_ROOT

printf '%s' "$INPUT" | python3 -c '
import json
import os
import re
import shlex
import sys

FORBIDDEN = {"doc", "docs", "documentation"}
SKIPPED = {"node_modules", "target", "vendor"}
PROJECT_ROOT = os.environ.get("HOOK_PROJECT_ROOT", "")

def block(target):
    sys.stderr.write(
        "BLOCKED: \"%s\" is inside a docs folder.\n"
        "AGENTS.md forbids a docs/ (doc/, documentation/) folder anywhere in the project.\n"
        "Put documentation, specs, research and media under resources/ at the project root,\n"
        "e.g. resources/qa/specs/<slug>.md or resources/img/<name>.png.\n" % target
    )
    sys.exit(2)

def repo_root(path):
    current = os.path.dirname(path)
    while True:
        if os.path.exists(os.path.join(current, ".git")):
            return current
        parent = os.path.dirname(current)
        if parent == current:
            break
        current = parent
    if PROJECT_ROOT and path.startswith(PROJECT_ROOT + os.sep):
        return PROJECT_ROOT
    return None

def allowed_prefixes(root):
    try:
        with open(os.path.join(root, ".claude", "hooks", "block-docs-folder.allow")) as handle:
            lines = handle.read().splitlines()
    except OSError:
        return []
    return [line.strip().strip("/") + "/" for line in lines if line.strip() and not line.strip().startswith("#")]

def crosses_forbidden(path):
    root = repo_root(path)
    if root is None:
        return False
    relative = os.path.relpath(path, root)
    if any(relative.startswith(prefix) for prefix in allowed_prefixes(root)):
        return False
    folders = relative.split(os.sep)[:-1]
    for folder in folders:
        if folder in SKIPPED:
            return False
        if folder.lower() in FORBIDDEN:
            return True
    return False

data = json.load(sys.stdin)
args = data.get("tool_input", {})
cwd = data.get("cwd") or os.getcwd()

if data.get("tool_name") == "Bash":
    command = args.get("command", "")
    for segment in re.split(r"&&|\|\||[;&|\n]", command):
        try:
            words = shlex.split(segment)
        except ValueError:
            words = segment.split()
        if not words or os.path.basename(words[0]) != "mkdir":
            continue
        for word in words[1:]:
            if word.startswith("-"):
                continue
            target = os.path.normpath(os.path.join(cwd, word))
            if crosses_forbidden(os.path.join(target, "x")):
                block(word)
    sys.exit(0)

path = args.get("file_path") or args.get("notebook_path") or ""

if not path:
    sys.exit(0)

path = os.path.normpath(os.path.join(cwd, path))

if crosses_forbidden(path):
    block(path)

sys.exit(0)
'
