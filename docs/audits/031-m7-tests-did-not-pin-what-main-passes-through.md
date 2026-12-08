# Audit 031 — M7 tests did not pin the thresholds and aggregate that `main.rs` passes through

**Severity:** low
**Tags:** testing, review

## Symptom
The M7 code review (accepted, 8d630ba..81a2a7a) planted four mutants in `src/main.rs` that `just verify` did not catch:
- `check`'s file line (`file_line`) and run line (`run_line`) took the default thresholds instead of the command line's: a `--max-sentence-len 10` run printed `(max 25)` in the lines and `(max 10)` in the diagnostic, all tests green.
- `analyze`'s run block took `Aggregate::Worst` instead of the one given: under `--aggregate p90` it printed the worst.

## Root cause
The plan's properties and plants (P24, P25, P21, W8b) call the library functions with thresholds and aggregate passed in directly, so a wrong value handed over by the shell is invisible to them. Every CLI test of the new lines used the defaults, or a fixture whose p90 equals its worst (`long.md` + `passages.md`), so the right and the wrong value print the same text. Audit 030 covered plants on inputs a function never receives; this is its converse, a value a function receives but the tests never vary at the call site.

## Fix
Two CLI tests in `tests/cli.rs`, each seen red against its plant:
- `check_lines_name_the_thresholds_the_command_line_gave`: `check --max-sentence-len 10 long.md nominal.md`; both file lines and the run line read `(max 10)` (plants: default thresholds at either call site).
- `analyze_p90_run_block_reads_the_pooled_p90`: `analyze --aggregate p90 passages.md passages.md`; the header reads `p90` and the sentence length 11, not 30 (plant: worst at the run block).

The remaining `Aggregate::Worst` in `check`'s run line stays, with a `// why:` comment: `check` judges by the worst and refuses `--aggregate` (delta 001, M7).

## Rule
When a plan lists the library properties of a feature that the shell feeds with an option (a threshold, an aggregate, a format), it also lists one CLI test per option and call site that gives the option a non-default value, on a fixture where the default and the given value print differently, and one plant per call site that replaces the value with the default.
