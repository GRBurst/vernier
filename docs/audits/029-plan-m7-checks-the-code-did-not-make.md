# Audit 029 — plan M7 claimed checks the code could not make

**Severity:** medium
**Tags:** plan, process, testing, lint

## Symptom
The fresh-context review of [plan-M7.md](../specs/001-vernier/plan-M7.md) (3513880, `.sdd/m7-plan-review/findings.md`) rejected it with three blocking findings and nine others:
- B1: T16 would edit the intro sentence of the APPROVED delta 001, although D3 allows only ticks and `Status:` there.
- B2: criterion 5 names the run block in `text` or `compact`, but only the text run block had a red CLI test. A `print_run` matching `(Analyze, Text)` only survived all 50 plants.
- B3: T15's integration test `tests/model.rs` was to use `EXAMPLE_TEXT`, which is `pub(crate)` in the `#[cfg(test)]` module `src/testing.rs`, so the test could not compile. T15's dependency row did not list it.
- N1, N2: two snippets fail the gate. `(9 * n + 9) / 10` trips `clippy::manual_div_ceil`, and T11's `WholeJson::Run` is never built before T12, so rustc's `dead_code` denies it under `-D warnings`. The reviewer reproduced both with the pinned toolchain.
- N4, N5: plant 46 (a wrong union of broken rules) was reachable by no property because the union was built in `main`. Plant 40 was not constructible, since `file_line` receives no sentences. No test pinned `check`'s compact output or JSON `run` for two or more files, although the plan claimed existing tests did.

The plan was repaired before T1.

## Root cause
Audit 027's two checks were run on the library's unit tests, but not on what an integration test can see or on the formats a criterion lists.
- The plan mapped each criterion to a test by its main example (the text table), not by every format the criterion names.
- `cfg(test)` visibility was not checked: a helper the lib's unit tests share is not part of the crate an integration test links.
- The snippets were written as signatures and bodies but never compiled, so `clippy -D warnings` and rustc's dead-code lint never saw them.
- A plant was written from the intended behaviour, not from the function's actual inputs, so one plant mutated data the function never receives.
- An in-place edit the delta's own text asked for was planned without checking D3's list of sanctioned edits.

## Rule
Before a plan goes to review:
1. For each criterion, list every format, command and mode it names (`text` or `compact`, `analyze` and `check` alike). Each one gets a test that is seen red, or the plan states why an existing test already pins it, naming that test.
2. An integration test (`tests/*.rs`) uses only what is visible outside `cfg(test)`: public API, fixtures and its own helpers. The dependency table names the item and its visibility.
3. Compile every snippet in a scratch crate with the pinned `clippy -D warnings`, including rustc's `dead_code`. An enum variant or item that is first built in a later task is introduced in that task.
4. Each plant mutates something its function receives; for each one, name the input and the argument through which the mutant changes the output.
5. A planned edit of an approved spec or delta is checked against D3: only ticks and `Status:`. Anything else is HANDOVER text or a fold-back step.

The plan reviewer treats a violation of any of these as blocking.
