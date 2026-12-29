# Learnings

What this project has taught the agents working on it, newest first. One line each, and each says where the lesson is applied. A lesson is applied when a program enforces it; one that no program can check says `prose` and names the card or `AGENTS.md` line that carries it.

Read this before writing a spec, and before reviewing a change in the same area. It isn't loaded on every turn.

None yet.

## Adding a line

The shape:

```markdown
- **<YYYY-MM-DD>:** <what happened, in one line>. **Rule:** <what must be true from now on>. **Applied:** <`the check's name`, `path/to/its/file`>, or prose: <card or `AGENTS.md` section>
```

- **When:** `/make-check` finishes; the owner corrects the same thing a second time; a review finds something that will outlast its change.
- **What goes here:** what this project and its subject taught. A lesson about how agents work, true in any project, is a harness finding as well.
- **Write the check's file as a path in backticks,** so `scripts/doc-refs-check.py` fails if the check is moved or deleted.
- **A prose line is a debt.** When a program can check it later, run `/make-check` and replace `prose` with the check.
- **Keep it under 80 lines.** When several lines are covered by one check, merge them into one.
- Never an unfixed security hole.
