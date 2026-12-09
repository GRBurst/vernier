# vernier

Readability and syntactic-complexity analyzer for Markdown, written in Rust.
Status: spec 001 is DONE (M1–M7, 2026-12-09); overview in `docs/specs/001-vernier/2026-12-09-what-vernier-does.md`. M1 (prose extraction) and M2 (sentences, syllables, Flesch Reading Ease, Flesch-Kincaid Grade, Gunning Fog, `check` flags `LongSentence`) are implemented. M3a (mean dependency distance, tree depth, clause count and center-embedding from a UD parse), M3b (the parser: ONNX via `ort`, chosen from `docs/specs/001-vernier/research/m3b-parser-spike.md`), M4 (nominalization ratio; passive voice from a parse) and M5 (compiler-style diagnostics, `--format text|compact|json`) are implemented too. With `--model-path` vernier also reports the syntactic metrics and passive voice; a metric it cannot compute reads `absent (<reason>)`: `no parse`, `too long for the model`, `no content dependency`, `no sentences` or `no words`. Delta 001's M6 is implemented: `analyze` shows, beside each whole-file value, the worst passage of about 100 words (readability scores, nominalization ratio) or the worst sentence (length, syntactic metrics) and where it starts, and the JSON document is `schema_version` 2. M7 is implemented too: `analyze --aggregate p90` shows the 90th percentile in place of the worst, two or more files get a run block (text, compact) and a JSON `run`, and `check`'s text names each flagged file's worst broken rules and, last, the run's. Delta 001 is folded back into the spec. Delta 002's M8 is done: `analyze --sentences` prints, after each file's table, a table with one row per sentence (its own FRE, FKGL, Fog, nominalizations and flags; MDD, depth, clauses, center-embedding and passives with `--model-path`), and the JSON file object gains a `sentences` key (an array of per-sentence objects under `--sentences`, `null` otherwise); it is folded back into the spec (spec 001's M8 is DONE). Its gates and what is still owed are in `docs/specs/001-vernier/gates.md`. See `docs/HANDOVER.md`.

```sh
vernier analyze README.md                  # per file: M1 line + a table (metric, worst, at, whole file); exit 0
vernier analyze --sentences README.md     # after each file's table, a sentence table (sentence LINE:COL, words, FRE, FKGL, Fog, nominalizations, flags; with --model-path also MDD, depth, clauses, center-embedding, passives); with --format json each file's `sentences` array (`null` without the switch)
vernier analyze --aggregate p90 README.md  # the same with each metric's 90th percentile (p90) in place of its worst; --aggregate worst|p90, default worst
vernier analyze README.md docs/*.md        # two or more files: after the last table a run block (run: N files, P prose spans, W words + a table with PATH:LINE:COL, whole run)
vernier check README.md                    # warning[CognitiveOverload] per flagged sentence; exit 1 if any; 2 (wins) if a file is unreadable, the model cannot load, a sentence cannot be parsed or stdout cannot be written
vernier check README.md docs/*.md          # text only: after a flagged file's diagnostics its line (PATH: worst <metric> <value> at LINE:COL (max M); … per broken rule); for two or more files a last run line (run: … at PATH:LINE:COL …)
vernier check --format compact README.md   # path:line:col: CognitiveOverload: LongSentence: …
vernier check --format json README.md      # one JSON document, schema_version 2
```

With a parser model (see the license section below):

```sh
git clone https://huggingface.co/ghotriw/roberta-base-english-ud-goeswith-onnx model   # needs git-lfs; ~507 MB
export ORT_DYLIB_PATH=/path/to/libonnxruntime.so   # ONNX Runtime >= 1.17; devenv sets it
vernier check --model-path model docs/architecture.md
```

The model directory must contain `config.json`, `tokenizer.json` and `onnx/model.onnx`. Without `--model-path`, vernier prints one notice on stderr and reports surface metrics only (no ONNX Runtime needed). A missing or unusable model or runtime exits 2. Parsing is slow (about 0.5 s per sentence, ~0.8 GB RAM); a sentence longer than the model's 509 subword pieces keeps its surface metrics and reads `absent (too long for the model)`.

Colour appears only on a terminal with `NO_COLOR` unset or empty. A CI example is in `docs/examples/github-actions.yml`.

```sh
devenv shell          # pinned toolchain: rust, just, python3, git hooks
just verify           # all gates
```

How work happens here: `AGENTS.md` → `docs/PROCESS.md`.

## Parser model license

No model is bundled or downloaded. Syntactic metrics (spec 001 M3b) need the ONNX Universal Dependencies model
`ghotriw/roberta-base-english-ud-goeswith-onnx` (an export of `KoichiYasuoka/roberta-base-english-ud-goeswith`), passed
with `--model-path`; without one, vernier reports surface metrics only. The model is declared MIT, but it is trained on
UD English EWT and Atis (CC BY-SA 4.0) and on GUM, ParTUT and LinES (CC BY-NC-SA 4.0), so treat it as usable for
personal, non-commercial work only (`docs/specs/001-vernier/research/licenses.md`). vernier never redistributes it.
(The UDPipe 1 models, a possible later backend, are CC BY-NC-SA 4.0.)

The syllable counter's reference list is sampled from CMUdict (BSD-style; notice in
`docs/specs/001-vernier/measurements/CMUDICT-LICENSE`).

The nominalization stoplist `data/nominalization-stoplist.txt` is seeded from pybiber (MIT; notice in
`data/nominalization-stoplist.PYBIBER-LICENSE`).
