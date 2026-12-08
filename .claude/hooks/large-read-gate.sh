#!/bin/bash
# Stops the main agent from reading a large file whole. A full read stays in context and is paid for
# again on every later turn. Instead the agent reads only the lines it needs, or hands the question to
# the large-reader agent, which runs on a cheaper model and returns a short answer.
# The pattern comes from Spotify's shunt plugin (github.com/spotify/portal-ai-plugins, Apache-2.0).
# No code was copied.
# Claude Code runs it as a PreToolUse hook on Read. Exit 2 blocks the read and shows stderr to the agent.
# A read with a limit at or under the line limit always passes, so editing and debugging still work
# on exact lines. An offset alone doesn't: Read then returns the rest of the file.

input=$(cat)

limit="${LARGE_READ_LINES:-350}"

file=$(printf '%s' "$input" | jq -r '.tool_input.file_path // empty')
range=$(printf '%s' "$input" | jq -r '.tool_input.limit // empty')

# Nothing to check, or a read of at most $limit lines: let it through.
if [ -z "$file" ]; then
  exit 0
fi
if [ -n "$range" ] && [ "$range" -le "$limit" ] 2>/dev/null; then
  exit 0
fi

# Missing files, folders and binary files (images, PDFs) are left to Read.
if [ ! -f "$file" ] || ! grep -Iq . "$file" 2>/dev/null; then
  exit 0
fi

lines=$(wc -l < "$file" | tr -d ' ')
if [ "$lines" -le "$limit" ]; then
  exit 0
fi

cat >&2 <<EOF
$file is $lines lines. Reads of it need a limit of at most $limit lines. Do one of these instead:
- To edit or debug, find the spot with Grep, then Read only that range (offset and a limit).
- To understand it or answer a question about it, ask the large-reader agent: give it the question
  and the paths, and it returns a short answer. Check any line number it gives before you edit.
EOF
exit 2
