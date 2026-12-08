# Audit 028 — plan ticks pushed two task commits past five files

**Severity:** low
**Tags:** process, plan, commit

## Symptom
The M6 review (`.sdd/m6-review/findings.md`, L2) found that commits `4b3304c` (M6 T5) and `7ab9f24` (M6 T7) each touch 6 files. Both contain their task's 5 planned files (`src/summary.rs`, `src/main.rs`, `src/json.rs`, `tests/cli.rs`, `tests/positions.rs`) plus `docs/specs/001-vernier/plan-M6.md`, which got the task's status and its plant ticks.
That breaks A3 ("a task touching more than 5 files is split"). It also breaks the plan's own rule: "Plan ticks go in the task's commit when it stays ≤ 5 files, else in T13". The plan's principles check even names T5 and T7 as the tasks at exactly 5.
The extra file holds only plan text, so no code is at risk.

## Root cause
The implementer ticked the plan with `.sdd/m6/tick.py` at the end of every task and staged it with the task's files out of habit. The plan's conditional rule was never checked against the actual staged set. Nothing enforces the limit: the pre-commit hook runs `just verify` and the commit-message tier check, but it does not count files.

## Rule
Before each task commit, count the staged files (`git diff --cached --name-only | wc -l`), plan and docs included.
If the plan ticks would take the count above 5, leave them out of the task commit. Record them in the close-out task, or in a separate plan-only commit straight after the task commit.
A plan that puts a task at exactly 5 files marks that task "ticks deferred" in its task table, so the implementer does not have to remember the conditional.
No gate enforces this yet. A pre-commit check that fails above 5 staged files without a split marker would be the gate. It is proposed in `docs/HANDOVER.md` and not added here.
