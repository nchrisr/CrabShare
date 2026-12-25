---
name: resource-limits
title: Resource limits
involvement: keep-me-posted
owns:
  - 'src/main.rs'
  - 'src/limits.rs'
watch:
  - 'max_(message|frame)_size\('
  - 'const (MAX|DEFAULT_MAX|MESSAGE)_\w+|Duration::from_\w+\('
---

# Resource limits

**Involvement:** keep-me-posted. Limits are tuning, until a public instance makes them a defence (D3).
**The question this card asks of every change:** what does one client get to use up, and how does the server get it back?

## Invariants (always true)
- Incoming WebSocket messages and frames are capped at `MAX_INCOMING_MESSAGE_BYTES` (16 KB), set before the upgrade.
- Each inbox holds at most `DEFAULT_MAX_MESSAGE_COUNT` messages.
- Each connection may send `MESSAGE_BURST` text and binary messages at once and `MESSAGE_PER_SECOND` after that (`MessageBudget`, D7). Pings, pongs and fragments are not counted. Messages over it are dropped, and the count is logged at debug on powers of two only.
- Every wait on a client has an end: a timeout, a closed socket, or a dropped connection.

## Tripwires (changes that pull you in, even from a trusted area)
- A changed size, count or timeout.

## How it breaks
- The WebSocket defaults allowed 64 MiB messages, fully buffered before being ignored, so a few connections could exhaust memory. Fixed by the 16 KB limits.

## Checks
- **Programs:** unit tests for `MessageBudget` in `src/limits.rs`.
- **Reviewer:** what is the worst case per connection, and times a thousand connections?

## Briefing
Each limit changed, its old and new value, and the worst case it allows.
