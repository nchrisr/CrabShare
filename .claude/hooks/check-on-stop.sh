#!/bin/bash
# Runs the fast checks when a turn ends with Rust code changed. A failure exits 2, which makes the
# agent fix it before finishing. It runs at the end of a turn rather than after each edit, because a
# multi-file change is often broken halfway through.

input=$(cat)

# Already continuing because of this hook: stop here so an unfixable failure can't loop forever.
if [ "$(printf '%s' "$input" | jq -r '.stop_hook_active // false')" = "true" ]; then
  exit 0
fi

cd "$CLAUDE_PROJECT_DIR" || exit 0

# Without a Rust toolchain there is nothing to run.
if ! command -v cargo >/dev/null 2>&1; then
  exit 0
fi

# Folders that hold the owner's local-only code: git-ignored, never committed, never seen by CI.
# Empty: the private files here are Markdown, which no check reads. Empty means every failure stops
# the turn.
local_only=()

# A failed check stops the turn, unless every path its output names is a git-ignored file inside one
# of those folders. That is reported to the owner instead, and the other checks still run. Any other
# path (tracked code, build output, one it can't find) stops the turn.
notes=""
failed() {
  local paths f d n=0 all_local=1 shown=""
  paths=$(printf '%s\n' "$2" | grep -oE '[A-Za-z0-9_.@-]*/[A-Za-z0-9_./@-]+\.[A-Za-z0-9]+' | sort -u)
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    n=$((n + 1)); f="${f#"$PWD"/}"; shown="$shown$f "
    inside=0
    for d in ${local_only[@]+"${local_only[@]}"}; do
      case "$f" in "${d%/}"/*) inside=1 ;; esac
    done
    if [ "$inside" = 0 ] || [ ! -f "$f" ] || ! git check-ignore -q "$f"; then all_local=0; fi
  done <<< "$paths"
  if [ "$n" -gt 0 ] && [ "$all_local" = 1 ]; then
    notes="${notes}$1 failed only in local-only files, which CI never sees: ${shown% }. Fix them, or leave those folders out of the project's checker configs. "
    return
  fi
  printf '%s failed. Fix this before finishing:\n%s\n' "$1" "$2" | tail -60 >&2
  exit 2
}

changed=$(
  git diff --name-only HEAD 2>/dev/null
  git ls-files --others --exclude-standard 2>/dev/null
)
# Docs can break from either side: a renamed function breaks a doc, and so does a doc edit. Fast, so
# it runs on any change. Warnings don't stop the turn; broken references do.
if [ -n "$changed" ] && [ -f scripts/doc-refs-check.py ]; then
  if ! output=$(python3 scripts/doc-refs-check.py 2>&1); then
    printf 'A doc points at code that has moved or gone. Fix the doc before finishing:\n%s\n' \
      "$output" | tail -40 >&2
    exit 2
  fi
fi

# AGENTS.md is read on every turn of every session, so it has a size budget. Checked only when this
# turn changed it, so it never blocks unrelated work.
budget="${AGENTS_MD_BUDGET:-250}"
if printf '%s\n' "$changed" | grep -qx 'AGENTS.md' && [ "$(wc -l < AGENTS.md)" -gt "$budget" ]; then
  printf 'AGENTS.md is %s lines, over its %s-line budget. Move detail into docs/ and leave a\n' \
    "$(wc -l < AGENTS.md | tr -d ' ')" "$budget" >&2
  printf 'one-line pointer saying when to read it.\n' >&2
  exit 2
fi

# Docs-only turns skip the Rust checks.
if ! printf '%s\n' "$changed" | grep -qE '\.(rs|toml)$'; then
  exit 0
fi

# rust-toolchain.toml pins the Rust version, and rustup would download a missing one on its own. A
# hook never downloads, so when the pinned version isn't installed, skip and tell the developer.
export RUSTUP_AUTO_INSTALL=0
if ! rustc --version >/dev/null 2>&1; then
  printf '{"systemMessage": "Skipped clippy and tests: the Rust version pinned in rust-toolchain.toml is not installed. Run: rustup toolchain install"}\n'
  exit 0
fi

# Cargo would also download crates missing from this machine, then run their build code. Offline, it
# fails instead, so look for missing crates first, reading only Cargo's own first error line. Any
# other problem, such as a Cargo.lock that is out of date, is left for clippy to fail on.
export CARGO_NET_OFFLINE=true
if ! output=$(cargo fetch --locked --quiet --color never --target host-tuple 2>&1); then
  error=$(printf '%s\n' "$output" | grep -m1 '^error: ')
  missing=0
  case "$error" in
    "error: failed to download "*) missing=1 ;;
    "error: failed to select a version for "*"(locked to "*) missing=1 ;;
    # Missing only if Cargo.lock lists it. If not, the lock is out of date or the name is wrong.
    "error: no matching package named "*)
      crate=$(printf '%s\n' "$error" | cut -d '`' -f 2)
      if grep -qxF "name = \"$crate\"" Cargo.lock; then missing=1; fi ;;
  esac
  if [ "$missing" = 1 ]; then
    printf '{"systemMessage": "Skipped clippy and tests: some crates in Cargo.lock are not downloaded on this machine. Run: cargo fetch --locked"}\n'
    exit 0
  fi
fi

output=$(cargo clippy --locked --all-targets --quiet -- -D warnings 2>&1) || failed Clippy "$output"
output=$(cargo test --locked --quiet 2>&1) || failed Tests "$output"

# Shown to the owner, without stopping the turn.
if [ -n "$notes" ]; then
  jq -n --arg m "$notes" '{systemMessage: $m}' 2>/dev/null || printf '%s\n' "$notes" >&2
fi
exit 0
