# Audit 027 — a plan's tasks were not checked against the code they use and the tests they turn red

**Severity:** medium
**Tags:** plan, process, testing

## Symptom
The fresh-context review of [plan-M6.md](../specs/001-vernier/plan-M6.md) (2026-12-08, `.sdd/m6-plan-review/findings.md`) rejected it with two blocking findings:
- B1: T1 could not build. Its property P6 drew documents from `testing::markdown_document`, but T3 created that generator.
- B2: T6 and T7 would turn `with_parse_takes_the_parse_metrics` (src/summary.rs) red, and neither task listed it under its changed tests. The test compared a parsed summary with an unparsed one plus three overridden fields. T6's passive-voice fields and T7's located worst values made the two differ. The pre-commit hook would have failed at those commits, and the implementer would have had to edit a test the plan did not name (A2).

The plan was repaired before T1 (`ce28545`). M6 shipped without either failure.

## Root cause
The plan was written per task, from the delta down: what each task proves and what it adds. Nobody walked the task order bottom-up against the code.
- For B1, the generator went into the task that first needed it for the plan's narrative. Each test's dependencies were not checked against the tasks before it.
- For B2, the changed-tests lists came from the delta's *superseded tests* and from the signatures each task changes. Tests that build a value of a changed type and compare it whole, such as a `FileSummary { .., ..other }` equality, were not searched for.

## Rule
Before a plan goes to review, run two checks and record both in the plan:
1. **Dependencies.** For each task in order, list every helper, generator, fixture and type its tests and code use. Each one must already exist in the repository or be created in that task or an earlier one.
2. **Turned-red tests.** For each type, field or signature a task changes, `rg` the tests that construct, compare or match it, including struct literals, `..` updates and whole-value `assert_eq!`. Each one is listed under that task's changed tests with its new law, or the plan states why the test stays green.

The plan reviewer checks both lists against the code. A missing entry is a blocking finding.
