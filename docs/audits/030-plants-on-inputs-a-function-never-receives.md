# Audit 030 — plan M7 planted file-level mistakes in functions that see no files

**Severity:** low
**Tags:** plan, testing

## Symptom
T7 of [plan-M7.md](../specs/001-vernier/plan-M7.md) lists plants 19–21 against `passage_aggregates` and `sentence_aggregates`:
- 19: units pooled last file first;
- 20: run absences decided by the first file only;
- 21: the run's p90 is the worse of the files' p90s.

Both functions take the run's units already pooled, `&[(L, &Passage)]` and `&[(L, &SentenceAnalysis)]`, with `L` only `Clone`. They see no file, so none of the three mutants can be written in them. Pooling happens in the caller: T7's tests and, from T9, `summarize_run`. Found while planting T7 (after the repaired plan, 8d630ba).

## Root cause
Audit 029 rule 4 says each plant must mutate something its function receives. The repair of plan M7 applied that rule to the findings the review named (plant 40). It did not re-check the other plants against the signatures in the plan's own snippets. Plants 19–21 were written from the mistake to guard against ("pooling by file"), not from what the T7 functions receive.

## Fix
- T7 plants the nearest mutants its functions can hold. Plant 19 takes the units last first (`units.iter().rev()`) and is caught by W6 and P11. Plant 20 decides `any_parsed` from the first unit and is caught by P13. Both were seen red 3/3.
- The file-level mistakes move to T9, where `summarize_run` pools the files:
  - plant 21: `summarize_run` folds the files' p90s with `worse`. It is caught by the new witness W8b, `a_runs_p90_pools_its_files_units`, because P20 does not check the run's p90 value.
  - plant 19b: `summarize_run` pools the files last first. It is caught by P20.

## Rule
Before you plant, for every plant in a task, write the mutated line against the function's actual signature. If the line cannot be written there, move the plant to the task whose function receives that input. If no property there would catch it, add a witness for it.
