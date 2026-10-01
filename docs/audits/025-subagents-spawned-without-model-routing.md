# Audit 025 — subagents spawned without the user's model routing

**Severity:** medium
**Tags:** process, delegation, cost

## Symptom
Every subagent of spec 001 (planners, implementers, the spike, the four reviewers and their repairers, the comprehension-question writer) was spawned without `overrideModel` and `overrideThinkingLevel`, so each inherited the coordinator's model and effort (Opus 5.5 at `high`).
The user's global instructions (`~/.pi/agent/AGENTS.md`, *Model Routing*) require both on every spawn, chosen by capability tier, with a local-model availability check before the cheapest tier.
The user pointed it out on 2026-09-30 ("Remember @~/.pi/agent/AGENTS.md").
No result was wrong because of it: every task got the strongest tier, so the cost was quota, not quality; several runs ended in rate-limit and usage errors (M3b spike, M3b implementer, pass-4 repair), which a lower tier for bounded tasks would have spread.

## Root cause
The coordinator read the project's `AGENTS.md` at session start and followed it, but treated the user-level routing section as background rather than as a standing instruction that applies to each spawn; nothing in the spawn step forced the choice to be made.

## Rule
Before each `spawn_subagent`, the coordinator picks the tier from the routing table (bounded, specified, verifiable, low-risk, small, linear → local tier after the health/slot pre-flight; well-defined multi-file work → Sonnet; ambiguous, design, review of a whole spec, deep debugging → Opus) and passes both `overrideModel` and `overrideThinkingLevel` explicitly, never relying on inheritance.
For this repository: fresh-context spec review and design deltas are Opus (`high`); a planned multi-file milestone task is Sonnet (`medium`, `high` if tricky); a single-file test or fixture task with a `just verify` check is the local tier.
Infra errors move a running agent to the next route with `set_subagent_model` instead of respawning.
