#!/bin/sh
here="$(cd "$(dirname "$0")" && pwd)"
log="$1"; shift
CAPTURE_LOG="$log" HOOK="$here/hook.dylib" exec perl -e 'alarm 60; $ENV{DYLD_INSERT_LIBRARIES}=$ENV{HOOK}; exec @ARGV' "$here/harness" "$@"
