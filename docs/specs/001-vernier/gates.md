# Gate record — spec 001

Append-only (A2). One dated block per gate verdict; a re-decided gate adds a new block.
Verdict is `PASSED`, `FAILED` or `NOT_RUN` (with reason).

## Review — pass 1

- Verdict: NOT_RUN
- Date:
- Reviewer: fresh context (name the model)
- Blocking findings:
- Residue (left unrepaired, with where it went):

## Clarification

- Verdict: NOT_RUN
- Date:
- Decided by:
- Open questions: <count>, one line each: question → outcome (decided / answered / deferred to BACKLOG item / withdrawn)

## Spec-Approval

- Verdict: NOT_RUN
- Date:
- Decided by:

## Comprehension

- Verdict: NOT_RUN
- Date:
- Decided by:
- Questions (written by a fresh-context reviewer):
- The user's own words:

## Phase 2 — skipped by user direction (2026-09-26)

- Verdict: NOT_RUN — the user said "continue directly with implementation" at the start of the session.
- Date: 2026-09-26
- Decided by: the user
- Consequence: the spec stays `Draft`; each `[NEEDS CLARIFICATION]` marker is implemented with its stated fallback and stays open for a batched answer.
  Review, Clarification, Spec-Approval and Comprehension remain owed before any milestone is marked `DONE`.
- Friction recorded (A7): `docs/BACKLOG.md`, item "Phase 2 owed for spec 001".

## Clarification — 2026-09-26

- Verdict: PASSED
- Date: 2026-09-26
- Decided by: the user (markers 1, 9, 11 directly; the other ten by accepting the research answers in `2026-09-26-vernier-open-questions-answered.md` and asking for them to be written into the spec)
- Open questions: 13
  - 1 suggestions: generated rewrite or fixed advice → decided: fixed advice per rule
  - 2 authoritative sentence split → answered: UAX #29 per block, abbreviation merge list
  - 3 renumber content tokens → answered: renumber; PUNCT heads re-attached
  - 4 headings and alt text → answered: dropped (as implemented)
  - 5 plain text by extension → answered: `.md`/`.markdown`, any case (as implemented)
  - 6 syllable reference → answered: 500 frequent CMUdict words, ≥ 90 %
  - 7 proper nouns in complex words → answered: capitalization rule; suffix subtracted only when it is a syllable
  - 8 depth in edges or nodes → answered: edges, root = 0
  - 9 model license → decided: personal, non-commercial use; user-supplied CC BY-NC-SA UDPipe 1 model accepted; route still chosen by the M3b spike
  - 10 no model in CI → answered: no `--model-path` = surface only + notice; unusable `--model-path` = exit 2
  - 11 downloader → decided: none in this spec (new Non-Goal)
  - 12 nominalization false positives → answered: lemma, length ≥ 7, NOUN, pybiber-seeded stoplist
  - 13 diagnostic per sentence or per rule → answered: per sentence

## Review — pass 1 (2026-09-30)

- Verdict: FAILED
- Date: 2026-09-30
- Reviewer: fresh-context Claude (`spec-review1`); repairs applied by `spec-repair` on main's decisions of 2026-09-30.
- Blocking findings (finding → repair):
  - B1 the intro example contradicted M3b 5 and M5 1 (no `--model-path`, invented layout, 3 of 5 metrics) → replaced by the verbatim output of a run with `--model-path` (all five metric lines, exit 1); only the paths and the line are illustrative.
  - B2 sentences too long for the model were unspecified → new M3b criterion 1 (limit from `config.json`, surface metrics kept, one stderr notice with `PATH:LINE:COL`, pieces and limit, `absent (too long for the model)`); M3b 3 "within the model's limit"; M3a 1 "its tokens or that it is too long".
  - B3 the exit contract was incomplete → M5 2 lists every exit-2 cause (unreadable or non-UTF-8 file, model or ONNX Runtime not loadable, a sentence that cannot be parsed, named as `PATH:LINE:COL`), 2 over 1, usage error 2; the unreachable JSON-serialization exit is an Implementation Detail.
  - B4 "self-contained" and "readable model" were untrue or undefined → intro drops "self-contained"; Scope names ONNX Runtime ≥ 1.17 (`ORT_DYLIB_PATH` or the loader path); new Definition *Model*; M3b 6 names the directory and cause, processes no file, exits 2.
  - B5 M3b 2 was untestable and stale ("BEFORE model download", "only where the license permits") → README and spec state the license and the non-commercial training-data caveat; no-redistribution stays with the Non-Goals.
  - B6 MDD and depth assumed one root → Definitions *projected root* and *Content dependency*; M3a 2–4 divide by the number of content dependencies, the file MDD pools parsed sentences, depth counts from a projected root, MDD absent without a content dependency.
  - B7 center-embedding's "the subject's head verb" and "a clausal dependent" were ambiguous → M3a 6 as built: subject precedes its head in the content projection (any part of speech), the subtree of some content token with a clausal relation lies strictly between them.
  - B8 per-sentence values were promised but not output → intro and Scope: vernier reports each file's metrics and every flagged sentence; per-sentence values are library API (`analysis::analyze*`); M2 lead, M4 2 and M4 3 say so.
  - B9 the CLI surface was never listed → new M5 criterion 8 (both subcommands, all options and defaults as `--help` shows); M1 8 reduced to `clap` derive.
  - B10 the file-level metrics were not enumerated → new Definition *File metrics* (table label ↔ JSON key, when absent); M5 3 gives the JSON schema, M5 5 refers to the definition.
  - B11 the `-es` suffix rule read as stem+`ce`+`es` → M2 7 lists the literal endings (`ces`, `ges`, …, as in `sentences`, `packages`).
- Non-blocking findings (finding → repaired where):
  - N1 "words strictly between" ≠ *Word* → M3a 6 counts parser tokens whose form has a letter or digit.
  - N2 stale parentheticals → removed from M5 2, M3b 2, M1 8.
  - N3 UDPipe remnants in Provenance → marked superseded; the UDPipe-backend conditions (example test with GUM/ParTUT, README warning, model license) live in BACKLOG item 10.
  - N4 non-EARS FOR/BEFORE criteria → M1 4, M2 3, M3a 9, M5 6 ubiquitous; M3b 1 (spike) moved to Provenance as a fact (`7f60be9`).
  - N5 "at least 7 letters long" applied to the word → M4 1: the lemma has at least 7 letters.
  - N6 *Prose span* did not fit plain text; M1 2 omitted character references and images → both repaired.
  - N7 "readable" undefined → M1 6/7: readable as UTF-8; not UTF-8 is unreadable.
  - N8 center-embedding has no maximum → M5 1 "its maximum where it has one, and the flag, if raised"; `none`, too-long and no-dependency lines stated.
  - N9 colour rule unverified → M5 Implementation Detail marked unverified on a terminal (by-hand check owed, HANDOVER).
  - N10 clauses count content tokens only → M3a 5.
- Consequence: M3b is `IN PROGRESS`; its new criterion 1 stays `[ ]` because no automated test covers the stderr notice line (`eprintln!` in `src/main.rs` `process`). A by-hand run on 2026-09-30 printed it as specified. A unit test is owed; main is adding it.
- Residue: the user still has to confirm the as-built choices behind B6/B7 (HANDOVER, "M3a decisions to confirm"). A re-review (pass 2) is owed.

## Review — pass 1, follow-up (2026-09-30)

- The pass-1 repair (8723cc6) had written three code defects into the spec as built; that weakened a requirement (A2), so the code was fixed instead and the intended requirements restored:
  - passive voice was 0, not absent, when no sentence was parsed → fixed, M4 4 restored (5623baa, 84afe70, audit 014);
  - an absent MDD named the wrong reason in the table and the diagnostic → typed `Absence` (`no parse`, `too long for the model`, `no content dependency`), labels bound in File metrics, M3a 3 and M5 1 (54c7592, b9e0fa4, audit 015).
- The owed unit test for M3b criterion 1's notice exists (`each_too_long_sentence_gets_the_specified_notice`, b7bbf3d); M3b is `IMPLEMENTED` again.
- An empty file analyzed with a model reports MDD and passive voice absent (`no parse`): no sentence was parsed (main, 2026-09-30).
- Next: pass 2 by a fresh-context reviewer.

## Review — pass 2 (2026-09-30)

- Verdict: FAILED
- Date: 2026-09-30
- Reviewer: fresh-context Claude (`spec-review2`) at `f787be0`; repairs applied by `pass2-fix` on main's decisions of 2026-09-30.
- Blocking findings (finding → repair (commit)):
  - R2-B1 a closed stdout panicked with exit 101 (`println!`) → every stdout write goes through a fallible writer, a failed write exits 2 with one stderr line and no panic, M5 2 says so; tests `a_closed_stdout_exits_2_without_a_panic` (tests/cli.rs, seen 101 first) and `a_failed_write_exits_2` (src/main.rs); audit 016 (bf80c10); `clippy::print_stdout` denied outside tests (a9c1dfa).
  - R2-B2 "exit 0" (M1 6, M5 5) and "SHALL print one JSON document" (M5 3) contradicted the exit-2 paths → "unless M5 criterion 2 requires 2"; M5 3 applies when no usage error or model-load failure ends the run, and a file that cannot be read or has a sentence that cannot be parsed has no object (aa002d5); the `analyze` and `check` help say they exit 2 on an error (1f33921).
  - R2-B3 block prose also joins directly across a backslash escape → Definitions *Block prose* names it (`a\*b` reads `a*b`, verified in `inline_markup_joins_spans_directly`).
  - R2-B4 the user's Q-B answer "fixed advice per rule" had no criterion → new M5 criterion 9: one `= help:` line per flag in flag order, a fixed text per flag stated verbatim, `help` in JSON flags (schema_version 1), compact unchanged; the intro example re-run; audit 017 (a0d5e69).
  - R2-B5 M3a 3's "never `no parse`" covered files without a parsed sentence → the reason `no content dependency` is for a parsed sentence and a file with at least one parsed sentence; a file without one reads `no parse`.
  - R2-B6 `end_line`/`end_column`, `code` and `message` were unstated → M5 3 states them; stating the end exposed a defect: the end landed past closing markup when more prose followed (`*hi.* Then`), so the last character is mapped now; the M5 6 property covers ends and the one-line underline; audit 018 (aa002d5).
  - R2-B7 as-built choices on projected roots, depth and center-embedding were unconfirmed → one `[NEEDS CLARIFICATION: … Fallback: as built.]` marker each in M3a 2, 4 and 6, quoting the text before review pass 1; Provenance points at them.
- Non-blocking findings (finding → repair):
  - R2-N1 normative text without SHALL, unwanted behaviour as WHEN → SHALL added in M3a 3, M3b 1, M4 1, M4 4, M5 1, M5 3; M1 7, M2 4, M3a 8, M3b 6 use IF … THEN.
  - R2-N2 usage error and unparsable-sentence exit 2 untested → `a_usage_error_exits_2` (tests/cli.rs) and `a_sentence_that_cannot_be_parsed_exits_2` (src/main.rs, a test parser, no model) (bf80c10).
  - R2-N3 the model's label form was wrong (FEATS holds `|`) and incomplete → Definitions *Model*: labels 0 to n − 1 without a gap, UPOS before the first `|`, DEPREL after the last, label 0 reserved, goeswith, a root and another relation label required, the position limits.
  - R2-N4 *Block prose* covered only paragraphs → new Definition *Block*: a paragraph or a tight list item's text, split at every block-level start or end; in plain text a run of non-blank lines.
  - R2-N5 the tree check was attributed to the metric functions → M3a 8: `DependencyTree::new` returns the error (and lists all five causes).
  - R2-N6 the diagnostic's "verb" can be an adjective; the help said "from the root" → M3a 6 says a diagnostic calls the head the verb whatever its part of speech; the `--max-tree-depth` help says "from a projected root" and M3a 4 requires it, tested by `max_tree_depth_help_says_edges` (1f33921).
  - R2-N7 M5 3 "per file that was read and reported" narrowed plan-M5's "per readable file" → decision (main, 2026-09-30): a file with a sentence that cannot be parsed is not reported; exit 2.
  - R2-N8 Provenance omitted pass 1's follow-up → a line names audits 014 and 015 and the notice test.
  - R2-N9 the `no parse` causes omitted a file without sentences analyzed with a model → File metrics rows and M4 4 name "the file has no sentence".
- Repairs without a commit named are spec text, in the commit that adds this section.
- Consequence: every criterion keeps its tick; each is verified by a named test, the new M5 9 by `each_flag_carries_its_fixed_advice`, `the_text_ends_with_one_help_line_per_flag`, `the_text_gives_each_flags_advice_in_order` and `check_prints_a_cognitive_overload_diagnostic`.
- Residue: the three M3a markers await the user; a re-review (pass 3) is owed.
- Amended (main, 2026-09-30): M5 9 prints one `= help:` line per distinct flag kind, in first-occurrence order, so two center-embeddings get one line; JSON keeps `help` on every flag; test `two_center_embeddings_get_one_help_line` (src/diagnostic.rs).

## Review — pass 3 (2026-09-30)

- Verdict: FAILED
- Date: 2026-09-30
- Reviewer: fresh-context Claude (`spec-review3`, fresh context) at `cd086d3`; repairs applied by `pass3-fix` on main's decisions of 2026-09-30.
- Blocking findings (finding → repair (commit)):
  - R3-B1 a failed stderr write panicked with exit 101 (`eprintln!`; `2>/dev/full`, a closed stderr pipe) → every stderr write goes through a fallible writer (`say` in src/main.rs), a failed one is dropped and leaves the exit code to the other clauses; M5 2 has an IF … THEN clause for it; `clippy::print_stderr` denied outside tests and listed in ENGINEERING §8; tests `a_failed_stderr_write_keeps_the_exit_code` (tests/cli.rs: a closed stderr pipe and `/dev/full` for `check`, `check --format json` and `analyze` on a missing file, and `check` on a flagged file; seen 101 first) and its twin in src/main.rs (a refusing writer); audit 019 extends audit 016's rule to every standard stream (d30a683).
  - R3-B2 the load checked only part of *Model*: a `config.json` that did not match the graph passed, and every file then failed at its first sentence → *Model* states the graph contract (inputs exactly `input_ids` and `attention_mask`, a tensor output `logits` whose last dimension, where the graph states it, is the label count; a dynamic one is checked on every parse); `OnnxParser::load` checks it through the session's metadata (`check_graph`, `LoadError::Graph`), which states the width for the tested model (`[-1, -1, 2561]`), so M3b 6 holds as written; tests `a_graph_that_breaks_the_contract_is_refused`, `a_graph_with_the_contracts_inputs_and_width_fits` (src/onnx.rs), `a_model_whose_labels_do_not_match_its_logits_is_refused` (tests/onnx.rs, a four-label copy of `VERNIER_TEST_MODEL` under `CARGO_TARGET_TMPDIR`, seen loading first) and `a_model_whose_labels_do_not_match_its_graph_processes_no_file` (tests/model.rs); audit 021 (ed4c071).
  - R3-B3 *Model* allowed `max_position_embeddings` > `pad_token_id` + 1, so M3b 1's limit could be negative and was clamped to `max 0` → *Model* requires `max_position_embeddings` > `pad_token_id` + 4 (a limit of at least 1); `limits_from_config` refuses anything else as unusable (exit 2); tests `a_limit_below_one_piece_is_refused` (src/decoder.rs, a law over positions and pad ids) and `a_model_without_room_for_a_piece_is_named_and_exits_2` (tests/cli.rs), both seen failing first; audit 020 (ffe2727).
- Non-blocking findings (finding → repair):
  - N1 no test asserted `vernier: cannot write to stdout: <cause>` → `a_closed_stdout_exits_2_without_a_panic` asserts exactly that line (the cause of `EPIPE`) besides the no-model notice, and `a_failed_write_exits_2` asserts the whole stderr (d30a683).
  - N2 "a closed stdout exits 2" was false for `>&-` → Provenance's pass-2 line reads "a write to a stdout pipe whose reader has gone exits 2"; M5 2 says a stdout or stderr closed by the shell reads as `/dev/null`, verified by `a_closed_descriptor_reads_as_dev_null` (tests/cli.rs, `>&-`, `2>&-` and both: exit 1) (d30a683).
    The pass-2 block's R2-B1 line above ("a closed stdout panicked") is to be read as "a write to a stdout pipe whose reader has gone panicked".
  - N3 the underline counts display columns → M5 6 says so (a wide character takes two carets; line and column count scalar values); witness `the_underline_counts_display_columns` (src/diagnostic.rs: `漢字 is here now.`, columns 1 to 16, 17 carets) (b49b19a).
  - N4 M3a 6's marker bundled three decisions; M3a 5 "content tokens only" had none → three markers in M3a 6 (subject before head; head of any part of speech; tokens counted by letter or digit) and one in M3a 5, each quoting the text before review pass 1 with `Fallback: as built`.
  - N5 M5 3 "read and reported" was main's narrowing, not the user's → a marker in M5 3 (plan-M5 said every readable file; `Fallback: as built`); M5 3 names "parsed or located".
  - N6 M5 8 → "two subcommands besides clap's `help`", "as `vernier <COMMAND> --help` shows their names and defaults" (the `--max-mdd` bound is not in the help; `rejects_a_non_positive_or_non_finite_max_mdd` tests it).
  - N7 the abbreviation match was unstated → *Sentence*: the segment's last whitespace-separated token, leading non-alphanumerics stripped, equals a listed abbreviation case-sensitively (`(Dr.` merges; `etc.)` and `no.` end a sentence); witnesses `each_listed_abbreviation_merges`, `lowercase_no_does_not_merge` and the new `an_abbreviation_before_a_closing_bracket_ends_the_sentence` (src/sentence.rs, b49b19a).
  - N8 *Block prose* / *Block* → "every character of a span keeps its source position, while an inserted space has none and is never a sentence's first or last character"; a plain-text block is "one byte range of the file".
  - N9 `ExamineError::Locate` was an unlisted exit-2 cause → M5 Implementation Details list it (`cannot locate a sentence in PATH: <cause>`) beside the JSON-serialization exit, both unreached by a test.
  - N10 M4 3 → after a form the parser changed, a next form that is a prefix of the changed token's word, or equal to it, matches at that word, so a passive's position can be another word's (audit 009; `the_known_limit_of_a_substitution`).
  - N11 EARS → M3a 6 "a diagnostic SHALL call the head the verb"; M5 2 opens "WHEN no sentence is flagged, … SHALL exit 0, and WHEN at least one sentence is flagged, it SHALL exit 1"; M3b 2's model-license facts moved to Provenance, the criterion says the spec states them there.
- Repairs without a commit named are spec text, in the commit that adds this section.
- Consequence: every criterion keeps its tick, each verified by a named test (above, and in the pass-1 and pass-2 blocks); `just verify` passes, and the model-gated tests pass with `VERNIER_TEST_MODEL` set.
- Residue: seven `[NEEDS CLARIFICATION]` markers await the user (M3a 2, 4, 5, three in 6; M5 3); a re-review (pass 4, the last PROCESS allows) is owed.
- Amended (main, 2026-09-30): the graph contract of *Model* includes the element types (`input_ids` and `attention_mask` tensors of int64, `logits` a tensor of float32), checked at load by `check_graph` (`GraphError::InputType`, `GraphError::LogitsType`); tests `a_graph_that_breaks_the_contract_is_refused` and `a_graph_with_the_contracts_inputs_types_and_width_fits` (src/onnx.rs); the same gap as R3-B2, so audit 021 covers it.

## Review — pass 4 (2026-09-30)

- Verdict: FAILED
- Date: 2026-09-30
- Reviewer: fresh-context Claude (`spec-review4`, fresh context) at `582b9b1` (the same tree as `c6c3f15` after a history rewrite; review pass 1's commit `8723cc6` is now `f2d5974`); repairs applied by `pass4-fix` on main's decisions of 2026-09-30.
- Blocking findings (finding → repair (commit)):
  - R4-B1 M5 1 "underlining the sentence over all its lines" was false for a sentence over 8 or more source lines, which annotate-snippets folded (`...`) because the whole file went to `Snippet::source` with default folding → the renderer gets only the sentence's lines, with `line_start` and folding off (`sentence_lines` in src/diagnostic.rs); tests `check_shows_every_line_of_a_tall_sentence` (tests/cli.rs, `tests/fixtures/tall.md`, a sentence over 14 lines, every line shown and no `...`; seen folded first) and the property `the_text_shows_every_line_of_the_sentence` (src/diagnostic.rs, 1 to 30 lines; seen failing at 8 with folding on); audit 022 (4225653).
  - R4-B2 M5 2's stdout-failure clause was false for clap's help and version (`vernier check --help >/dev/full` and `vernier --version >/dev/full` exited 0 with an empty stderr) → `main` parses with `Cli::try_parse`, and `show_refusal` (src/main.rs) writes clap's rendering through vernier's writers: help and version on stdout (exit 0, or exit 2 with `vernier: cannot write to stdout: <cause>`), a usage error on stderr (exit 2), colour chosen as clap chooses it (`anstream`, `ColorChoice::Auto`); `clap::Parser::parse`, `parse_from` and `clap::error::Error::exit`, `print` are denied in clippy.toml and listed in ENGINEERING §8; M5 2 names help and version and clap's message on stderr; tests `help_or_version_into_a_failed_stdout_exits_2` (tests/cli.rs, eight command lines into a closed pipe and `/dev/full`; seen exiting 0 first), `help_or_version_is_clap_s_text`, `a_usage_error_is_clap_s_text_on_stderr` (tests/cli.rs), `help_or_version_is_written_through_the_fallible_stdout` and `a_usage_error_is_written_through_the_fallible_stderr` (src/main.rs) (072d30f); audit 023, not audit 019 again: 019's rule was right and applied to every write vernier makes, while these writes were clap's, which its lint cannot reach (d23f454).
  - R4-B3 M5 2's closed list of exit-2 causes omitted two that Implementation Details and M5 3 name → M5 2 lists "the JSON document cannot be serialized, or a sentence cannot be located in its file (these two: Implementation Details; no test reaches either)" (5679347).
  - R4-B4 M3b 6 "names a directory that is not a usable model" had narrowed the text before review pass 1, "a missing or unusable model" (`git show f2d5974^:docs/specs/001-vernier/spec.md`, line 132), and a regular file was reported as `does not exist` → M3b 6 covers a path that does not exist, a path that is not a directory and a directory that is not a usable model, each named with its cause; `LoadError::NotADirectory`, and `LoadError::NotAFile` for a model file that is not a regular file, from one metadata look (`kind_of` in src/onnx.rs); tests `a_missing_or_non_directory_model_path_names_its_cause` (tests/cli.rs, the exact stderr line for a missing path and a regular file; seen saying `does not exist` for the file first), `a_model_path_that_is_a_file_is_not_a_directory` and `a_model_file_that_is_a_directory_is_not_a_file` (tests/onnx.rs); audit 024, whose rule compares a repair's criterion diff against the text before review pass 1 (f91a6d0; spec text 5679347).
  - R4-B5 Scope's per-sentence values as library API only was main's decision in pass 1 (B8) without a marker, while before review pass 1 the spec said vernier "reports how hard each sentence is to read" and M2 and M4 said "per sentence and per file" → a `[NEEDS CLARIFICATION]` marker in Scope, in the reviewer's words, `Fallback: as built` (5679347).
- Non-blocking findings (finding → repair (commit)):
  - N1 M3b 1 "the sentence SHALL NOT change the exit code" was untested → `a_too_long_sentence_keeps_the_exit_code` (src/main.rs: a parser that finds every sentence too long; `check` 1 on `long.md`, else 0, the same codes as without a parser, in every format; seen failing with a too-long sentence counted as flagged) (4d2b3f1).
  - N2 *Position* did not say where a line ends → "A line ends after each `\n`; a `\r` is a character of its line", verified by `every_boundary_converts_to_the_scanned_position` (src/position.rs, lone `\r` among the generated line ends) (5679347).
  - N3 M5 6 did not say how a tab is shown → a tab is shown as four spaces and takes four carets, whatever its column; witness `a_tab_is_shown_four_columns_wide` (src/diagnostic.rs) (4d2b3f1; spec text 5679347).
  - N4 EARS → M5 2 "IF the shell closes stdout or stderr (`>&-`, `2>&-`), THEN the tool SHALL write to it as to `/dev/null`" (`a_closed_descriptor_reads_as_dev_null`); M4 3 "each passive SHALL also carry"; M4 1 "WHEN a sentence has no parse … WHEN it has a parse" (5679347).
  - N5 M4 3's known limit (audit 009) cannot arise with the ONNX parser, whose forms are slices of the sentence (`tokens` in src/decoder.rs; property P10 in src/decoder.rs) → M4 3 says so (5679347).
  - N6 M5 3's marker covered JSON only, while such a file is reported in no format (`process` returns no report; `a_sentence_that_cannot_be_parsed_exits_2` checks every format) → the marker in the reviewer's words (5679347).
  - N7 *Model*'s per-parse check was untested and compares the whole shape → *Model* states `[rows, width, labels]`; `check_logits`, extracted unchanged from `run_rows`, is tested by `a_parse_checks_the_whole_shape_of_the_logits` (src/onnx.rs) (4d2b3f1; spec text 5679347).
  - N8 *Block prose* names strikethrough, superscript and subscript, which never occur because src/prose.rs enables only tables, math and the two metadata blocks → *Block prose* says so, and M1 Implementation Details say no other option is enabled (5679347).
  - N9 `docs/examples/github-actions.yml` said exit 2 "when a file cannot be read" → "2 on any error (spec 001 M5 criterion 2)"; `tests/examples.rs` stays green (5679347).
- Consequence: every ticked criterion is verified by a named test (above, and in the pass-1 to pass-3 blocks), except M5 2's two exit-2 causes of R4-B3, which the criterion itself says no test reaches; `just verify` passes, and the model-gated tests pass with `VERNIER_TEST_MODEL` set.
- Residue: see the next section.

## Review — stopped after pass 4 (2026-09-30)

- Verdict: FAILED (PROCESS: stop after four passes; there is no pass 5).
- The residue goes to Clarification with the user:
  - The pass-4 repairs above, which no review has re-checked: R4-B1 (4225653), R4-B2 (072d30f, d23f454), R4-B3 (5679347), R4-B4 (f91a6d0, 5679347), R4-B5 (5679347), N1, N3 and N7 (4d2b3f1), N2, N4, N5, N6, N8 and N9 (5679347), and this record.
  - Eight open `[NEEDS CLARIFICATION]` markers in `spec.md`, each `Fallback: as built`:
    1. Scope, per-sentence values: the command line shows a sentence's values only in its diagnostic; before pass 1 the spec reported every sentence.
    2. M3a criterion 2: several projected roots; MDD divides by N − R and is absent without a content dependency (before pass 1: N − 1, one root).
    3. M3a criterion 4: depth counts from a projected root, content tokens only (before pass 1: from the root, any token).
    4. M3a criterion 5: only content tokens count as clauses (before pass 1: any token).
    5. M3a criterion 6: the subject must precede its head (before pass 1: either order).
    6. M3a criterion 6: the head may be of any part of speech and is still called the verb (before pass 1: the head verb).
    7. M3a criterion 6: the distance counts parser tokens with a letter or digit, not *Word*s (before pass 1: words).
    8. M5 criterion 3: a readable file with a sentence that cannot be parsed or located is reported in no format (plan-M5: the JSON lists every readable file).

## Clarification — 2026-09-30

- Verdict: PASSED
- Date: 2026-09-30
- Decided by: the user (question batch, 2026-09-30)
- Open questions: 8, each → criterion:
  - Scope: per-sentence values are library API; the command line shows a sentence's values only in its diagnostic → confirmed as built (Scope). User's note: the main goal is a diagnosis of the whole document; per-sentence output may be an addition; a document-level value should by default be the highest complexity found, not the average → BACKLOG item 11 (delta to specify).
  - M3a 2: several projected roots, MDD over content dependencies (N − R), absent without one → confirmed as built (M3a 2, 3).
  - M3a 4: depth from a projected root, content tokens only → confirmed as built (M3a 4).
  - M3a 5: only content tokens count as clauses → confirmed as built (M3a 5).
  - M3a 6a: subject before its head → confirmed as built (M3a 6).
  - M3a 6b: head of any part of speech, called "verb" in the diagnostic → confirmed as built (M3a 6).
  - M3a 6c: tokens with a letter or digit counted between subject and head → confirmed as built (M3a 6).
  - M5 3: a file with a sentence that cannot be parsed or located is reported in no format → confirmed as built (M5 3, M5 Implementation Details).
- Also decided: PROCESS Phase 2 Clarification maps every answer to a named criterion, Non-Goal or BACKLOG item and fails when one has none (audit 017's rule).

## Spec-Approval — 2026-09-30

- Verdict: PASSED
- Date: 2026-09-30
- Decided by: the user ("Approve spec 001", with the markers resolved as above). `**Status:**` → `Approved`; later changes go through deltas in `history/`.
- Residue carried: the review gate stopped after pass 4 (FAILED, see above); its pass-4 repairs were not re-reviewed.

## Comprehension — 2026-09-30

- Verdict: NOT_RUN — the user chose "Skip Comprehension for now".
- Date: 2026-09-30
- Questions (written by a fresh-context reviewer from spec.md only): kept for the next session (Q1 exit codes across a too-long, an unparsable and a flagged file; Q2 what runs without a model; Q3 what a LongSentence-only diagnostic lists). Expected answers are held back from the user until they answer.
- Consequence: owed before any milestone is marked `DONE` (BACKLOG item 2).

## Delta 001 — Review pass 1 — 2026-10-01

- Verdict: FAILED (6 blocking, 10 non-blocking), fresh-context reviewer `d001-review1` (Opus 5.5, high).
- Blocking: B1 center-embedding value of a sentence with several undefined; B2 MODIFIED blocks were fragments, a mock fold-back failed spec-check (unticked criteria in IMPLEMENTED M5, criterion without SHALL, M6 without anchor); B3 table cells and number formats undefined, `whole_file: null` ambiguous; B4 the 4-word floor's evidence omitted that the audits' metadata paragraph (6–9 words) survives it; B5 "p90 equals the max up to 10 sentences" false (up to 9), long-file gaps omitted; B6 no question whether "by default" means a selectable aggregate.
- Non-blocking: N1 worst value 0 named a position; N2 vacuous absence condition and reason text; N3 center-embedding has no maximum; N4 sentences too long for the model silently excluded; N5 MDD claim on 38 sentences, argue analytically; N6 key renames unlisted; N7 Scope wording; N8 append law ambiguous at text level; N9 README/BACKLOG/Provenance stale at fold-back, module is `json.rs`; N10 `just spec-check` cannot check a delta (friction, BACKLOG 13).
- Repairs (main, same day): delta rewritten with full replacement texts (Scope bullet, both Definitions entries, Provenance entry), the two M5 criteria REMOVED and carried whole by M6 criteria 6 and 7, M6 as `## M6` with anchor, an exact example table for `tests/fixtures/long.md`, cell and number formats, JSON shape without the null ambiguity, floor measured again (section *Candidate filters* of the measurement, program `floor.rs`): fallback now 8 words with all four options in the marker, p90 and aggregate selector as open questions. Stand-in for the Phase 1 deterministic gate: a mock fold-back (`.sdd/d001-fold/spec.md`: spec with M5 criteria 3 and 5 replaced and M6 appended; the record first said 4 and 6, wrong, review pass 2 D2-B1) passes `spec-check` with 0 errors.

## Delta 001 — Review pass 2 — 2026-10-01

- Verdict: FAILED (2 blocking, 9 non-blocking), fresh-context reviewer `d001-review2` (Opus 5.5, high). Pass-1 repairs B1, B3–B6 and N1, N2, N4, N6–N8 held; B2 and N9 in part; N5's bound was wrong.
- Blocking: D2-B1 the REMOVED block numbered the JSON and table criteria M5 4 and 6, they are 3 and 5 (a fold-back by number would delete compact output and positions); D2-B2 a worst nominalization ratio of 0 both "has no worst sentence" and printed a worst sentence's count.
- Non-blocking: N1 "surface sentence metrics" undefined; N2 MDD bound ≤ 2.0 with two roots, words ≠ content tokens; N3 stale references at fold-back (M5 c1, M3a c3), Provenance entry editing unclear, tests encoding the superseded criteria unnamed; N4 JSON place of `nominalizations`; N5 a center-embedding of 0 words confused with none; N6 fixture of M6 c9 unnamed; N7 corpus drifted (56 vs 58 files, delta in its own corpus); N8 missing question: unit of the readability scores; N9 missing question: run-level worst value.
- Repairs (main, same day): numbers 3 and 5 here and in pass 1's record; a worst ratio or clause count of 0 names no sentence and prints `0.000`/`0`; center-embedding candidates are sentences that have one, `none` when no parsed sentence has; c4 lists its metrics; *MODIFIED — references only* block; Provenance entry left as written; test rewrites named (A2); `nominalizations` a count in `metrics`; fixture `tests/fixtures/example.md`; corpus pinned to ecabef0 through `VERNIER_CORPUS` (main tables reproduce unchanged; candidate-filter numbers recomputed: nominalization ≥ 8 words 0.111, 86 unterminated of ≥ 8 words); questions 4 (unit) and 5 (run level) added. Mock fold-back with the references passes spec-check, 0 errors.

## Delta 001 — Review pass 3 — 2026-10-01

- Verdict: FAILED (2 blocking, 6 non-blocking), fresh-context reviewer `d001-review3` (Opus 5.5, high). All earlier repairs held except P1 N5/P2 N2 (half). Its own full fold-back passed spec-check; M6 c8's table and c9's values checked against the code and the model.
- Blocking: D3-B1 center-embedding with parsed sentences but none having one had two required results (none vs 0 without range), breaking c2's laws; D3-B2 the floor marker still said "97 long list items" (86, 7 over 25 words).
- Non-blocking: N1 words vs content tokens in the syntactic floor argument; N2 c8's FRE 55.13 sits on a rounding tie (exact 55.125); N3 column width per file unstated; N4 Provenance entry place, self-reference "of spec 001"; N5 fallbacks of questions 1, 2, 3, 5 had no carrier (PROCESS Clarification, audit 017), Out of scope had no fold-back target; N6 c9 lacked M3b c4's `VERNIER_TEST_MODEL` gating.
- Repairs (main, same day): c1 returns none for no candidate (center-embedding too), c2 names none the identity (monoid over `Option<Worst>`), `none` is a rendering rule in c6/c7; marker text 86/7; N1 wording; c7 rounds from the f64 result, c8 notes the tie; widths per file's table; Provenance place named, self-reference removed; Non-Goals bullets added as carriers for every fallback and both out-of-scope items, Open questions/Out of scope not folded back; c9 gated. Mock fold-back incl. Non-Goals passes spec-check, 0 errors.

## Delta 001 — Review pass 4 — 2026-10-01 (last pass; gate stops)

- Verdict: FAILED (1 blocking, 6 non-blocking), fresh-context reviewer `d001-review4` (Opus 5.5, high). Pass-3 repairs held; no repair narrowed an earlier one (diffs compared with the pre-review draft, audit 024's rule); its full fold-back passed spec-check with 0 markers; measurement rerun byte-identical; c8 and c9 confirmed against code and model.
- Blocking: D4-B1 the Non-Goal "`check` SHALL NOT print a per-file summary of worst values" contradicted M6 c6 (`check --format json` carries the file metrics, schema 2).
- Non-blocking: N1 "(question N)" and a fold-back instruction would dangle in the folded spec; N2 rounding of exact binary ties undefined (Rust rounds half to even); N3 center-embedding distance called "words" against M3a c6's tokens; N4 "every key always present" lost in pass 1 (audit 024 case); N5 "no row per sentence" covered `check --format compact`; N6 the aggregate Non-Goal also carries the whole-file-values marker; N7 "which stays as written" ambiguous.
- Repairs (main, same day, all applied; not re-reviewed, since PROCESS stops after four passes): Non-Goal and question 2's fallback limited to `check`'s text and compact output, its JSON changes like `analyze`'s; "(delta 001, question N)"; the fold-back instruction marked not folded back; half-to-even rounding stated; distance of M3a c6; `metrics` holds every key, always present; Non-Goal on rows names `analyze`; aggregate Non-Goal tagged with both; Provenance wording. Mock fold-back passes spec-check, 0 errors.
- Residue for the user: the review gate ends FAILED by count after four passes; the pass-4 repairs are small wording repairs, but unreviewed.

## Delta 001 — Clarification — 2026-12-08

- Verdict: PASSED
- Date: 2026-12-08
- Decided by: the user, who on 2026-12-08 delegated the eight open questions to the evidence; source: the evidence report [2026-12-08-vernier-open-questions-answered.md](2026-12-08-vernier-open-questions-answered.md) with [measurements/document-aggregates.md](measurements/document-aggregates.md) (commit e44ddfc), its verdict adopted in full by main (coordinator). The delta was rewritten without markers by `d001-rewrite`.
- Open questions: 8, each → carrier (M6 criteria as numbered in the delta):
  - 4 (unit): the worst sliding passage of about 100 words for FRE, FKGL, Fog and the nominalization ratio; sentence length and the syntactic metrics per sentence → Definitions *Passage*, *Unit and candidates of a metric*; M6 1, 4; Non-Goal "over a single sentence or a paragraph". Departs from the user's pick (sentence), by the delegation.
  - F (floor): none; the reason `no sentence of 8 words or more` is gone → Definitions *Unit and candidates of a metric*; M6 5.
  - W (whole-file values): stay in their own column → Definitions *File metrics*; M6 8, 9.
  - P (passive voice): the file's count with `in N of M sentences` (parsed sentences holding one; JSON `sentences_with_passive`, `parsed_sentences`), not the worst sentence's count → Definitions *File metrics*; M6 8, 9; Non-Goal on a worst passive count. Departs from the user's tick, by the delegation.
  - 1 (aggregate): `analyze --aggregate worst|p90`, default `worst`, no `mean`; p90 nearest rank over the same candidates, FRE at rank ⌈n/10⌉ → Definitions *Worst unit and 90th percentile*; M6 7, 10; Non-Goal on a mean.
  - 3 (p90 column): none; p90 only through the flag → M6 10; Non-Goal on a fixed percentile column.
  - 2 (`check` per-file line): yes, `text` only, `PATH: worst <label> <value> at LINE:COL (max <max>)` per broken rule, joined with `; ` → M6 13; Non-Goal on `compact`.
  - 5 (run level): yes, `analyze` run block (text, JSON `run`) and `check`'s last `run:` line, the same `Option<Worst>` fold → Definitions *Run metrics*; M6 8, 11, 12, 14.
- Also decided while rewriting (coordinator, 2026-12-08; each with its one-line reason in the delta's *Decisions*): a coverage passage ending with the file's last sentence where no passage does (the measured passages leave trailing sentences of 16 of 56 repository files in none; it changes the worst value in 2 files, recorded in the delta's Evidence); the run block and run line only for two or more reported files, JSON `run` `null` otherwise; a p90 value has a position (the first candidate with that value); `check --aggregate` is a usage error.
- Stand-in for the Phase 1 gate (BACKLOG 13): the delta folded into `.sdd/d001-fold/spec.md` (Scope bullet, six Definitions entries, Provenance entry, seven Non-Goals, M5 criteria 3 and 5 superseded, two references, M6 appended) passes `just spec-check` with 0 errors and 0 markers.
- Next: one fresh review pass of the rewritten delta, then Spec-Approval.

## Delta 001 — Clarification, follow-up — 2026-12-08

- Decided by: main (coordinator), on the rewrite's report; the delta stays without markers.
- Split: M6 (file level: passages, worst values, the whole-file column, passive voice, JSON `schema_version` 2, the table) and M7 (`--aggregate worst|p90`, the run level, `check`'s file and run lines), so that M6 lands runnable without M7; M7 keeps `schema_version` 2 (it only adds `aggregate` and `run`). The carriers of the entry above move: 4 → M6 1, 4, 10; F → M6 5; W and P → M6 7, 8; 1 → M7 1, 2, 9; 3 → M7 2; 2 → M7 6, 8; 5 → M7 3, 4, 5, 7, 8; M5 criteria 3 and 5 are superseded by M6 criteria 7 and 8.
- Witness: `tests/fixtures/tall.md`'s worst FKGL sat on a rounding tie (43.305; HANDOVER, known-bad approaches); the passage and run witnesses now use a new fixture, `tests/fixtures/passages.md`, whose text the delta gives (M6 10, M7 8, 9). Every value they render lies at least 0.04 of its last shown digit from a tie, checked on the exact rational value and the f64 result; `long.md`'s table (M6 9) rechecked the same way (closest: Fog 7.0955, 0.0495).
- The coverage measurement is committed: `measurements/document-aggregates/scripts/coverage.py` (in `run.sh`), table `results/coverage.md`; it reproduces 16 of 56 files with trailing sentences in no window and the 2 changed worst values.
- Stand-in for the Phase 1 gate: the folded copy `.sdd/d001-fold/spec.md` with M6 and M7 passes `just spec-check` with 0 errors and 0 markers.

## Delta 001 — Review pass 5 — 2026-12-08 (beyond PROCESS's four passes)

- Verdict: FAILED (2 blocking, 9 non-blocking, 1 Low, 1 Nit), fresh-context reviewer `d001-review5`. Every witness value was reproduced byte for byte; the fold-back passed spec-check; none of the pass 1–4 findings came back.
- Blocking: B1 M6 criterion 1 and *Passage* could not hold for a file under 100 words (the coverage clause fired vacuously); B2 the run's passive counts were undefined when some files have none.
- Non-blocking: N1 "files a run reports" depended on the format and left clean files open; N2 absence or `none` of run worst and p90 values unstated; N3 the spec intro's `check` example not modified by any block; N4 "paragraphs are the weakest unit" false; N5 p90 evidence measured on sentences, not passages; N6 the p90 position departs from the adopted report (left to the Spec-Approval question); N7 README edits at fold-back, before the code ships them; N8 "`check`'s output is unchanged in M6" against schema 2; N9 pass count (below). Low: Non-Goal on sentences clashes with one-sentence passages. Nit (a file named `run`): not repaired.
- Repairs (main, same commit, **not reviewed**): B1 the coverage clause applies only when the file's sentences hold at least 100 words; B2 a count that can be absent sums over the files where present, absent only when absent in every reported file; N1 *Run metrics* defines the files a run reports (read, every sentence parsed and located, clean files included) and M7 criterion 10 witnesses `check` on a flagged and a clean file; N2 run values absent with reason or `none` under the File-metrics conditions; N3 a MODIFIED block for the intro example (M7 re-runs it and sets its date); N4, N5 wording; N7 README edits move into the M6 and M7 commits; N8 wording; Low Non-Goal wording. Mock fold-back (`.sdd/d001-fold/spec.md`) passes spec-check, 0 errors.
- Friction (A7): pass 5 ran beyond PROCESS's limit of 4 passes, because the Clarification rewrite (e481fcb, 3c06c69) replaced most of the delta: a new text, not a repair of the reviewed one. Recorded as friction instead of working around the gate silently; BACKLOG item 14 proposes the clarification in PROCESS.

## Delta 001 — Spec-Approval — 2026-12-08

- Verdict: PASSED, granted by the user on 2026-12-08 ("Yes, approve with my answers and implement"), with the open answers delegated to evidence ("decide using scientific rigor by researching or spikes"); answers from the evidence report e44ddfc, written in by e481fcb, 3c06c69, bcfaec2.
- Conditions to confirm with the user in the session's final question batch (a later delta if overruled):
  1. Unit of FRE, FKGL, Fog and the nominalization ratio: ~100-word passages, not sentences (user had picked sentence).
  2. Passive voice: the file count with "in N of M sentences", not the worst sentence's count (user had ticked the latter).
  3. `--aggregate` offers `worst|p90`, no `mean`; the p90 row names its unit's position (the report had `-`).
- Residue: the pass-5 repairs (bcfaec2) are unreviewed (see Review pass 5).
- Conditions confirmed by the user on 2026-12-09 (question batch after the fold-back): 1 passages, 2 count with "in N of M sentences", 3 `worst|p90` without `mean`, all as built. No later delta needed.

## Comprehension — 2026-12-09

- Verdict: PASSED, decided by the user on 2026-12-09 ("PASSED: the corrections above match what I meant; mark spec 001 DONE"). Covers spec 001 as folded, delta 001 included.
- Questions: the three of *Comprehension — 2026-09-30* (Q1 exit codes and output across a too-long, an unparsable and a flagged file; Q2 what runs without a model; Q3 what a LongSentence-only diagnostic lists), asked after the user read `2026-12-09-what-vernier-does.md`.
- The user's own words: "q1: exit 2 (wins over exit 1). q2: worst sentences and passive voice (in N of M) needs models. q3: exit 1 and the location of the sentence".
- Gaps shown to the user against the expected answers (`.sdd/gates/comprehension-answers.md`): Q1 a.md keeps its surface metrics with syntax `absent (too long for the model)`, b.md's sentence named on stderr and b.md left out, c.md reported; Q2 worst values of the surface metrics work without a model, only the four syntactic metrics and passive voice need one, `absent (no parse)` never 0, so `check` fails only on sentence length; Q3 the diagnostic underlines the sentence, lists all five rule metrics and ends with `= help: Split the sentence into shorter ones.` The user confirmed the corrections match their intent.
- Consequence: with the user's by-hand review delegated to the overview, milestones M1–M7 are `DONE`.

## Delta 002 — Review pass 1 — 2026-12-09

- Verdict: FAILED (1 blocking, 6 non-blocking), fresh-context reviewer `d002-review1` (Opus 5.5, xhigh). Criteria 8 and 9's exact outputs, the JSON illustration and every Evidence number reproduced independently (81 files, 3375 sentences, 795 flagged rows); spec-check 0 errors; PROCESS §Deltas form held.
- Blocking: B1 M8 criteria 4 and 5's laws undefined when no row has a value (no sentence: no mean; no worst for MDD without a content dependency or without a parse).
- Non-blocking: N1 "only WHEN … exactly one sentence" readable as if-and-only-if (false: ratio 0 over two sentences); N2 Scope said rows hold passive positions, and the Non-Goal on a worst sentence's passive count read against rows; N3 center-embedding 0 in JSON both for none and distance 0, so "first row with that value" ambiguous; N4 Q1's marker did not name the criteria its other answer changes; N5 Q2 "yes" had no excerpt rules; N6 Scope bullet is the fourth, not the third.
- Repairs (main, same day): B1 the mean law holds when the file has a sentence, and with none there is no row and the value is `no sentences`; when no row has a value the file's worst is absent with its *File metrics* reason, center-embedding `none` when parsed. N1 "WHEN … SHALL …; otherwise no equality is required". N2 rows give the passive count, positions stay library API; that Non-Goal replaced in full with a sentence on rows. N3 a center-embedding of distance 0 is the first row whose flags hold `CenterEmbedding`. N4 Q1's marker names criteria 2, 3, 8, 9 and the Definitions row. N5 Q2 "yes" becomes a BACKLOG item, not M8. N6 "fourth bullet".

## Delta 002 — Review pass 2 — 2026-12-09

- Verdict: FAILED (1 blocking, 5 non-blocking, 1 nit), fresh-context reviewer `d002-review2` (Opus 5.5, xhigh). Pass-1 repairs held (edges match `worst.rs` `sentence_aggregates`/`unless_parsed`); criterion 8's rows and layout re-checked.
- Blocking: B1 pass 1's N2 repair put a "(replaced in full)" Non-Goal under `## REMOVED`, which holds old text, so a fold-back could delete it.
- Non-blocking: N1 Q1's marker omitted criterion 6's sentence, the *Sentence values* closing paragraph and the Scope wording; N2 "a row's … nominalization ratio" though the table has no ratio cell; N3 criterion 7's 1e-9 law vacuous for a file without sentences; N4 "no test of M1–M7 changes" false: 9 `FileReport { … }` literals (8 `src/json.rs`, 1 `tests/positions.rs`) gain `sentences`; N5 "`check` unchanged" though its JSON gains `"sentences": null` (delta and overview). Nit: pass 1's record says "criteria 4 and 5" for B1; they are M8 criteria 5 and 6.
- Repairs (main, same day): the block moved unchanged under `## MODIFIED` after Scope; Q1's marker names them; "a sentence's … ratio (JSON `nominalization_ratio`)"; criterion 7's law under "WHEN the file has a sentence"; the 9 literals named as construction changes and `tests/positions.rs` added to the touched files; "`check`'s text and compact output" unchanged; the nit is corrected by this record (gates.md is append-only).

## Delta 002 — Review pass 3 — 2026-12-09

- Verdict: PASSED (0 blocking, 4 non-blocking, 2 nits), fresh-context reviewer `d002-review3` (Opus 5.5, xhigh). Pass-2 repairs held; mock fold-back of all 7 blocks: spec-check 0 errors once Q1/Q2 are answered (2 `clarify-approved` errors with the markers in, as expected); criteria 8 and 9 re-rendered byte for byte; criteria 5–7 laws checked against `worst.rs` and `analysis.rs`.
- Non-blocking: N1 criterion 8 pins the file table's FRE 31.0375 and FKGL 10.545, exact decimal ties, not covered by the tie note; N2 Decision 2 and the overview still said `check` "untouched" though its JSON gains `"sentences": null`; N3 Non-Goals added without a place; N4 depth/clauses/center-embedding/passives "not parsed" without the table reason. Nits: flags depend on the thresholds, not on counts and parse alone; a missing comma in Q1's marker.
- Repairs (main, same day): N1 criterion 8 names the two ties, their f64 values and that the file table is M6's, unchanged (criterion 4); N2 "text and compact untouched, JSON gains `"sentences": null`" in Decision 2 and the overview; N3 "appended at the end of Non-Goals, in this order"; N4 "not parsed (reasons as for `MDD`)"; both nits. Review gate PASSED; spec-approval waits for the user's answers to Q1 and Q2 and the overview.

## Delta 002 — Clarification — 2026-12-09

- Verdict: PASSED. The user approved the conceptual overview (`2026-12-09-per-sentence-output-overview.md`: the switch, the columns, `check` untouched, the JSON array, `schema_version` 2) and answered both markers with the recommended option: Q1 a row shows the sentence's own FRE, FKGL and Fog (→ M8 criterion 2); Q2 no excerpt, the position only (→ Non-Goal "THE sentence table SHALL NOT show the sentence's text"). 0 markers left.

## Delta 002 — Spec-Approval — 2026-12-09

- Verdict: PASSED, granted by the user on 2026-12-09 ("Spec approved"), after reading the overview's plain-language reading of M8's nine criteria (8812697). Delta Status `APPROVED`.

## Delta 002 — Comprehension — 2026-12-09

- Verdict: PASSED, by the user on 2026-12-09 ("the correction matches what I meant; start M8"). Questions written by fresh-context reviewer `d002-comprehension` from the delta and overview (expected answers held back in `.sdd/gates/d002-comprehension.md`).
- Restatement: "metrics for each sentence".
- C1 (no-model columns): matched — position, words, FRE, FKGL, Fog, nominalizations, flags; the five parse columns only with a model, by design (M8 criterion 2).
- C2 (row FKGL above the file's worst): matched — the worst of FRE, FKGL, Fog and the ratio is over ~100-word passages (Definitions, *Sentence values*; M8 criterion 6).
- C3: half matched — `check --sentences` refused (M8 criterion 1); the user described JSON with the switch; corrected: without `--sentences` each file object holds `"sentences": null`, in `check` too (M8 criterion 7). The user confirmed the correction matches their intent.
- Phase 2 exit: Clarification, Spec-Approval and Comprehension all PASSED for delta 002.
