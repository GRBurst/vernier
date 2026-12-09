# Next work after spec 001 — open questions answered (2026-12-09)

**Subject:** three questions the orchestrator asked after spec 001 reached `DONE`: the M4 nominalization stoplist (Q1), the ONNX parser's speed (Q2), and which backlog items can go ahead without the user (Q3).
**Evidence:** runs of vernier's own nominalization predicate over three corpora (Q1), a timing and logit-diff spike plus end-to-end runs of two release builds (Q2), the repository's git history, `docs/BACKLOG.md`, `docs/HANDOVER.md` and `docs/PROCESS.md` (Q3), ONNX Runtime documentation (URLs below).
**Scratch:** programs, labels and logs live in the untracked `.sdd/next-questions/` (`spike/src/bin/nomz.rs`, `spike/src/bin/bench.rs`, `labels.py`, `oracle.py`, `precision.py`, `runs/*.log`); everything needed to judge the answers is quoted here.

## Summary

| # | Question | Verdict | Tier | Confidence |
|---|---|---|---|---|
| Q1 | Add `segment`, `distance`, `evidence`, `density`, `reference` to the stoplist? | **Add `segment` only.** The other four are real nominalizations (dense → density, refer → reference, evident → evidence, distant → distance). Also add 31 other measured false positives (32 words in all, list below). Held-out precision rises from 87.5 % to 92.8 %, and no real nominalization is removed. | `direct-patch` | high (segment, density, reference, evidence), medium-high (distance; the 32-word list) |
| Q2 | A speed-up that keeps the output the same? | **Yes. Turn off ONNX Runtime's intra-op spinning** (one line in `OnnxParser::load`). The logits stay bit-identical, the outputs byte-identical. On this (loaded) laptop, parse wall time is about 2.1× faster (median 62.8 s → 30.5 s on `parser-sample.md`) and CPU time about 3.3× lower. Nothing else tried helped. | `direct-patch` (+ re-measure `performance-baseline.md`) | high (identity, CPU); medium (wall gain on an idle machine) |
| Q3 | What can go ahead without the user? | **Q1, then Q2, then BACKLOG 13** (tooling, optional before the next delta). Items 3, 4, 5, 6 (binding criterion), 10 and 12 wait for their triggers. **For the user:** the audit-028 gate together with BACKLOG 14 (one PROCESS change), plus one optional speed question for BACKLOG 10. | — | high |

---

## Q1 — Nominalization stoplist

### What the spec says (summary)

Spec 001 M4 criterion 1 (`docs/specs/001-vernier/spec.md:228`):

> THE engine SHALL count as a nominalization a word whose lower-cased lemma ends in `-tion`, `-sion`, `-ment`, `-ance`, `-ence` or `-ity`, has at least 7 letters, and is not on the committed stoplist `data/nominalization-stoplist.txt` (seeded from pybiber, MIT, keeping its notice).

M4's plan defines the target concept as "nominalizations (nouns derived from verbs or adjectives …)" (`plan-M4.md:9`).
The stoplist (`data/nominalization-stoplist.txt`, 63 lines) holds 30 pybiber singulars (e.g. `apartment`, `business`, `city`, `question`, `station`) and 22 research additions (`advance … version`).
The research behind it (`research/metrics.md` §4) recommended (line 173):

> **Seed `data/nominalization-stoplist.txt`** from the pybiber list (MIT; keep the attribution) plus the spike's high-frequency false positives listed above. Then extend it after running `vernier` on real READMEs, and commit that measurement.

The M4 plan's coverage gap (`plan-M4.md:190`) planned the same "later stoplist pass": "note any obvious false positive for a later stoplist pass. A committed measurement is deferred to the first user report (BACKLOG)". No BACKLOG item carries that deferral; the HANDOVER open task does (`docs/HANDOVER.md:45`, `:138`): "Candidate stoplist additions for later: `segment`, maybe `distance`, `evidence`, `density`, `reference`" and "decide on real prose, not by guess".

### Method

- **Detector:** a spike binary (`nomz.rs`) calls vernier's own code, the same path as `analyze` without a model: `prose::blocks` → `Block::from_spans` → `sentence::sentences` → `words::words` → `surface_lemma`, then the spec's predicate (suffix, ≥ 7 letters, `Stoplist::committed`). Every candidate token is counted. Surface mode is a slight superset of the parsed mode, which also needs a `NOUN` tag.
- **Corpora:**
  - *docs:* the 56 Markdown files of this repository at `ecabef0` (`.sdd/d001-corpus`, the corpus of delta 001), 36,355 prose words.
  - *OneStopEnglish:* the Advanced level, 189 news texts, 156,567 words.
  - *CLEAR:* 4,724 excerpts, 825,361 words. It is **held out**: no stoplist word was chosen on it.
- **Labels:**
  - The strict oracle of research §4 (`research/metrics.md:140–143`): a match is *deverbal* or *deadjectival* if NOMLEX/NOMLEX-plus or a WordNet 3.1 derivation pointer gives a base "shorter and shares the stem", else *other*.
  - Hand corrections where the oracle is wrong in either direction:
    - Real nominalizations the oracle misses: *nominalization, tokenization, ability, inequality, necessity, entrance, discretion, detention, erosion, clarity …*
    - Oracle "nominal" labels whose base is not a current English base word:
      - *television* (`televise` is a back-formation from *television*: <https://en.wiktionary.org/wiki/televise>);
      - *surveillance* (oracle base `survey`; `surveil` is a back-formation, first attested 1903: <https://en.wiktionary.org/wiki/surveil>);
      - *community* (oracle base `communal`);
      - *experience* (oracle base `experient`, obsolete);
      - *nutrition* (oracle base `nutrify`).
    - Research §4 had already judged *television* and *community* to be wrong oracle labels (`research/metrics.md:146`).
  - Names and identifiers (`textcomplexity`, `schema_version`, `lawrence`, …) count as non-words.
- **Precision** = tokens that really are nominalizations ÷ all tokens counted, before and after adding words to the list.

### Per candidate (contexts sampled from the runs)

| Candidate | Derivation | Tokens docs / OneStop / CLEAR | Typical context | Verdict |
|---|---|---|---|---|
| `segment` | none: the noun is the base; the verb is a conversion from it | 12 / 1 / 7 | "a UAX #29 word segment" (a technical term) | **add** |
| `distance` | deadjectival, *distant* + -ce (the -ant → -ance pattern of *important → importance*) | 18 / 7 / 184 | "mean dependency distance", "at a distance" | keep counting |
| `evidence` | deadjectival, *evident* → *evidence* | 12 / 46 / 54 | "**Evidence:** research/…", "evidence that…" | keep counting |
| `density` | deadjectival, *dense* + -ity (the textbook case) | 1 / 8 / 48 | "population density" | keep counting |
| `reference` | deverbal, *refer* + -ence | 24 / 2 / 31 | "the UDPipe 2 reference", "frame of reference" | keep counting |

Adding all five HANDOVER candidates removes real nominalizations: 55 of 67 removed tokens in docs, 63 of 64 in OneStopEnglish and 317 of 324 in CLEAR.
Precision falls on both prose corpora (88.1 % → 87.9 %, 87.5 % → 87.2 %).
They feel like false positives on technical prose only because they are frequent technical *terms*. A term derived from a verb or adjective is still a nominalization.

### Other frequent false positives

The most frequent false positives (tokens) were:

- **docs:** `provenance` 13, `segment` 12, `licence` 8, `friction` 6, `precondition` 6, `dimension` 5, `sequence` 3, `increment` 3, `implement` 2 (a verb when counted without a parse).
- **OneStopEnglish:** `experience` 64, `community` 61, `television` 22, `surveillance` 22, `proportion` 20, `finance` 16, `parliament` 15, `mansion` 14, `auction` 12, `tournament` 11, `corporation` 9, `ambition` 8, `licence` 7, `pension` 7, `portion` 6.

**Proposed additions (32):** every lemma labelled *not a nominalization* with ≥ 3 tokens in docs or OneStopEnglish that is not a name:

```text
ambition auction celebrity community corporation dignity dimension experience finance friction
implement increment licence malnutrition mansion monument nuisance nutrition parliament pension
petition portion precaution precondition proportion provenance segment sequence substance
surveillance television tournament
```

The list already has a precedent for the hardest cases, nouns whose verb has the same form (*experience*):

- `influence`, `balance`, `question`, `comment` and `witness` are on it.
- NOMLEX lists `question` and `balance` as nominalizations too (`research/metrics.md:134`).

A noun with a same-form verb is a conversion pair, not a suffix derivation.

### Precision (tokens counted; hand-corrected labels)

| Stoplist | docs | OneStopEnglish | CLEAR (held out) | Real nominalizations removed |
|---|---|---|---|---|
| now | 90.7 % (741) | 88.1 % (3,341) | 87.5 % (12,199) | — |
| + `segment` | 92.2 % | 88.1 % | 87.5 % | 0 |
| + the 5 HANDOVER candidates | 91.5 % | 87.9 % | 87.2 % | 55 / 63 / 317 |
| + 27 (only where oracle and hand agree) | 98.4 % | 92.7 % | 90.8 % | 0 |
| **+ 32 proposed** | **98.8 %** | **98.1 %** | **92.8 %** | **0** |

A check against the oracle alone, without hand corrections, shows the same direction:

- docs: 86.2 % → 93.5 %;
- CLEAR: 86.8 % → 89.8 %.

The 27-word subset removes no token the oracle calls nominal.

On held-out CLEAR, the 32 words remove 699 tokens and none of them is a real nominalization. The 5.3 pp gain is therefore not tuned to the selection corpora.

Recall does not change: a stoplist only removes tokens, and none of the removed ones is a nominalization.

### Tier

**`direct-patch`** (PROCESS: "Fix, typo, dependency bump; no contract change"). Reasons:

- The spec names the file, not its entries. "Not on the committed stoplist" stays true word for word, and the research and the M4 plan both planned extending the list after real runs.
- No spec example or test fixture contains any of the 32 words:
  - The grep of `tests/`, `src/`, `README.md` and `docs/examples` finds them only in code comments.
  - `spec.md` uses `segment`, `dimension`, `sequence`, `provenance` and `implement` only in definitions, never in a worked number.
- In a scratch worktree with all 32 words appended, `cargo test --offline -q` was green: 300 lib, 11 bin, 51 cli, 1 examples, 9 onnx and 1 positions tests. The 5 model tests were skipped because no model was set.
- The existing property `stoplisted_lemmas_and_their_plurals_are_not_nominalizations` (`src/nominalization.rs:185`, plan P2) iterates every entry, so each new word is tested with its plural.

No audit (D11) is due: this is planned work, not a corrected mistake.
The patch should add a header comment with the provenance (this report, the selection rule and the corpora), like the existing "Added for vernier" block.
It should also close the dangling "deferred to the first user report (BACKLOG)" of `plan-M4.md:190` by citing this report as the committed measurement.

Alternatives evaluated:

- *27 words only* (where oracle and hand agree): reproducible without judgement, but CLEAR precision is 90.8 %, not 92.8 %.
- *A NOMLEX lookup instead of a stoplist*: rejected by the research, because NOMLEX has no written licence terms (`research/metrics.md:176`).
- *Drop `-ity`*: out of scope; it changes the spec.

---

## Q2 — Parser speed

### Where the time goes

`OnnxParser::load` (`src/onnx.rs:191`) builds the session with no options:

```rust
let session = Session::builder()
    .and_then(|mut builder| builder.commit_from_file(&model))
```

`parse` builds a masked batch per sentence (one row per sub-word piece, width n+3) and runs it 16 rows at a time (`CHUNK_ROWS`).

A spike (`bench.rs`) copies that path with switchable session options and dumps the logits.
On `docs/specs/001-vernier/measurements/parser-sample.md` (50 sentences, 996 pieces; 964 words by the baseline's count), the time splits as follows:

- `session.run` takes about 98 % of the parse wall time.
- Decoding takes 0.4–0.7 s.
- Tokenizing takes almost nothing.

Rust-side changes (fewer allocations, LTO, `codegen-units = 1`) can therefore win at most about 2 %.

### What ONNX Runtime does by default

ONNX Runtime's threading guide (<https://onnxruntime.ai/docs/performance/tune-performance/threading.html>) gives the defaults:

- `intra_op_num_threads = 0`, which means "number of physical CPU cores", here 8.
- The graph optimization level is `ORT_ENABLE_ALL`.

The ort crate's builder documentation (ort-2.0.0-rc.13, `impl_options.rs:479`) agrees: "All optimizations (i.e. `GraphOptimizationLevel::Level3`) are enabled by default."
On spinning, the guide says:

> Thread-Pool Spinning Behavior — Controls whether additional INTRA or INTER threads spin waiting for work. Provides faster inference but consumes more CPU cycles, resources, and power. Default: 1 (Enabled)

The ORT C API documentation (<https://onnxruntime.ai/docs/api/c/struct_ort_api.html>) adds: "0 = It won't spin (recommended if CPU usage is high)".
In ort, the switch is `SessionBuilder::with_intra_op_spinning(false)` (`impl_config_keys.rs:99`), which sets `session.intra_op.allow_spinning = 0`.

### Measurements

Conditions:

- Ryzen 7 PRO 5850U, 8 cores / 16 threads, `powersave` governor.
- ONNX Runtime 1.27.1 from nix; model `.sdd/m3b-spike/models/rbeg-onnx`; release builds.
- Other sandboxes kept the load average at 10–43 for the whole session. An idle machine was not available.

**Spike, parse of `parser-sample.md`.** Five interleaved rounds (`runs/abab1.log`, `runs/abab2.log`):

| Config | Wall (s), 5 runs | Median wall | CPU (s) | Peak RSS |
|---|---|---|---|---|
| vernier today (spinning on, 16-row chunks) | 71.1, 62.8, 55.6, 48.7, 73.8 | **62.8** | 564–718 | 961–986 MB |
| spinning off | 39.1, 29.7, 31.3, 29.5, 30.5 | **30.5** | 190–216 | 958–996 MB |
| spinning off, whole sentence in one run | 37.8, 28.2, 38.8 | 37.8 | 197–226 | 1.24–1.26 GB |

Single exploratory runs, all slower or no better:

| Config | Wall | Peak RSS |
|---|---|---|
| cross-sentence packing of 64 rows | 100.6 s | — |
| cross-sentence packing of 128 rows | 87.8 s | 1.45 GB |
| 4 threads | 151.7 s | — |
| 16 threads | 71.4 s | — |
| optimization level 1 | 65.3 s | — |

**Identity.** Every configuration was checked against a second session built exactly as vernier builds it today (`runs/diff1.log`):

- With spinning off — alone, with whole-sentence runs, with 64-row packing, with 4 threads — the logits are **bit-identical**: 73,326,552 of 73,326,552 floats, maximum |diff| 0.
- The decoded token dumps of all eight exploratory configs are identical (md5 `409857679975ffbf151b13f40641e6b6`).

This is stronger than "identical at the output level": the floats themselves do not move.

**End to end.** The base build `target/release/vernier` was compared with a scratch build carrying the one-line patch:

```rust
let session = Session::builder()
    .and_then(|builder| Ok(builder.with_intra_op_spinning(false)?))
    .and_then(|mut builder| builder.commit_from_file(&model))
```

| Run | Base wall / user CPU | Spinning off | Output |
|---|---|---|---|
| `check --format json --model-path M parser-sample.md tests/fixtures/*.md`, round 1 | 89.5 s / 952 s | 50.2 s / 318 s | JSON md5 identical, stderr empty |
| same, round 2 | 151.8 s / 1192 s | 67.3 s / 331 s | identical |
| `analyze` (sample + fixtures) and `check` (example, sample, long), text | 73.2 s / 881 s | 55.8 s / 332 s | stdout identical |

With the patch, `VERNIER_TEST_MODEL=… cargo test --release --test model --test onnx` passed 5 + 9. The model tests include `the_spec_intro_example_is_vernier_s_output`, which compares the output byte for byte.

### Interpretation

- **Why it helps:** vernier makes many short runs, one per 16-row chunk of each sentence (at least 63 for this file's 996 rows). Between them the main thread decodes and allocates. Meanwhile the pool's other worker threads spin. On a busy machine those spinning threads take cores from the threads doing work.
- **CPU:** the cut of about 3.3× is robust; it is CPU that spinning burned for nothing.
- **Wall time:** the 2.1× gain was measured under load. On an idle machine the gain is expected to be smaller, perhaps none, because spinning exists to shave latency when cores are free. This was not measured.
- **Known gap:** the best spinning-off runs (28.2–29.7 s) match the M3b spike's 28.7–29.2 s for the whole sample. That spike was the source of the "Known gap: the full run is about 1.4× slower than the spike's whole-sample time; not investigated" (`measurements/performance-baseline.md:23`). Spinning is therefore the likely cause of the gap (medium confidence).
- **Memory:** peak RSS does not change.

### Rejected

| Option | Why rejected |
|---|---|
| Whole-sentence runs | no consistent gain; RSS above the 1 GiB budget |
| Cross-sentence packing | slower, more memory |
| Thread counts | the default (8 physical cores) is best |
| Optimization levels | the default is already the highest |
| LTO, `codegen-units` | ≤ 2 % of wall time is outside ORT |
| fp16 or int8 quantization | changes logits, so possibly output: a spec decision with an ADR |

### Tier and triggers

- **Tier: `direct-patch`.** There is no contract change: the spec says nothing about session options, and the output is byte-identical with bit-identical logits.
- **Test-first (D10):** no failing test can express a scheduler option. The guard is the existing byte-for-byte model test plus `tests/onnx.rs`, run with the model. The commit should say so.
- **Same commit:** re-measure `measurements/performance-baseline.md` with its documented command, on a machine as idle as possible, and replace the "Known gap" note with the finding.
- **BACKLOG 10's trigger** ("M3b is DONE **and a user asks for speed**") is **not met**: M3b is done, but the user has not asked. The spinning patch is not item 10: it adds no backend and changes no output, so it needs no trigger.
- **BACKLOG 6's binding-criterion trigger** (a faster backend, or a user reporting a run as too slow) is also not met. The baseline stays a measurement, not a gate.

---

## Q3 — Backlog items: now, later, or the user

### Trigger check

| Item | Trigger (BACKLOG text) | Met? | Classification |
|---|---|---|---|
| 3 Configuration file | "a user runs `check` in CI with non-default flags on more than one repository" | no | wait |
| 4 Inline suppression | "the first false positive that has no fix in the text" | no; none recorded (`plan-M3a.md:141` leaves judging the center-embedding rule on real prose to the user) | wait (optional question below) |
| 5 Other languages | "a UD model for a second language is licensed … and requested" | no | wait |
| 6 Performance budget (binding) | "a faster backend (item 10) or a user reporting that a run is too slow" | no | wait; re-measure the baseline with Q2 |
| 10 Selectable parser backend | "M3b is DONE and a user asks for speed" | half: M3b is DONE, nobody asked | user question (optional) |
| 12 Per-sentence output | "the user asks for it after delta 001 lands" | no; the user called it "not the main goal" | wait |
| 13 `spec-check` cannot check a delta | "the next delta" | no, but it is pure tooling | workable now (optional) |
| 14 PROCESS: restart the review pass count | "the next change to PROCESS, or the next review that reaches pass 4" | fires together with the audit-028 gate, which changes PROCESS | user question |
| Gate from audit 028 | HANDOVER: "Not added; the user decides." | — | user question |

### Order of work that needs no user

1. **The stoplist patch (Q1)**, `direct-patch`, 1–2 files (`data/nominalization-stoplist.txt`, `docs/HANDOVER.md`).
2. **Spinning off (Q2)**, `direct-patch`, 3 files (`src/onnx.rs`, `measurements/performance-baseline.md`, `docs/HANDOVER.md`).
3. **BACKLOG 13, a delta mode for `spec-check`** (optional now, due at the next delta).
   - The delta format is defined in PROCESS §Deltas (`docs/PROCESS.md:75–96`): `# Delta NNN — …`, `**Target:**`, `**Status:**`, `## MODIFIED` / `## ADDED / REMOVED` with milestone blocks.
   - So `tools/spec-check/spec_check.py` can learn it without a user decision, test first in `test_spec_check.py`.
   - It makes the gate check more; it does not loosen it. Tier `direct-patch`.
   - It also removes the stand-in of audit 032.

The HANDOVER's own next action, the user checking the first `verify` run on GitHub for BACKLOG 7, stays first for the user and blocks none of these.

### The user's question batch

**A. One PROCESS change: the audit-028 gate together with BACKLOG 14.**

**Question:**

> Should a commit-msg hook reject any commit that stages more than 5 files unless its message carries a marker such as `split-exempt: <reason>`? And should the 4-pass review limit restart when a Clarification rewrite replaces the text under review?

**Recommended:** yes to both.

**Evidence:**

- Of 175 non-merge commits (to `2d9345e`), 6 staged more than 5 files.
- Two broke the rule: `4b3304c` and `7ab9f24` (M6 T5, T7; audit 028).
- Four were legitimate and would carry the marker: the repository's `Init` `ab7b17a` (20 files), the initial M1 scaffold `c946bae` (25), measurement data `e44ddfc` (21) and proptest seeds `9c12161` (6).
- So the gate would have caught both real violations, and the marker would have been needed 4 times in the project's life.

**How:** the hook belongs next to `commit-tier` in `devenv.nix` (git-hooks, `commit-msg` stage), because only that stage sees both the message and `git diff --cached --name-only`.
The user must re-enter `devenv shell` to install it; the sandbox cannot run devenv.

**Alternatives:**

- A pre-commit check with no marker would block legitimate data commits.
- No gate at all leaves the rule to memory, which audit 028 showed fails.

**B. BACKLOG 10, optional.**

**Question:**

> After the spinning fix (about 30 s for the 964-word sample on this laptop under load, against a budget of 60 s per 1000 words), do you want the faster UDPipe 1 backend (≈ 30× faster, 83 % vs 94.8 % UAS, a C++ dependency with an ADR, CC BY-NC-SA models)?

**Recommended:** not now. Item 10 stays waiting.

**C. BACKLOG 4, optional.**

**Question:**

> Among the 98 sentences vernier flagged in your README and spec (M7 by-hand run), was any flag wrong with no way to fix the text?

**Recommended:** answer only if one comes to mind. A "yes" fires item 4.

## Confidence and limits

- **Q1 labels:** part of them are a linguist's judgement on top of an oracle that research §4 rates ±5 pp. The direction of every result holds under the oracle alone, and the held-out corpus guards against tuning.
- **Q2 wall-time numbers** come from a shared, loaded machine. The bit-identity and the CPU saving do not depend on load; the wall-time factor does. The re-measurement belongs in `performance-baseline.md`.
- **Unverified:** behaviour with a different ONNX Runtime build (the M3b spike used the ORT 1.28.0 download). The spinning option exists in both.
