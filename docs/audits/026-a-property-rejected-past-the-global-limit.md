# Audit 026 — a property's `prop_assume!` rejected past proptest's global limit

**Severity:** medium
**Tags:** test, proptest, flaky

## Symptom
`a_file_under_100_words_is_its_own_worst_passage` (src/worst.rs, P11 of plan-M6, committed in M6 T3 `36d710d`) failed now and then with no change to the code under test: `Test aborted: Too many global rejects … successes: 240 … global rejects: 1024 … file.totals.words < PASSAGE_WORDS && !file.sentences.is_empty()`.
It failed twice in 18 plant runs of M6 T4 whose plants touched only `sentence_worsts`, and once in a loop of 7 plain runs.
A flaky test in `just verify` fails the pre-commit hook at random, and a plant run that sees it red counts a red the plant did not cause.

## Root cause
The property drew any `markdown_document()` and then `prop_assume!`d fewer than 100 words with a sentence; about four in five generated documents are longer, so 256 successes need about a thousand rejects, and every `prop_assume!` reject counts against proptest's global limit, `max_global_rejects` = 1024.
T3 ran the test a handful of times and each run happened to stay under the limit; nothing checked how many cases a precondition throws away.

## Rule
A property whose precondition rejects more than a small fraction of its generated inputs filters them in its strategy (`prop_filter`, counted against the local limit, 65536) or generates only the inputs it needs; `prop_assume!` stays for rare rejects.
Fixed by `short_documents()` in src/worst.rs (`markdown_document().prop_filter(…)`), the property unchanged; 60 runs in a row green afterwards, and plant 13 still turns it red 3/3.
