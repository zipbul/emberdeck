#!/usr/bin/env bash
set -u
f="$1"; id="${f%.S1.01.pin.md}"
o="/home/revil/.claude/jobs/7fbd229b/tmp/measure-w/out/opus/${id}.S1.01.pin.r2"
[ -s "$o.txt" ] && exit 0
cd /home/revil/.claude/jobs/7fbd229b/tmp/measure-w
claude -p --model claude-opus-5-5 --tools "" --output-format json --no-session-persistence --strict-mcp-config --setting-sources "" < "/home/revil/.claude/jobs/7fbd229b/tmp/measure-w/packets/$f" > "$o.json" 2> "$o.err"
jq -r '.result' "$o.json" > "$o.txt"
