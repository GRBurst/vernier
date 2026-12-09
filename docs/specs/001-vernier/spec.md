# Spec 001 — vernier: Markdown readability and syntactic-complexity analyzer

**Status:** Approved

`vernier` is a Linux CLI in Rust that reads Markdown or plain-text files, keeps only the prose, and reports each file's metrics and every sentence that breaks a rule, with its line and column.
It computes classical surface metrics (Flesch Reading Ease, Flesch-Kincaid Grade, Gunning Fog) and syntactic metrics from a Universal Dependencies parse (mean dependency distance, tree depth, subordinate clauses, center-embedding), plus nominalization density and passive voice.
Each sentence that breaks a rule is rendered like a compiler diagnostic, as one compact line, or as JSON for CI.

Example (M5, M7), with a model:

```text
$ vernier check --model-path models/roberta-base-english-ud-goeswith-onnx docs/architecture.md
warning[CognitiveOverload]: Sentence exceeds human working-memory capacity
  --> docs/architecture.md:42:1
   |
42 | The proposal, which the executive committee rejected after extensive deliberation, caused significant delays.
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = metrics:
     - words: 13 (max 25)
     - mean dependency distance: 2.67 (max 3.00)
     - tree depth: 4 edges (max 5)
     - subordinate clauses: 1 (max 2)
     - center-embedding: subject "proposal" separated from verb "caused" by 8 words (CenterEmbedding)
   = help: Move the clause between the subject and its verb after the verb, or make it a sentence of its own.

docs/architecture.md: worst center-embedding 8 at 42:1

$ echo $?
1
```

This is the verbatim output of this command (2026-12-08), run on a file `docs/architecture.md` whose line 42 is the M3a example sentence, with the tested model (M3b) in `models/roberta-base-english-ud-goeswith-onnx`.

**Scope:**

- English prose in `.md` and plain-text files; one binary, no Python, JVM or PyTorch at runtime.
- Two commands: `vernier analyze <FILE>...` (report) and `vernier check <FILE>...` (lint, exit code).
- Syntactic metrics need a model (see Definitions) supplied by the user with `--model-path`, and ONNX Runtime ≥ 1.17 as a shared library, loaded from `ORT_DYLIB_PATH` or else as `libonnxruntime.so` from the loader's path (M3b); without `--model-path` neither is needed.
- The command line reports each file's metrics (see *File metrics*): for each passage or sentence metric, the value and position of the file's worst passage or sentence (or, with `analyze --aggregate p90`, its 90th percentile), and the whole-file value beside it where the metric has one; the same over all files of a run of two or more (see *Run metrics*); and a diagnostic for every sentence that breaks a rule, after which `check`'s text names the worst value of each rule a file or the run breaks.
  The per-sentence values (surface scores, nominalization ratio, passive constructions with their positions, syntactic metrics) are library API (`analysis::analyze`, `analysis::analyze_parsed`); `analyze --sentences` prints a row of them per sentence, with the passive constructions as a count whose positions stay library API (see *Sentence values*, M8), and otherwise the command line shows a sentence's values only as the worst or 90th-percentile value of a sentence metric or in its diagnostic.

**Non-Goals:**

- THE tool SHALL NOT analyze languages other than English in this spec.
- THE tool SHALL NOT bundle a parser model in the binary or the repository (the user supplies it; license in M3b).
- THE tool SHALL NOT rewrite the user's text; suggestions are fixed advice per rule (M5 criterion 9), never generated sentences.
- THE tool SHALL NOT read a configuration file in this spec; thresholds come from flags only.
- THE tool SHALL NOT download a parser model in this spec; a model reaches the tool only through `--model-path`.
- THE `check` command SHALL NOT gain rules on surface scores; it keeps its five rules.
- THE tool SHALL NOT use the sentence or the paragraph as the unit of the worst or 90th-percentile FRE, FKGL, Fog or nominalization ratio; their unit is the passage (Definitions), which may be one sentence.
- THE tool SHALL NOT offer a mean aggregate; the whole-file value stands for a file's average, from which the sentence mean barely differs.
- THE tool SHALL NOT print a fixed percentile column; the 90th percentile is shown only through `analyze --aggregate p90`.
- THE tool SHALL NOT report the passive count of a file's worst sentence or passage; passive voice stays the file's count, with the parsed sentences that hold one. The rows of `analyze --sentences` show every parsed sentence's own count (M8), not a worst.
- THE `check` command SHALL NOT print its worst-value lines (M7 criteria 6 and 7) in the `compact` format, whose every line is a diagnostic; its JSON carries the file and run metrics instead (M6 criterion 7, M7 criterion 4).
- THE `check` command SHALL NOT print sentence rows; `--sentences` belongs to `analyze` (M8 criterion 1).
- THE sentence table SHALL NOT be sorted, filtered or cut short: every sentence gets a row, in source order, and no row is left out for its values.
- THE tool SHALL NOT print a row per passage, nor a sentence table for a run.
- THE sentence table SHALL NOT be fitted to the terminal's width; like the file and run tables, it is as wide as its cells.
- THE sentence table SHALL NOT show the sentence's text; a row names its sentence by position, as a diagnostic's `-->` line does. (Clarified by the user on 2026-12-09, Q2: the recommended answer.)

**Provenance:**

- Drafted from the user's project description of 2026-09-26 ("Project Specification: Standalone Markdown Cognitive Readability & Syntactic Complexity Analyzer in Rust").
- Decided by the user on 2026-09-26: the center-embedding distance counts the words strictly between subject and verb (the example's "9" became 8); the parser choice (udpipe vs ONNX via `ort`) stays open until a spike at the start of M3b; the model license is checked before M3b and no model is bundled.
  The open parser choice is superseded by the decision of 2026-09-27 below.
- Clarified by the user on 2026-09-26 (evidence: [open-questions report](2026-09-26-vernier-open-questions-answered.md), [research/](research/)): suggestions are fixed advice per rule (no criterion carried this answer until review pass 2 added M5 criterion 9); vernier is for personal, non-commercial use, so the CC BY-NC-SA 4.0 UDPipe 1 English model is acceptable when the user supplies it; no downloader; the parser route is still chosen by the M3b spike. The other ten markers were answered by research and accepted by the user.
  Superseded for the default parser by the decision of 2026-09-27 below; the UDPipe 1 model's acceptance applies to a UDPipe backend, now [BACKLOG](../../BACKLOG.md) item 10.
- Decided by the user on 2026-09-27 (evidence: [research/m3b-parser-spike.md](research/m3b-parser-spike.md)): the ONNX route (`ort` with the RoBERTa goeswith UD model) is the default parser, because the user's use is not time-critical and prefers accuracy (UAS 94.8 % against 83.0 % for UDPipe 1, and it parses the M3a example right); the spike's timings are a tendency, not isolated reproducible benchmarks; a user-selectable backend (UDPipe 1, or different models per metric) is a follow-up, with its conditions in [BACKLOG](../../BACKLOG.md) item 10.
- The M3b spike report, comparing the `udpipe` route and the ONNX-via-`ort` route on build inside devenv, binary size, per-sentence time on a committed sample and output on the M3a example sentence, was committed in `7f60be9` before any parser code; the user chose the ONNX route from it (above).
- Clarified in place while planning M5 on 2026-09-27 (spec `Draft`; evidence: [research/m5-rendering-spike.md](research/m5-rendering-spike.md), [plan-M5.md](plan-M5.md#spec-clarifications-t0-in-place-spec-draft)): which metrics a diagnostic lists, compact's code and message, JSON for both commands, `analyze`'s table under M1's line, positions equal across formats, the example's location, and the renderer and JSON crates.
- Revised in place after adversarial review pass 1 on 2026-09-30 (spec `Draft`; findings and repairs in [gates.md](gates.md)): criteria whose text had drifted from as-built decisions now state the behaviour of the code (multiple projected roots, sentences too long for the model, the exit contract, the CLI surface, the file metrics, the intro example).
  Its follow-up fixed two code defects the repair had written into the spec instead, passive voice 0 without a parse ([audit 014](../../audits/014-passive-voice-zero-without-a-parse.md)) and an absent MDD naming the wrong reason ([audit 015](../../audits/015-absent-mdd-names-the-wrong-reason.md)), and tested M3b criterion 1's notice.
- Revised in place after adversarial review pass 2 on 2026-09-30 (spec `Draft`; findings and repairs in [gates.md](gates.md)): a write to a stdout pipe whose reader has gone exits 2 without a panic ([audit 016](../../audits/016-panic-on-a-closed-stdout.md)), the fixed advice of Q-B became M5 criterion 9 ([audit 017](../../audits/017-clarification-answer-lost-before-the-criteria.md)), a sentence's end no longer lands past closing markup ([audit 018](../../audits/018-a-sentence-end-past-closing-markup.md)), and the exit-0 and JSON promises, end positions, block prose and the model's labels now state the code.
  The as-built choices on projected roots, depth and center-embedding, which the user has not confirmed, carried clarification markers in M3a criteria 2, 4 and 6 (resolved 2026-09-30, see below).
- Revised in place after adversarial review pass 3 on 2026-09-30 (spec `Draft`; findings and repairs in [gates.md](gates.md)): a failed write to stderr no longer panics ([audit 019](../../audits/019-panic-on-a-failed-stderr-write.md)), a model whose graph does not match its `config.json` is refused at load ([audit 021](../../audits/021-model-graph-unchecked-at-load.md)), and so is one whose limit would be below one subword piece ([audit 020](../../audits/020-a-model-limit-below-one-piece.md)).
  M3a criterion 6's marker became three, one per as-built choice, and M3a criterion 5 and M5 criterion 3 carry markers for the as-built narrowings the user has not confirmed.
- Revised in place after adversarial review pass 4 on 2026-09-30 (spec `Draft`; findings and repairs in [gates.md](gates.md), which no review has re-checked, since PROCESS stops after four passes): a sentence spread over eight or more lines is no longer folded in its diagnostic ([audit 022](../../audits/022-a-tall-sentence-folded-in-its-diagnostic.md)), clap's help and version into a failed stdout exit 2 ([audit 023](../../audits/023-clap-printed-help-past-the-fallible-stdout.md)), and M3b criterion 6 again covers a model path that is missing or not a directory, each named with its own cause ([audit 024](../../audits/024-a-repair-narrowed-a-criterion.md)).
  Scope carries a marker for the per-sentence values the command line does not show, and M5 criterion 3's marker now covers every format.
- Clarified and approved by the user on 2026-09-30 ([gates.md](gates.md), Clarification and Spec-Approval): the eight as-built choices marked after review are confirmed as built (Scope: per-sentence values are library API, the command line shows a sentence's values only in its diagnostic; M3a 2: several projected roots and MDD over content dependencies; M3a 4: depth from a projected root; M3a 5: content tokens only; M3a 6: subject before its head, a head of any part of speech, tokens with a letter or digit counted; M5 3: a file with a sentence that cannot be parsed or located is reported in no format).
  The user's goal, stated with the approval: vernier's main output is a diagnosis of the whole document, not per sentence; per-sentence output may come as an addition; and a document-level value should by default be the highest complexity found, not the average. The file metrics of this spec are whole-file values (see *File metrics*); the change to worst-case document values is BACKLOG item 11, to be specified as a delta.
- Changed by [delta 001](history/delta-001-document-worst-case.md) (its open questions answered by the user on 2026-12-08, who delegated them to the evidence of [2026-12-08-vernier-open-questions-answered.md](2026-12-08-vernier-open-questions-answered.md) and [measurements/document-aggregates.md](measurements/document-aggregates.md); approved by the user on 2026-12-08): each file's metrics report the worst passage of about 100 words (FRE, FKGL, Fog, nominalization ratio) or the worst sentence (sentence length, syntactic metrics) with its position, beside the whole-file value; `analyze --aggregate p90` shows the 90th percentile instead; passive voice adds the parsed sentences holding one; a run of two or more files gets a run block; `check`'s text names each broken rule's worst value per file and per run. It carries out BACKLOG item 11, named in the Provenance entry of 2026-09-30; that entry stays as written.
- Changed by [delta 002](history/delta-002-per-sentence-output.md) (approved by the user on 2026-12-09): `analyze --sentences` prints after each file's table a row per sentence with its own values (Definitions, *Sentence values*), and the JSON document gains a `sentences` array per file. It carries out BACKLOG item 12, the per-sentence addition the user named in the Provenance entry of 2026-09-30; that entry stays as written.
- The license of the chosen model (M3b criterion 2): `ghotriw/roberta-base-english-ud-goeswith-onnx` (ONNX export of `KoichiYasuoka/roberta-base-english-ud-goeswith`) is declared MIT, but it is trained on UD English EWT and Atis (CC BY-SA 4.0) and on GUM, ParTUT and LinES (CC BY-NC-SA 4.0), so vernier treats it as non-commercial ([research/licenses.md](research/licenses.md)).

## Definitions

- **Word:** a UAX #29 word segment containing at least one alphabetic or numeric character; punctuation and whitespace segments are not words.
- **Block:** in a Markdown file, the prose spans of one paragraph or of one tight list item's text (a list item without a paragraph), in a list item or blockquote too; every start or end of a block-level element, such as a nested list, ends the current block. In a plain-text file, a block is a maximal run of non-blank lines (a blank line holds only whitespace), as one byte range of the file without its final line break.
- **Block prose:** a block's spans joined in source order: two consecutive spans are joined directly when nothing but the start or end of inline emphasis, strong, strikethrough, superscript, subscript or link markup, or the backslash of a backslash escape (`a\*b` reads `a*b`), lies between them, and with one space otherwise (a line break, dropped inline code or HTML, a dropped character reference, image or autolink). Every line feed and carriage return is read as a space; every character of a span keeps its source position, while an inserted space has none and is never a sentence's first or last character.
  Strikethrough, superscript and subscript markup never occur: the parser options that produce them are not enabled (M1 Implementation Details).
- **Sentence:** a UAX #29 sentence segment of one block's prose containing at least one word, where a segment whose last whitespace-separated token, with its leading non-alphanumeric characters stripped, equals an abbreviation from the committed list (`Mr.` `Mrs.` `Ms.` `Dr.` `Prof.` `St.` `e.g.` `i.e.` `etc.` `vs.` `Fig.` `No.` `cf.`), matched case-sensitively, is merged with the next segment (so `(Dr.` merges, while `etc.)` and `no.` end a sentence). This split is authoritative: each sentence goes to the parser pre-segmented, so sentences and positions are the same with or without a model.
- **Prose span:** in a Markdown file, the text of a `Text` event inside a paragraph or list item (also within a blockquote) and inside no dropped element (M1), with its byte range in the source file, where the source slice at that range equals the event's text (so a character reference such as `&amp;` gives no span); in a plain-text file, the whole file is one prose span (the count of M1's summary line), split into blocks as *Block* says.
- **Position:** 1-based line and 1-based column, the column counted in Unicode scalar values (as rustc does).
  A line ends after each `\n`; a `\r` is a character of its line, so a CRLF line end's `\r` is its line's last character and a lone `\r` ends no line.
- **Content token:** a parsed token whose `upostag` is not `PUNCT`; content tokens are renumbered 1..N in sentence order before any distance is measured; a content token whose head is a `PUNCT` token is re-attached to its nearest non-`PUNCT` ancestor (this renumbered, re-attached tree is the *content projection*).
  A content token that is the root, or whose ancestors are all `PUNCT`, is a *projected root*; a sentence can have several projected roots.
- **Content dependency:** a content token that is not a projected root, with its head in the content projection; a sentence with N content tokens and R projected roots has N − R content dependencies.
- **Clausal relation:** a `deprel` whose part before any `:` is one of `advcl`, `acl`, `csubj`, `ccomp` (so `acl:relcl` counts).
- **Model:** a directory holding `config.json` (with `id2label`, `max_position_embeddings` and `pad_token_id`, below), `tokenizer.json` (with the special tokens `<s>`, `</s>` and `<mask>`) and `onnx/model.onnx`, of a Universal Dependencies goeswith token-classification model exported to ONNX.
  Its `id2label` numbers the labels 0 to n − 1 without a gap, each a string with at least one `|`: the part before the first `|` is the UPOS, the part after the last `|` the DEPREL, and the FEATS between them may contain `|` itself (`UPOS|FEATS|DEPREL`).
  Label 0 is reserved and never predicted; the labels must include `X|_|goeswith` and, besides label 0, a label ending in `|root` and a relation label that neither ends in `|root` nor is `X|_|goeswith`.
  `max_position_embeddings` and `pad_token_id` are non-negative integers, the first greater than the second plus 4, so the limit of M3b criterion 1 is at least 1.
  Its graph takes exactly the inputs `input_ids` and `attention_mask`, both tensors of int64, and has an output `logits`, a tensor of float32 whose last dimension, where the graph states it, equals the number of labels; the tested model states it (`logits` is `[batch, sequence, 2561]`, batch and sequence dynamic).
  The load checks all of this, the graph through the session's metadata.
  Every parse also checks that `logits` has the whole shape `[rows, width, labels]` (the rows of the run, the width of each row, the number of labels), so a graph whose last dimension of `logits` is dynamic is held to the number of labels there; a mismatch is a sentence that cannot be parsed (M5 criterion 2).
  The model vernier is tested with is `ghotriw/roberta-base-english-ud-goeswith-onnx` (M3b).
- **Passage:** a run of consecutive sentences of one file; its words are the sum of its sentences' words (M2's count).
  From each sentence where the file's sentences from it to the end hold at least 100 words, the shortest run starting with that sentence that holds at least 100 words is a passage; a sentence where they hold fewer starts none.
  WHEN the file's sentences hold at least 100 words and no passage so made ends with the file's last sentence, the shortest run that ends with the last sentence and holds at least 100 words is a passage too (it starts where the last passage so made starts), so every sentence lies in a passage.
  A file whose sentences hold fewer than 100 words in total has one passage, all its sentences; a file without a sentence has none.
  Passages cross paragraph, list and heading boundaries, never files; they are ordered by their first sentence, then by their last.
  A passage's position is its first sentence's first character; its source range runs from there to just past its last sentence's last character.
  Its counts are its sentences' summed counts (M2's surface counts and M4's nominalizations and words).
- **Unit and candidates of a metric:** the *unit* of Flesch Reading Ease, Flesch-Kincaid Grade, Gunning Fog and the nominalization ratio is the passage, whose scores are M2's formulas over its counts and whose ratio is its nominalizations over its words; the unit of sentence length, mean dependency distance, tree depth, subordinate clauses and center-embedding is the sentence.
  The *candidates* of a metric are: every passage for the four passage metrics; every sentence for sentence length; the parsed sentences for tree depth and subordinate clauses (a sentence too long for the model is not parsed; M3b criterion 1's notice names it); for mean dependency distance, the parsed sentences that have one; for center-embedding, the parsed sentences that have one.
  A sentence's center-embedding value is the largest distance between subject and head among its center-embeddings, counted as in M3a criterion 6 (parser tokens with a letter or digit, not Words); a center-embedding of distance 0, possible when only punctuation lies between, has the value 0 and makes its sentence a candidate.
  Candidates are ordered as their units: sentences in source order, passages in passage order, and in a run the files in the order given.
- **Worst unit and 90th percentile of a metric:** the *worst unit* is the first candidate whose value is the hardest to read: the lowest Flesch Reading Ease, and the highest value of every other metric; its value is the metric's *worst value*.
  With n ≥ 1 candidates whose values are sorted ascending (equal values counted separately), the *90th percentile* (p90) is the value at rank ⌈9n/10⌉, and for Flesch Reading Ease, where lower is harder, the value at rank ⌈n/10⌉ (its 10th percentile, the same tail on the hard side); its unit is the first candidate with that value.
  The *aggregate* of a metric is its worst value, or its p90 under `analyze --aggregate p90` (M7); its position is its unit's.
  A worst or p90 value of 0 for subordinate clauses or the nominalization ratio names no unit, since nothing was found there: it has no position. When a file has parsed sentences but none with a center-embedding, center-embedding has no candidate; this is not an absence: it reads `none` (M6 criteria 7 and 8).
- **File metrics:** the metrics `analyze` reports per file, each with its label in the text table and its key in the JSON `metrics` object.
  A *count* has one value, the whole file's.
  A *passage metric* or *sentence metric* has an aggregate value with its unit's position, and some have a whole-file value too.
  An absent value reads `absent (<reason>)` in the table and is `null` in JSON.

  | Table label | JSON key | Kind | Whole-file value (absent when, table reason) | Worst or p90 value absent when (table reason) |
  |---|---|---|---|---|
  | prose spans (M1's summary line) | `prose_spans` | count | the count (never) | — |
  | words (M1's summary line) | `words` | count | the count (never) | — |
  | sentences | `sentences` | count | the count (never) | — |
  | syllables | `syllables` | count | the count (never) | — |
  | complex words | `complex_words` | count | the count (never) | — |
  | Flesch Reading Ease | `flesch_reading_ease` | passage metric | from the file's counts (M2) (the file has no sentence, `no sentences`) | the file has no sentence (`no sentences`) |
  | Flesch-Kincaid Grade | `flesch_kincaid_grade` | passage metric | as above | as above |
  | Gunning Fog | `gunning_fog` | passage metric | as above | as above |
  | sentence length | `sentence_length` | sentence metric | the average sentence length (the file has no sentence, `no sentences`) | the file has no sentence (`no sentences`) |
  | mean dependency distance | `mean_dependency_distance` | sentence metric | pooled over the file (M3a criterion 2) (no sentence was parsed, `no parse`; or the parsed sentences have no content dependency, `no content dependency`) | as for the whole-file value |
  | tree depth | `tree_depth` | sentence metric | none | no sentence was parsed (`no parse`) |
  | subordinate clauses | `subordinate_clauses` | sentence metric | none | no sentence was parsed (`no parse`) |
  | center-embedding | `center_embedding` | sentence metric, the distance of M3a criterion 6 | none | no sentence was parsed (`no parse`); when sentences were parsed but none has one, not absent but `none` |
  | nominalization ratio | `nominalization_ratio`, and the whole-file count `nominalizations`, a count beside it in `metrics` (never absent) | passage metric | over all words (M4) (the file has no word, `no words`) | the file has no word (`no words`) |
  | passive voice | `passives`, and beside it in `metrics` the counts `sentences_with_passive` (absent when `passives` is) and `parsed_sentences` (never absent) | count | the passive constructions in the file, with the parsed sentences that hold at least one among all parsed sentences (no sentence was parsed, `no parse`) | — |

  "No sentence was parsed": no `--model-path`, the file has no sentence, or every sentence too long for the model.
- **Run metrics:** the metrics of the *files a run reports*, in the order given: the files that were read and in which no sentence failed to be parsed or located (M5 Implementation Details), whatever the format and whether or not a file has a diagnostic; in `analyze` each has a table, and in the JSON `files` an object.
  A count that is never absent is the sum of the files' counts; a count that can be absent (`passives`, `sentences_with_passive`) is the sum over the files where it is present, and is absent (`no parse`) only when it is absent in every reported file, that is, when no sentence of the run was parsed.
  Each passage or sentence metric's worst or p90 value is taken over the candidates of all those files together (a passage never crosses files), and its position carries its unit's file path; each whole-run value is the whole-file formula over the files' summed counts (MDD: the summed distances over the summed content dependencies of all parsed sentences).
  Each run worst, p90 and whole-run value is absent with its reason, or `none`, under the conditions of *File metrics* taken over the run (for example `no sentences` when no file has a sentence, `none` for center-embedding when sentences were parsed but none has one).
- **Sentence values:** the values `analyze --sentences` prints for one sentence (M8), each with its column header in the sentence table and its key in the JSON objects of a file's `sentences`; each is the sentence's own, computed from its counts and its parse alone, and its flags from the command's thresholds too.
  An absent value reads `absent (<reason>)` in the table and is `null` in JSON.

  | Column | JSON key | Value | Absent when (table reason) |
  |---|---|---|---|
  | `sentence` | `line`, `column`, and in JSON only `end_line`, `end_column` | the position of the sentence's first character, the one its diagnostic shows (M5 criterion 6), and the position just past its last character | never |
  | `words` | `words`, and in JSON only `syllables`, `complex_words` | M2's counts of the sentence | never |
  | `FRE`, `FKGL`, `Fog` | `flesch_reading_ease`, `flesch_kincaid_grade`, `gunning_fog` | M2's formulas over the sentence's counts, with sentences = 1 | never: a sentence has a word |
  | `nominalizations` | `nominalizations`, and in JSON only `nominalization_ratio` | M4's count of the sentence (with its parse when it has one), and that count over its words | never |
  | `MDD` | `mean_dependency_distance` | M3a's mean dependency distance of the sentence | not parsed (`no parse`, or `too long for the model`), or parsed without a content dependency (`no content dependency`) |
  | `depth` | `tree_depth` | M3a's tree depth in edges | not parsed (reasons as for `MDD`) |
  | `clauses` | `subordinate_clauses` | M3a's clause count | not parsed (reasons as for `MDD`) |
  | `center-embedding` | `center_embedding` | the sentence's center-embedding value (Definitions, *Unit and candidates of a metric*); a parsed sentence without a center-embedding reads `none` in the table and 0 in JSON, as M6 criterion 7 writes a file without one (its `flags` then lack `CenterEmbedding`, which a center-embedding of distance 0 carries) | not parsed (reasons as for `MDD`) |
  | `passives` | `passives` | M4's passive constructions in the sentence | not parsed (reasons as for `MDD`) |
  | `flags` | `flags` | the names of the distinct flags the sentence carries under the command's thresholds, in the order of its diagnostic's flags (M5); `-` in the table and `[]` in JSON when it carries none | never |

  A sentence's FRE, FKGL, Fog and nominalization ratio (JSON `nominalization_ratio`) are its own; the file's worst values of these metrics are over passages (M6), so a row can read harder than the file's worst.

## M1 — CLI skeleton and prose extractor (Status: DONE)
<a id="M1"></a>

Parse Markdown with `pulldown-cmark`, keep only prose, and map every kept character back to its source position.

**Acceptance Criteria:**

- [x] WHEN `extract_prose` receives Markdown, THE extractor SHALL return only text from paragraphs, list items and blockquotes, each span carrying its source byte range.
- [x] THE extractor SHALL drop fenced and indented code blocks, inline code, HTML blocks and inline HTML, YAML (`---`) and TOML (`+++`) frontmatter, math, tables, headings, images with their alt text, and character references (`&amp;`, `&#169;`).
- [x] WHEN a link is extracted, THE extractor SHALL keep its link text and drop its URL; a bare autolink SHALL contribute no text.
- [x] THE slice of the source at each returned span's byte range SHALL equal the span text (property test over generated Markdown).
- [x] WHEN a byte offset is converted to a position, THE converter SHALL return the line and column that a scan of the source up to that offset yields (property test, including multi-byte characters and CRLF line ends).
- [x] WHEN `vernier analyze FILE` runs on a file that can be read as UTF-8 text, THE tool SHALL print per file the number of prose spans and words and exit 0, unless M5 criterion 2 requires 2.
- [x] IF a file cannot be read, or is not valid UTF-8, THEN THE tool SHALL name the file on stderr and exit 2.
- [x] THE CLI SHALL be defined with `clap` derive.

**Implementation Details:**

- `pulldown-cmark` options: tables, math, YAML and TOML metadata blocks enabled so they can be recognised and dropped, and no other option (so no strikethrough, superscript or subscript); use `into_offset_iter()` for byte ranges.
- Plain-text files are one prose span each; `.md` and `.markdown` (any letter case) are Markdown, anything else is plain text.

## M2 — Surface readability engine (Status: DONE)
<a id="M2"></a>

Count words, sentences and syllables, and compute FRE, FKGL, Gunning Fog and average sentence length per file, and per sentence in the library API (`analysis::analyze`).

**Acceptance Criteria:**

- [x] THE engine SHALL compute FRE = 206.835 − 1.015·(words/sentences) − 84.6·(syllables/words), FKGL = 0.39·(words/sentences) + 11.8·(syllables/words) − 15.59 and Fog = 0.4·((words/sentences) + 100·(complex words/words)).
- [x] WHEN the counts are 100 words, 5 sentences and 150 syllables, THE engine SHALL return FRE 59.635 and FKGL 9.91 within 1e-9.
- [x] THE engine SHALL return a strictly lower FRE and a strictly higher FKGL when syllables increase while words and sentences stay fixed (property test).
- [x] IF a text has zero words or zero sentences, THEN THE engine SHALL report the metrics as absent rather than dividing by zero.
- [x] THE syllable counter SHALL return at least 1 for every word containing a letter, and exactly 1 for a word of digits only.
- [x] THE syllable counter SHALL agree on at least 90 % of a committed reference list of 500 frequent English words sampled from CMUdict (keeping CMU's license notice), measured and committed under `docs/specs/001-vernier/measurements/`.
- [x] THE engine SHALL count a word as complex when it has 3 or more syllables after subtracting one when the lower-cased word ends in `ing`, `ted`, `ded`, `ses`, `xes`, `zes`, `ches`, `shes`, `ces` or `ges` (a final suffix that is itself a syllable: `-ing`; `-ed` after `t` or `d`; `-es` after `s`, `x`, `z`, `ch`, `sh`, `c` or `g`, as in `sentences` and `packages`), and does not begin with an upper-case letter in a non-sentence-initial position (Gunning's rule for proper nouns).
- [x] WHEN a sentence has more than `--max-sentence-len` words (default 25), THE engine SHALL flag it as `LongSentence`.

**Implementation Details:**

- Word and sentence boundaries from `unicode-segmentation`.
- Syllables: a rule-based counter. Liang hyphenation is not used: it scored 63.0 % against the rule-based 93.8 % on 500 frequent CMUdict words ([research/metrics.md](research/metrics.md)).

## M3a — Syntactic metrics on a token graph (Status: DONE)
<a id="M3a"></a>

Compute the dependency metrics as pure functions over a list of tokens, tested on hand-built parses, with no parser involved yet.

**Acceptance Criteria:**

- [x] THE crate SHALL define `Token { id, form, lemma, upostag, head, deprel }` and a `Parser` trait returning, for one sentence, its tokens or that it is too long for the model (with its subword pieces and the model's maximum), so that the metrics depend on no parser implementation.
- [x] THE MDD function SHALL return the sum of |i − head(i)| over the sentence's content dependencies (i and head(i) numbered in the content projection), divided by the number of content dependencies; the file-level MDD SHALL be the total distance over all parsed sentences divided by their total number of content dependencies.
- [x] WHEN a sentence has no content dependency (always when it has fewer than 2 content tokens), THE MDD function SHALL report MDD as absent, and the file-level MDD of a file with at least one parsed sentence SHALL be absent when its parsed sentences have none; the reason SHALL read `no content dependency`, never `no parse`, for such a sentence and such a file, while a file without a parsed sentence SHALL read `no parse` (see *File metrics* and M6).
- [x] THE depth function SHALL return the largest number of edges on a path from a projected root down to any content token (a sentence without a content dependency has depth 0); the `--max-tree-depth` help text SHALL say that depth counts edges from a projected root.
- [x] THE clause counter SHALL return the number of content tokens whose `deprel` is a clausal relation.
- [x] WHEN a content token whose `deprel` is `nsubj` or `nsubj:pass` precedes its head in the content projection (a head of any part of speech, such as a copular adjective), and the subtree of some content token with a clausal relation lies strictly between the two in the content projection, THE detector SHALL report center-embedding with the subject's form, the head's form, and the number of parser tokens strictly between them whose form contains an alphabetic or numeric character, once per such subject; a diagnostic SHALL call the head the verb (`verb "caused"`, M5), whatever its part of speech.
- [x] WHEN the hand-built UD parse of "The proposal, which the executive committee rejected after extensive deliberation, caused significant delays." is given, THE detector SHALL report subject "proposal", verb "caused" and distance 8.
- [x] IF the input is not a tree (no token, ids out of order, a head out of range, several roots, or a cycle), THEN THE tree construction (`DependencyTree::new`) SHALL return an error, so no metric is computed from it.
- [x] THE depth of every well-formed tree with N ≥ 1 content tokens SHALL be at most N − 1, and its MDD, where present, at least 1 (property test over generated trees).
- [x] WHEN MDD exceeds `--max-mdd` (default 3.0), depth exceeds `--max-tree-depth` (default 5), or the clause count exceeds `--max-clauses` (default 2), THE engine SHALL flag the sentence with `HighMdd`, `DeepTree` or `ClauseOverload`; center-embedding SHALL be flagged `CenterEmbedding`.

## M3b — Parser integration and model handling (Status: DONE)
<a id="M3b"></a>

Put a real Universal Dependencies parser behind the `Parser` trait: the ONNX model of Definitions, run by ONNX Runtime through `ort`, the route a spike chose (Provenance).

**Acceptance Criteria:**

- [x] WHEN a sentence has more subword pieces than the model takes (the limit is `max_position_embeddings − pad_token_id − 4`, at least 1 (Definitions, *Model*), read from the model's `config.json`: 509 for the tested model), THE tool SHALL keep the sentence's surface metrics and flags, skip its syntactic metrics, print one notice on stderr, `vernier: PATH:LINE:COL: sentence too long for the model (N subword pieces, max M); syntactic metrics skipped`, with the position of the sentence's first character, and list its syntactic metrics in a diagnostic as `absent (too long for the model)`; the sentence SHALL NOT change the exit code.
- [x] THE README and this spec SHALL state the license of the chosen model and that part of its training data is licensed non-commercially (this spec does so in Provenance).
- [x] WHEN `--model-path` names a model, THE tool SHALL parse each sentence once and compute the M3a metrics of every sentence within the model's limit from the result.
- [x] WHEN the parsed M3a example sentence is analyzed, THE tool SHALL report center-embedding with subject "proposal" and verb "caused" (integration test in `tests/model.rs`, run when `VERNIER_TEST_MODEL` names a model: skipped with a printed reason when it is unset, failing when it is set but the model is unusable).
- [x] WHEN no `--model-path` is given, THE tool SHALL compute the surface metrics, print one notice on stderr that the syntactic metrics were skipped, and judge the exit code on surface rules only.
- [x] IF `--model-path` names a path that does not exist, a path that is not a directory, or a directory that is not a usable model (Definitions, *Model*), or ONNX Runtime cannot be loaded, THEN THE tool SHALL name the model path and the cause on stderr (`<path> does not exist`, `<path> is not a directory`, or what is wrong with the model or the runtime), process no file, and exit 2.

## M4 — Nominalization and passive voice (Status: DONE)
<a id="M4"></a>

Count nominalizations (nouns derived from verbs or adjectives) and passive constructions.

**Acceptance Criteria:**

- [x] THE engine SHALL count as a nominalization a word whose lower-cased lemma ends in `-tion`, `-sion`, `-ment`, `-ance`, `-ence` or `-ity`, has at least 7 letters, and is not on the committed stoplist `data/nominalization-stoplist.txt` (seeded from pybiber, MIT, keeping its notice). WHEN a sentence has no parse, the candidates SHALL be the sentence's words and a word's lemma the word with a trailing possessive `'s`, `’s`, `'` or `’` removed, then a plural `-ies` read as `-y`, or else one final `-s` removed unless it follows another `s`; WHEN it has a parse, the candidates SHALL be the tokens tagged `NOUN`, with the parser's lemma, or, where the parser gives none (`_`, as the ONNX model does), the surface lemma of the token's form.
- [x] THE engine SHALL report per file, and per sentence in the library API, the nominalization ratio = nominalizations / words, the words counted as in M2 (with or without a parse); a file without words has no ratio.
- [x] WHEN a parse contains a token with `deprel` `aux:pass`, THE engine SHALL count its head as one passive construction (once per head) in the file's passive voice; in the library API each passive SHALL also carry its verb's form and position: the first character of the verb's form, found by matching the token forms in order against the sentence text, or the sentence's first character when a form is not found; after a form the parser changed (such as `was` read as `WAS`), a next form that is a prefix of the changed token's word, or equal to it, matches at that word, so a passive's position can be another word's (unreachable with the ONNX parser, whose forms are slices of the sentence; [audit 009](../../audits/009-alignment-cascade-on-substituted-form.md)).
- [x] WHEN no sentence of a file was parsed (no `--model-path` was given, the file has no sentence, or every sentence was too long for the model), THE engine SHALL report the file's passive voice as absent, not as zero; otherwise the file's count SHALL be the sum over its parsed sentences, and in the library API a sentence without a parse SHALL have no passive count.

## M5 — Diagnostics, check mode and CI output (Status: DONE)
<a id="M5"></a>

Render findings like compiler diagnostics, add JSON and compact output, and make `check` usable as a CI gate.

**Acceptance Criteria:**

- [x] WHEN a sentence carries at least one flag, THE `check` command SHALL print, in the default `text` format, one `warning[CognitiveOverload]` diagnostic for it. The diagnostic SHALL point at the sentence's first character, SHALL underline the sentence from its first to its last character over all its lines (the source range of M6 criterion 7), and SHALL list every metric that a rule checks (words, mean dependency distance, tree depth, subordinate clauses, center-embedding) with its value, its maximum where it has one, and the flag, if raised. A syntactic metric of an unparsed sentence SHALL be listed as `absent (no parse)`, of a sentence too long for the model as `absent (too long for the model)`; the mean dependency distance of a parsed sentence without a content dependency SHALL be listed as `absent (no content dependency)`, and a parsed sentence without center-embedding SHALL list `center-embedding: none`.
- [x] WHEN no sentence is flagged, THE `check` command SHALL exit 0, and WHEN at least one sentence is flagged, it SHALL exit 1, in every format, unless an exit-2 cause of this criterion applies. IF any file cannot be read (including a file that is not valid UTF-8), the model or ONNX Runtime cannot be loaded, a sentence cannot be parsed (named on stderr as `PATH:LINE:COL` with the cause), a write to stdout fails (such as a stdout pipe whose reader has gone), the JSON document cannot be serialized, or a sentence cannot be located in its file (these two: Implementation Details; no test reaches either), THEN both commands SHALL exit 2, and 2 SHALL take precedence over 1. IF a write to stdout fails, including a write of clap's help or version, THEN the tool SHALL stop at that write without a panic and say so in one stderr line, `vernier: cannot write to stdout: <cause>`. IF a write to stderr fails (such as a stderr pipe whose reader has gone, or `/dev/full`), THEN the tool SHALL go on without a panic, that message unreported, and exit with the code the other clauses of this criterion give. IF the shell closes stdout or stderr (`>&-`, `2>&-`), THEN the tool SHALL write to it as to `/dev/null`, which is not a failed write. IF the command line is a usage error (clap, such as `vernier check` without files), THEN the tool SHALL print clap's message on stderr and exit 2.
- Superseded by M6 criterion 7.
- [x] WHEN `--format compact` is given, THE `check` command SHALL print one line per diagnostic as `path:line:col: code: message`, where the code is `CognitiveOverload` and the message joins the diagnostic's flag messages, each `FLAG: message`, with `; `.
- Superseded by M6 criterion 8.
- [x] THE rendered line and column of every diagnostic SHALL point at the sentence's first character in the source, and SHALL be the same in the text, compact and JSON formats; its JSON `end_line` and `end_column` SHALL point just past the sentence's last character, and a one-line underline of the text format SHALL run from the column to the character before that end, its length counted in display columns, so a wide character such as `漢` takes two carets and a tab, which the text shows as four spaces, takes four, while line and column count Unicode scalar values (property test over generated documents, with witnesses for wide characters and tabs).
- [x] THE repository SHALL contain a GitHub Actions example under `docs/examples/` that runs `vernier check` and fails the job on exit 1.
- [x] THE CLI SHALL offer two subcommands besides clap's `help`, `vernier analyze [OPTIONS] <FILES>...` and `vernier check [OPTIONS] <FILES>...`, each requiring at least one file and accepting the options `--format text|json|compact` (default `text`), `--max-sentence-len` (default 25), `--max-mdd` (a finite number above 0, default 3), `--max-tree-depth` (default 5), `--max-clauses` (default 2) and `--model-path` (no default), as `vernier <COMMAND> --help` shows their names and defaults.
- [x] WHEN a diagnostic is printed in the `text` format, THE `check` command SHALL end it with one `= help: <advice>` line per distinct flag kind of the diagnostic, in the order in which each kind first occurs among its flags (as in JSON `flags` and the compact message), so a sentence with two center-embeddings gets one `CenterEmbedding` line, while JSON keeps a `help` on every flag; the advice SHALL be the fixed text of the flag, never a quotation of the sentence: `LongSentence` "Split the sentence into shorter ones.", `HighMdd` "Put words that belong together closer, e.g. the verb near its subject.", `DeepTree` "Flatten nested phrases, or move some into a sentence of their own.", `ClauseOverload` "Move a subordinate clause into a sentence of its own.", `CenterEmbedding` "Move the clause between the subject and its verb after the verb, or make it a sentence of its own."; the `compact` format SHALL carry no advice.

**Implementation Details:**

- Rendering through `annotate-snippets` (chosen over `miette`, whose content depends on the terminal: [research/m5-rendering-spike.md](research/m5-rendering-spike.md)); colour only when stdout is a terminal and `NO_COLOR` is unset or empty, with the same text either way (unverified on a terminal; a by-hand check is owed, HANDOVER).
- Exit 2 also follows when the JSON document cannot be serialized (`vernier: cannot write the JSON document: <cause>`), or when a sentence's position cannot be located in its file (`vernier: cannot locate a sentence in PATH: <cause>`, the file not reported); no test reaches either path.
- A file that cannot be read, or holds a sentence that cannot be parsed, is named on stderr and not reported; the other files still are.
- JSON through `serde` + `serde_json`, derived on output types that exist only for the document.

## M6 — Document worst case (Status: DONE)
<a id="M6"></a>

Report the value and position of each file's worst passage or sentence of every metric, beside the whole-file value, in the table and in JSON.

**Acceptance Criteria:**

- [x] THE engine SHALL split each file's sentences into passages (Definitions, *Passage*) such that: from every sentence where the file's sentences from it to the end hold at least 100 words, exactly one passage starts that holds at least 100 words and fewer without its last sentence, and no other sentence starts such a passage; WHEN the file's sentences hold at least 100 words and none of these ends with the file's last sentence, one more passage SHALL end with it, holding at least 100 words and fewer without its first sentence; every sentence SHALL lie in at least one passage; a file whose sentences hold fewer than 100 words SHALL have exactly one passage, all its sentences, and a file without a sentence none (property tests over generated word counts).
- [x] THE engine SHALL return, for a file's units and a metric (Definitions, *Unit and candidates of a metric*), the worst value over its candidates and the source range of its worst unit, or none when there is no candidate (for center-embedding too); and no source range when the worst value is 0 for subordinate clauses or the nominalization ratio.
- [x] THE worst value SHALL be at least as hard as every candidate's value and equal one of them; the worst of two concatenated candidate lists SHALL be the worse of their two worsts, the first list's on a tie, none being the identity (property tests).
- [x] THE worst FRE, FKGL and Fog of a file SHALL be M2's scores of the counts of their passage, and its worst nominalization ratio that passage's nominalizations over its words; WHEN a file's sentences hold fewer than 100 words, these SHALL equal the file's whole-file values, at the position of its first sentence (a ratio of 0 at none).
- [x] WHEN a file has no sentence, THE worst FRE, FKGL, Fog and sentence length SHALL be absent with the reason `no sentences`, and the worst nominalization ratio with `no words`; WHEN it has a sentence, THE worst FRE, FKGL, Fog, sentence length and nominalization ratio SHALL be present.
- [x] THE position of a worst value SHALL be the line and column of its unit's first character: for a sentence, the same that sentence's diagnostic shows when it is flagged; for a passage, its first sentence's; and a passage's end SHALL be the position just past its last sentence's last character, as a diagnostic's `end_line` and `end_column` are (criterion 7).
- [x] WHEN `--format json` is given and the run is not ended early by a usage error or by a model or ONNX Runtime that cannot be loaded (M5 criterion 2, M3b criterion 6), THE tool (`analyze` and `check` alike) SHALL print, after all files, one JSON document with `schema_version` 2 and `files`, one object per file that was read and reported, with `path`, `metrics` and `diagnostics`; a file that cannot be read, or has a sentence that cannot be parsed or located (M5 Implementation Details), SHALL have no object. `metrics` SHALL hold every file metric under its JSON key (see Definitions), the key always present; a count SHALL be a number, or `null` when absent, under its key; `nominalizations`, `sentences_with_passive` and `parsed_sentences` SHALL be the whole file's counts; a passage or sentence metric SHALL be an object with `worst` (a number, or `null` when absent), `line` and `column` (its worst unit's position, `null` when it has none), for a passage metric also `end_line` and `end_column` (the passage's end, criterion 6; `null` when it has no position), and, only for a metric with a whole-file value, `whole_file` (a number, or `null` when absent); center-embedding of a file with parsed sentences but no candidate SHALL be `worst` 0 with `line` and `column` `null`. The worst passage's nominalization count is shown in the table only. Each diagnostic SHALL have `code` (`CognitiveOverload`), `severity` (`warning`), `message` (`Sentence exceeds human working-memory capacity`), `line` and `column` (the sentence's first character, as in the text format), `end_line` and `end_column` (exclusive: the position just past the sentence's last character, which is never whitespace, so markup closing after that character lies outside; the text format's underline ends on the character before it) and `flags` (each with `name`, `message` and `help`, the flag's advice of M5 criterion 9).
- [x] THE `analyze` command SHALL print per file, in the `text` and `compact` formats, M1's summary line followed by a table with the header `metric`, `worst`, `at`, `whole file` and one row per file metric with a table label below M1's line (see Definitions), in that order, and SHALL exit 0 whatever the metrics are, unless M5 criterion 2 requires 2. Each column but the last SHALL be left-aligned and padded to the widest cell of that column in that table, two spaces between columns, every row (the header too) indented by two spaces and without trailing spaces. A count SHALL read `-` under `worst` and `at` and its value under `whole file`. A passage or sentence metric SHALL read its worst value under `worst`, `LINE:COL` of its worst unit (criterion 6) under `at` (`-` when it has none) and its whole-file value under `whole file` (`-` when the metric has none). Values SHALL be rounded from the f64 result of the formulas, half to even on the f64's exact value (as Rust's `{:.N}` formatting does: 1 of 16 reads `0.062`), and read: scores, sentence length's whole-file average and MDD with two decimals; sentence length's worst value, tree depth, subordinate clauses and center-embedding as integers; a nominalization ratio with three decimals followed by its count, `0.077 (1 of 13 words)` (for the worst value, its passage's nominalizations and words; a worst ratio of 0, which names no passage, without a count, `0.000`); passive voice's whole-file value as its count followed by the parsed sentences holding a passive among all parsed sentences, `7 (in 6 of 21 sentences)`; center-embedding of a file with parsed sentences but no candidate as `none` under `worst` and `-` under `at`; an absent value as `absent (<reason>)`.
- [x] WHEN `tests/fixtures/long.md` (37 words, so one passage, the whole file) is analyzed without a model, THE `analyze` command SHALL print exactly:

  ```text
  tests/fixtures/long.md: 2 prose spans, 37 words
    metric                    worst              at    whole file
    sentences                 -                  -     3
    syllables                 -                  -     53
    complex words             -                  -     2
    Flesch Reading Ease       73.13              3:1   73.13
    Flesch-Kincaid Grade      6.12               3:1   6.12
    Gunning Fog               7.10               3:1   7.10
    sentence length           30                 3:20  12.33
    mean dependency distance  absent (no parse)  -     absent (no parse)
    tree depth                absent (no parse)  -     -
    subordinate clauses       absent (no parse)  -     -
    center-embedding          absent (no parse)  -     -
    nominalization ratio      0.000              -     0.000 (0 of 37 words)
    passive voice             -                  -     absent (no parse)
  ```

  and, on stderr, M3b criterion 5's notice.
- [x] WHEN `tests/fixtures/passages.md` (added with M6; 127 words in 15 sentences; passages start at 3:1, 3:25, 3:44 and 3:82, and the coverage passage runs from 3:82 to the file's end) is analyzed without a model, THE `analyze` command SHALL print exactly:

  ```text
  tests/fixtures/passages.md: 5 prose spans, 127 words
    metric                    worst                    at    whole file
    sentences                 -                        -     15
    syllables                 -                        -     197
    complex words             -                        -     18
    Flesch Reading Ease       56.33                    3:82  67.01
    Flesch-Kincaid Grade      7.66                     3:82  6.02
    Gunning Fog               10.44                    3:82  9.06
    sentence length           30                       9:1   8.47
    mean dependency distance  absent (no parse)        -     absent (no parse)
    tree depth                absent (no parse)        -     -
    subordinate clauses       absent (no parse)        -     -
    center-embedding          absent (no parse)        -     -
    nominalization ratio      0.093 (10 of 107 words)  3:82  0.079 (10 of 127 words)
    passive voice             -                        -     absent (no parse)
  ```

  where the fixture holds exactly the text below, each line ending in a line feed:

  ```markdown
  # Passages

  The cat sat on the mat. It was a warm day. The sun was out and the sky was blue. The dog ran to us and we gave it a bone. We had tea in the yard.

  Organizational documentation necessitates comprehensive consideration of implementation responsibilities. Administrative accountability requires continuous evaluation of institutional performance. Operational sustainability depends upon systematic coordination.

  Then we went for a walk by the lake. The ducks swam near the shore. A boy threw them some bread. We sat and watched them eat.

  We walked to the end of the road and back and then we sat down on the old wood bench by the gate to rest our feet for a bit.

  Some days are long. The end came with a quiet celebration.
  ```

  The worst FRE, FKGL and Fog are the passage of 100 words from 3:82 to 11:20; the worst nominalization ratio is the coverage passage, whose last sentence lies in no other passage (without it the worst ratio would be 0.090, 9 of 100 words).
- [x] WHEN a file whose only line is the example sentence of M3a (`tests/fixtures/example.md`, added with M6) is analyzed with the tested model (M3b; in `tests/model.rs`, gated by `VERNIER_TEST_MODEL` as in M3b criterion 4), THE file's worst tree depth SHALL be 4, worst subordinate clauses 1 and worst center-embedding 8, each at `1:1`.

**Implementation Details:**

- A fold over a file's units into a per-metric `Worst { value, source_range }` with a total order per metric (FRE ascending, all others descending; a tie keeps the first): a monoid over `Option<Worst>` (none the identity), so the property test of criterion 3 states associativity, identity and the tie rule.
- Passages from the sentences' word counts with two pointers (each passage's end never moves back), their counts as sums of `SurfaceCounts` and `NominalizationCount`, which both implement `Add`.
- `summary.rs` gains the four-column table; `json.rs` the `schema_version` 2 shape (`average_sentence_length` becomes `sentence_length.whole_file`; `tree_depth`, `subordinate_clauses`, `center_embedding`, `sentences_with_passive` and `parsed_sentences` are new keys); `check`'s text and compact output are unchanged in M6.
- README, in this commit: `schema_version 1` becomes 2 and the comment of the `analyze` line names the columns `worst`, `at` and `whole file`.
- Illustration, `tests/fixtures/long.md` in JSON: `"flesch_kincaid_grade": {"worst": 6.122702702702707, "line": 3, "column": 1, "end_line": 5, "end_column": 22, "whole_file": 6.122702702702707}`.
- The tests that state the two superseded M5 criteria are rewritten to M6 criteria 7 and 8, as the delta's change, not to make code pass (A2): in `tests/cli.rs` `schema_version` 1 and the `metric`/`value` table rows; the `json.rs` and `summary.rs` unit tests of the old shapes.

## M7 — Aggregate choice, run level and `check` summaries (Status: DONE)
<a id="M7"></a>

Let `analyze` show the 90th percentile in place of the worst value, report the worst over all files of a run, and let `check`'s text name each broken rule's worst value per file and per run.

**Acceptance Criteria:**

- [x] THE engine SHALL return, for a metric's candidates, their 90th percentile (Definitions, *Worst unit and 90th percentile of a metric*) and the source range of the first candidate with that value, or none when there is no candidate, and no source range when the value is 0 for subordinate clauses or the nominalization ratio; the p90 SHALL equal one candidate's value, SHALL be no harder than the worst, SHALL equal the worst when there are at most 9 candidates (Flesch Reading Ease: at most 10), and with n candidates and its rank r (⌈9n/10⌉; Flesch Reading Ease ⌈n/10⌉) at least r candidates SHALL have a value no higher than it and fewer than r a value below it (property tests).
- [x] THE `analyze` command SHALL accept `--aggregate worst|p90` (default `worst`, which `vernier analyze --help` shows with the values); WHEN `--aggregate p90` is given, M6 criteria 4 to 8 and criteria 4 and 5 below SHALL hold for the p90 value and its unit in place of the worst value and the worst unit, with `p90` in place of `worst` as the table header and as the JSON key, while counts, whole-file and whole-run values stay as they are; and THE `check` command SHALL refuse `--aggregate` as a usage error (M5 criterion 2).
- [x] THE run's worst value of a metric SHALL equal the fold of the reported files' worst values in the order the files were given (the harder wins, the earlier file on a tie, none the identity) and the worst over the candidates of all those files together, its position that unit's file path with its line and column; THE run's p90 SHALL be the p90 over the candidates of all those files together; each whole-run value SHALL be the whole-file formula over the files' summed counts, and each run count the sum of the files' counts, a count that can be absent (`passives`, `sentences_with_passive`) the sum over the files where it is present, absent (`no parse`) only when absent in every file (property tests over generated runs, which include files without a sentence and, with a model, files whose every sentence is too long for it).
- [x] THE JSON document of M6 criterion 7 SHALL also hold `aggregate` (`worst`, or `p90` under `analyze --aggregate p90`) and `run`, with `schema_version` still 2: `run` SHALL be `null` when fewer than two files are reported, and otherwise an object with `files` (the number of files reported) and `metrics`, shaped as a file's `metrics` over the run metrics (Definitions, *Run metrics*), with `whole_run` in place of `whole_file` and with `path` (the file of the unit, `null` when there is no position) beside `line` and `column`.
- [x] WHEN the `analyze` command reports two or more files in the `text` or `compact` format, THE command SHALL print after the last file's table a run block: the line `run: <N> files, <P> prose spans, <W> words` (the files reported and the sums of their M1 counts), then a table in the form of M6 criterion 8 with the header `metric`, `worst`, `at`, `whole run` and the same rows: each count's sum under `whole run`, and for each passage or sentence metric its run value (Definitions, *Run metrics*), `PATH:LINE:COL` of its unit under `at` (`-` when it has none) and its whole-run value under `whole run`; WHEN it reports one file, it SHALL print no run block.
- [x] WHEN the `check` command prints at least one diagnostic for a file in the `text` format, THE command SHALL print after that file's last diagnostic one line: the file's path as its diagnostics show it, `: `, and one part per rule the file breaks (a rule is broken when at least one of its sentences carries the rule's flag), joined with `; `, in the order sentence length (`LongSentence`), mean dependency distance (`HighMdd`), tree depth (`DeepTree`), subordinate clauses (`ClauseOverload`), center-embedding (`CenterEmbedding`); a part SHALL read `worst <label> <value> at <LINE:COL> (max <maximum>)`, with the metric's table label, the file's worst value of that metric formatted as in M6 criterion 8, its worst sentence's position, and the rule's maximum formatted as in the diagnostic, and for center-embedding, which has no maximum, without the parenthesis: `tests/fixtures/long.md: worst sentence length 30 at 3:20 (max 25)`. The line SHALL be followed by an empty line, as each diagnostic is; a file without a diagnostic SHALL get no line; and each part's value and position SHALL equal `analyze`'s worst value and position of that metric for the same file (property test).
- [x] WHEN the `check` command reports two or more files (Definitions, *Run metrics*; files without a diagnostic count) in the `text` format and prints at least one file line (criterion 6), THE command SHALL end its output with one line `run: ` followed by one part per rule that some reported file breaks, in the order and form of criterion 6, with the run's worst value of the metric (Definitions, *Run metrics*) and its position as `PATH:LINE:COL`: `run: worst sentence length 30 at tests/fixtures/long.md:3:20 (max 25)`; this line SHALL be the output's last.
- [x] WHEN `tests/fixtures/long.md` and `tests/fixtures/passages.md` are analyzed in that order without a model, THE `analyze` command SHALL print exactly the lines of M6 criteria 9 and 10, followed by:

  ```text
  run: 2 files, 7 prose spans, 164 words
    metric                    worst                    at                               whole run
    sentences                 -                        -                                18
    syllables                 -                        -                                250
    complex words             -                        -                                20
    Flesch Reading Ease       56.33                    tests/fixtures/passages.md:3:82  68.62
    Flesch-Kincaid Grade      7.66                     tests/fixtures/passages.md:3:82  5.95
    Gunning Fog               10.44                    tests/fixtures/passages.md:3:82  8.52
    sentence length           30                       tests/fixtures/long.md:3:20      9.11
    mean dependency distance  absent (no parse)        -                                absent (no parse)
    tree depth                absent (no parse)        -                                -
    subordinate clauses       absent (no parse)        -                                -
    center-embedding          absent (no parse)        -                                -
    nominalization ratio      0.093 (10 of 107 words)  tests/fixtures/passages.md:3:82  0.061 (10 of 164 words)
    passive voice             -                        -                                absent (no parse)
  ```

  (the worst sentence length, 30 in both files, is long.md's, the earlier file's on a tie); and `check` on the same two files without a model SHALL print `tests/fixtures/long.md: worst sentence length 30 at 3:20 (max 25)` after long.md's diagnostic, `tests/fixtures/passages.md: worst sentence length 30 at 9:1 (max 25)` after passages.md's, and `run: worst sentence length 30 at tests/fixtures/long.md:3:20 (max 25)` as its last line.
- [x] WHEN `tests/fixtures/passages.md` is analyzed with `--aggregate p90` without a model, THE `analyze` command SHALL print exactly:

  ```text
  tests/fixtures/passages.md: 5 prose spans, 127 words
    metric                    p90                      at    whole file
    sentences                 -                        -     15
    syllables                 -                        -     197
    complex words             -                        -     18
    Flesch Reading Ease       56.33                    3:82  67.01
    Flesch-Kincaid Grade      7.66                     3:82  6.02
    Gunning Fog               10.44                    3:82  9.06
    sentence length           11                       3:82  8.47
    mean dependency distance  absent (no parse)        -     absent (no parse)
    tree depth                absent (no parse)        -     -
    subordinate clauses       absent (no parse)        -     -
    center-embedding          absent (no parse)        -     -
    nominalization ratio      0.093 (10 of 107 words)  3:82  0.079 (10 of 127 words)
    passive voice             -                        -     absent (no parse)
  ```

  (5 passages, so the p90 of the passage metrics is their worst; 15 sentences, so sentence length's p90 is the 14th smallest, 11 words, at its first sentence of 11 words).
- [x] WHEN `tests/fixtures/long.md` (flagged) and `tests/fixtures/nominal.md` (one sentence of 14 words, so without a diagnostic) are checked in that order without a model, THE `check` command SHALL exit 1 and print M5's diagnostic for long.md, then the lines below, and nothing for nominal.md, which is a reported file with no diagnostic and so counts toward the two files of criterion 7 (the run line is printed, after an empty line, and is the output's last line, with no empty line after it); stderr SHALL hold M3b criterion 5's notice:

  ```text
  tests/fixtures/long.md: worst sentence length 30 at 3:20 (max 25)

  run: worst sentence length 30 at tests/fixtures/long.md:3:20 (max 25)
  ```

**Implementation Details:**

- The p90 rank in integers, `(9 * n + 9) / 10` and for FRE `(n + 9) / 10`, over values sorted with `f64::total_cmp`; a run's p90 is not a fold of the files' p90s, so it keeps every candidate's value with its file and range.
- The run's worst is M6's fold over the files' worsts, with the file's path beside the range; the whole-run values from the files' summed counts.
- `summary.rs` gains the run block, `json.rs` the keys `aggregate` and `run`, `check`'s text the file and run lines after its unchanged diagnostics, `cli.rs` the option `--aggregate` on `analyze` only.
- README, in this commit: the `analyze` line gains `--aggregate worst|p90`, the run block and `check`'s file and run lines are named.
- The intro example of spec.md (MODIFIED above) is re-run with the tested model on a file whose line 42 is M3a's example sentence; its output must equal the example, and the date after "verbatim output" becomes that of the run.
- Tests that assert the whole output of an `analyze` run of several files, such as `analyze_prints_span_and_word_counts_per_file` in `tests/cli.rs`, are rewritten for the run block, as the delta's change, not to make code pass (A2).

## M8 — Per-sentence rows (Status: DONE)
<a id="M8"></a>

Let `analyze --sentences` print a row per sentence with its own values after each file's table, and a `sentences` array per file in JSON.

**Acceptance Criteria:**

- [x] THE `analyze` command SHALL accept `--sentences`, a switch without a value, off by default, which `vernier analyze --help` lists; THE `check` command SHALL refuse `--sentences` as a usage error (M5 criterion 2).
- [x] WHEN `--sentences` is given in the `text` or `compact` format, THE `analyze` command SHALL print, right after each reported file's table (M6 criterion 8) and before the next file's M1 line or the run block (M7 criterion 5), a sentence table: a header row and one row per sentence of the file, in source order, each holding that sentence's values (Definitions, *Sentence values*); the columns SHALL be laid out as M6 criterion 8 lays out the file table. The headers SHALL be `sentence`, `words`, `FRE`, `FKGL`, `Fog`, `nominalizations`, then `MDD`, `depth`, `clauses`, `center-embedding` and `passives` exactly when `--model-path` is given (for every file of the run, whatever its sentences), and last `flags`. A file without a sentence SHALL get the header row alone. (Clarified by the user on 2026-12-09, Q1: the recommended answer.)
- [x] THE sentence table SHALL read: the position as `LINE:COL`; words, tree depth, subordinate clauses, center-embedding and passives as integers; FRE, FKGL, Fog and MDD with two decimals, rounded as M6 criterion 8 rounds; nominalizations as the count; center-embedding of a parsed sentence without one as `none`; an absent value as `absent (<reason>)`; flags as the names joined with `, `, or `-`.
- [x] THE output of `analyze` with `--sentences`, its sentence tables taken out, SHALL equal byte for byte its output without `--sentences`, for every format but `json`, every `--aggregate` and every list of files; and the rows SHALL be the same under `--aggregate worst` and `--aggregate p90` (property test over generated documents).
- [x] THE sentence rows of a file SHALL satisfy, without a model and with a test parser (property tests over generated documents): the number of rows equals the file's `sentences` count; the i-th row is at the i-th sentence's first character, which is the position that sentence's diagnostic shows when it is flagged; WHEN the file has a sentence, the mean of the rows' words equals the file's whole-file sentence length, and WHEN it has none, there is no row and that value is absent (`no sentences`); and the rows' flags are not `-` exactly for the sentences `check` reports a diagnostic for under the same thresholds and parser, naming the distinct `flags` of that diagnostic in their order.
- [x] FOR sentence length, and for mean dependency distance, tree depth, subordinate clauses and center-embedding over the rows that have a value, THE hardest value over a file's rows SHALL equal the file's worst value of that metric (M6, the default aggregate), and WHEN that worst value has a position, the first row with that value SHALL be at it (for a center-embedding of distance 0: the first row whose `flags` hold `CenterEmbedding`, since a row reading `none` is 0 in JSON); WHEN no row has a value of such a metric, the file's worst value SHALL be absent with its reason of Definitions, *File metrics*, except that WHEN sentences were parsed but no row has a center-embedding, the file's worst center-embedding SHALL be `none` (property test with a test parser). FOR FRE, FKGL, Fog and the nominalization ratio no such equality SHALL be required: their worst value is over passages (M6), so a row may read harder than it; WHEN a file has exactly one sentence, that sentence's FRE, FKGL, Fog and nominalization ratio (JSON `nominalization_ratio`) SHALL equal the file's whole-file and worst values (property test); otherwise no equality is required.
- [x] WHEN `--format json` is given, THE JSON document of M6 criterion 7 and M7 criterion 4 SHALL hold, in each file object, the key `sentences`, with `schema_version` still 2 and every other key unchanged: under `analyze --sentences` an array with one object per sentence, in source order, holding every JSON key of Definitions, *Sentence values* (a number, or `null` when absent; `flags` an array of names), and otherwise `null`, for `check` too. WHEN the file has a sentence, M2's formulas over the summed `words`, `syllables` and `complex_words` of a file's sentence objects, with sentences = their number, SHALL give the file's whole-file FRE, FKGL and Fog within 1e-9, and the summed `nominalizations` SHALL equal the file's `nominalizations` (property test).
- [x] WHEN `tests/fixtures/sample.md` is analyzed with `--sentences` without a model, THE `analyze` command SHALL print exactly the lines below and, on stderr, M3b criterion 5's notice:

  ```text
  tests/fixtures/sample.md: 7 prose spans, 26 words
    metric                    worst                  at   whole file
    sentences                 -                      -    4
    syllables                 -                      -    52
    complex words             -                      -    7
    Flesch Reading Ease       31.04                  7:1  31.04
    Flesch-Kincaid Grade      10.55                  7:1  10.55
    Gunning Fog               13.37                  7:1  13.37
    sentence length           13                     7:1  6.50
    mean dependency distance  absent (no parse)      -    absent (no parse)
    tree depth                absent (no parse)      -    -
    subordinate clauses       absent (no parse)      -    -
    center-embedding          absent (no parse)      -    -
    nominalization ratio      0.038 (1 of 26 words)  7:1  0.038 (1 of 26 words)
    passive voice             -                      -    absent (no parse)
    sentence  words  FRE     FKGL   Fog    nominalizations  flags
    7:1       13     -21.11  19.43  23.66  1                -
    9:3       7      103.04  0.63   2.80   0                -
    10:3      3      34.59   9.18   14.53  0                -
    12:3      3      62.79   5.25   1.20   0                -
  ```

  The file table's FRE 31.0375 and FKGL 10.545 are exact decimal ties, which the binary prints today as `31.04` and `10.55` (f64 31.037500000000023 and 10.545000000000002, above the tie in every term order tried); this criterion pins them as M6 criterion 8 already does and the implementation SHALL NOT change that table (criterion 4). Every value the rows render lies at least 0.07 of a unit in its last shown digit away from a rounding tie (the closest: FRE 103.0443 and FKGL 0.6257 at 9:3); with `--max-sentence-len 10` the row 7:1 SHALL read `LongSentence` under `flags`, and the rest of the output SHALL stay as above.
- [x] WHEN `tests/fixtures/example.md` is analyzed with `--sentences` and the tested model (M3b; in `tests/model.rs`, gated by `VERNIER_TEST_MODEL` as in M3b criterion 4), THE sentence table SHALL read exactly:

  ```text
    sentence  words  FRE     FKGL   Fog    nominalizations  MDD   depth  clauses  center-embedding  passives  flags
    1:1       13     -21.11  19.43  23.66  1                2.67  4      1        8                 0         CenterEmbedding
  ```

**Implementation Details:**

- `cli.rs`: `AnalyzeArgs` gains the field `shows_sentences: bool` with `#[arg(long = "sentences")]`, so the switch stays `--sentences`; `check` has no such field, so clap refuses it, as it refuses `check --aggregate`.
- A per-sentence row type built from `SentenceAnalysis`, its located span (`LocatedUnits.sentences` of M7) and its flag names from `diagnostic::flag_messages`, the function `check`'s diagnostics use, so the flags cell and the diagnostic cannot drift apart; whether the syntactic columns are shown is decided once per run, from whether a parser was loaded, not per file.
- `summary.rs`: the table layout of M6 (`layout`, four columns) generalised to any number of columns, the M6 and M7 tables rendering unchanged; `render_sentences`.
- `json.rs`: `FileReport` and `FileJson` gain `sentences: Option<…>`, serialised as `null` when `None`; the key set of `metrics` is unchanged.
- `main.rs`: `Mode::Analyze` carries the switch; the sentence table is written after `render` in `print_report`.
- Illustration, the first sentence of `tests/fixtures/sample.md` in JSON without a model: `{"line": 7, "column": 1, "end_line": 7, "end_column": 110, "words": 13, "syllables": 33, "complex_words": 6, "flesch_reading_ease": -21.11384615384611, "flesch_kincaid_grade": 19.43384615384615, "gunning_fog": 23.661538461538463, "nominalizations": 1, "nominalization_ratio": 0.07692307692307693, "mean_dependency_distance": null, "tree_depth": null, "subordinate_clauses": null, "center_embedding": null, "passives": null, "flags": []}`.
- README, in this milestone's commit: the `analyze` line names `--sentences` and the `sentences` key.
- No assertion of M1–M7 is expected to change: the default text and compact output is unchanged (criterion 4), and no test pins a file object's keys. The 9 `FileReport { … }` literals in tests (8 in `src/json.rs`, 1 in `tests/positions.rs`) gain `sentences: None`, a construction change, not a weakened assertion; a test that turns red anyway is rewritten as the delta's change and named in the plan (A2).
- The milestone touches more than 5 files (`cli.rs`, `summary.rs`, `json.rs`, `main.rs`, `tests/cli.rs`, `tests/model.rs`, `tests/positions.rs`, README); its plan splits it into tasks of at most 5 files.
