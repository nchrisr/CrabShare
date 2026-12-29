---
description: Write a decision-based spec for a tier 2 or 3 change, then stop before any code
argument-hint: <what to build, or a milestone such as M2>
---

Write a spec for: $ARGUMENTS

Don't edit code. If the request already reads like a spec, or says it's approved, it's your first draft: do every step anyway. Approving a task doesn't skip the critic.

1. **Understand it.** Read the milestone in `docs/ROADMAP.md` if one is named, the settled entries in `docs/DECISIONS.md`, `docs/learnings.md`, and the code involved. A lesson there about this area is a constraint on the plan. A decision that names a deleted spec can be read from git history (see `AGENTS.md`). Check assumptions against the running server where you can, not just the files.
2. **Pick the tier** using the table in `AGENTS.md`, and say why. A tier 1 change doesn't need a spec, so say so and stop. A change that adds or alters a one-way door (the list is in `AGENTS.md`) is tier 3, whatever else it is.
3. **Name the systems.** Which cards in `docs/systems/` does this touch, and what is each set to? A change that trips a tripwire counts as teach-me for that card.
4. **Write the spec** in this shape, kept short:

   ```markdown
   # <Title>

   **Tier:** 2 or 3, and why
   **Systems:** <card> (<setting>), ...
   **Why:** the problem and who it affects, stated in full

   ## Decisions
   ### <Decision>
   - **Options:** what was considered
   - **Chosen:** which, and why
   - **Still uncertain:** what we don't know yet

   Code the design needs written out by hand that repeats or does nothing (the same block several times, empty trait implementations) is a decision too. Its options: `derive` or another built-in shortcut, a well-known crate, and a simpler design that doesn't need the code. Give the cost of each before choosing to write it by hand.

   ## How it could go wrong
   For each teach-me system: the two or three realistic failures, and what catches each.

   ## One-way doors
   Each thing this change can do that can't be taken back: something made public, a message or file that reaches a person, data deleted or overwritten, a write to someone else's system. If there are none, say "None" and how you checked. For each:
   - **Made two-way by:** a flag that starts off, a step to confirm or cancel, a backup taken first. Or "can't be", and why.
   - **Proven without opening it:** a dry run, a fake, or two tabs on one machine.
   - **First real run:** an owner step: the smallest reach first, who or what it can touch, and what to look at before and after.

   ## Changes
   Each file, and what changes in it: behaviour, types and function signatures. No implementation bodies.

   ## Testing
   What proves it works (unit tests, a `websocat` or two-tab check), and what can't be checked here.

   ## Owner steps
   Anything the owner has to do, in order, including the first real run of each one-way door.
   ```

5. **Tier 3 only:** run the `spec-critic` subagent on it and wait for its report. Check its findings, fix the spec for the ones that hold up, and report which you rejected and why. If a fix changed a chosen option under Decisions or added a file to Changes, run the critic once more on the new spec. If that second report also forces a redesign, don't run it a third time: take both reports to the owner.
6. **Save it** as `docs/specs/YYYY-MM-DD_short-name.md`, following `docs/specs/README.md`. If it describes an unfixed security hole, don't save it: keep it in chat.
7. **Stop.** Walk the owner through it one decision at a time, waiting for a go-ahead after each, and wait for approval before any code is written. After it's built, run `/review-loop`.
