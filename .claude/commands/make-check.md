---
description: Turn something that went wrong into a check that fails by itself if it happens again, written and proven by agents that weren't there
argument-hint: <what went wrong>
---

Turn this into a check: $ARGUMENTS

Use it when the owner says "turn this into a check", or when something slipped through that a program could have caught. A check is a program: a type or lint rule, a guard test, a unit test. It runs with the commands under "Test" in `AGENTS.md`, so it fails in the Stop hook and in CI.

**The point is that this session doesn't write the check.** It saw the problem happen and it holds a theory of the cause, so a check it wrote would fit that theory and that one instance. A new agent gets only what was seen. Pass each agent only what's listed below. Don't explain the cause, the fix or what was tried.

1. **Write down what was seen,** in a scratch file outside the repo, and nothing else:
   - **Seen:** what happened, where (the screen, command or input), and how to make it happen.
   - **Expected:** what should have happened.
   - **State:** still present, or fixed, with the commit that fixed it, or "not committed yet".

   Leave out why it happened and how it was or should be fixed. If you can't describe it without them, ask the owner what they saw.

2. **Write the check.** Start the `check-writer` subagent with only: the branch and that scratch file. It reports back by itself; don't poll its output file from the shell or a monitor. If it reports that no program can check this, skip to step 5 and record the lesson as prose. If it flags something (a new dependency, a hook or CI change, an existing test in the way), that is the owner's call: ask before going on.

3. **Make a throwaway copy,** so the prover can break things without touching this checkout: `git worktree add --detach <a new folder outside the repo> HEAD`. That copy has only what's committed, and agents don't commit here, so bring the rest across: `git diff --binary HEAD` applied in the copy with `git apply` (skip it if the diff is empty), then each untracked file that is part of this work, the check-writer's included. Leave out files this session didn't create. Rust needs nothing installed; the first build there starts from nothing, so give it a few minutes.

4. **Prove the check.** Start the `check-prover` subagent with only: the throwaway copy's path, the check's file and name, the one-line rule from the check-writer's report, and the State line. Not the Seen line, and not the check-writer's reasoning.
   - **Holds:** go on.
   - **Too narrow, False alarm or Not run:** start a new `check-writer` with the scratch file and the prover's report word for word, then make a new copy and prove once more. If it still doesn't hold, stop: take both reports to the owner. Never a third round.

   Remove each throwaway copy when its prover has reported: `git worktree remove --force <folder>`, on that folder only.

5. **Record it.** Add one line to `docs/learnings.md`: the date, what happened, the rule, and where it's applied (the check's name and file, or `prose` and the card or `AGENTS.md` line that carries it). If it belongs to a system card, add it to that card's "How it breaks" and name the check under "Checks"; the owner reviews that line like any change to the harness files. Never write an unfixed security hole into either: keep it in chat until it's fixed.

6. **Confirm.** Run the check commands yourself. If State is "fixed", everything passes. If it is "still present", only the new check fails. The Stop hook will then stop the turn and ask for a fix: don't weaken, ignore or delete the check to get past it. Fix the problem as its own change, at the tier `AGENTS.md` gives it, and suggest one commit that holds the check and the fix together: the check alone would turn the build red. Agents don't commit.

7. **Tell the owner,** in a few lines: the rule, the check's name and file, what the prover tried, and anything flagged. A check alone is a tier 1 change. Then ask yourself: should the harness have caught this, in any project? If yes, offer a harness finding.
