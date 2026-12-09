# Performance baseline — ONNX route (spec 001 M3b)

Recorded budget, accepted by the user on 2026-09-30 as a measurement, not a `just verify` gate (timing is noisy; BACKLOG 6 stays open for a binding criterion).
The spike's proposed budget (p95 ≤ 50 ms per sentence, RSS ≤ 200 MiB) was measured on the udpipe route and does not apply to the ONNX route the user chose.

| Scope | Budget | Measured 2026-09-28 (source: [plan-M3b.md, Measured](../plan-M3b.md#measured)) |
| :--- | :--- | :--- |
| Parsing per document | ≤ 60 s per 1000 words | `parser-sample.md`, 964 words: 39.2–43.8 s wall (3 runs) ≈ 41–45 s per 1000 words |
| Memory | peak RSS ≤ 1 GiB | 771–830 MB (`parser-sample.md`); 694–698 MB (`tests/fixtures/sample.md`) |
| No model | surface only, no runtime loaded | 0.00 s on `parser-sample.md` |

Conditions: laptop, 16 logical cores, `powersave` governor, ONNX Runtime 1.27.1 from nix, default intra-op threads, spinning on (before 2026-12-09; see the section below), model `ghotriw/roberta-base-english-ud-goeswith-onnx`, `cargo build --release`.
These are tendencies, not isolated reproducible benchmarks.

How to re-measure:

```sh
cargo build --release
/usr/bin/env time -f '%e s %M KB' target/release/vernier check --format compact \
  --model-path "$VERNIER_TEST_MODEL" docs/specs/001-vernier/measurements/parser-sample.md
```

Known gap (2026-09-30, user): the full run was about 1.4× slower than the spike's whole-sample time (28.7–29.2 s). Finding of 2026-12-09: ONNX Runtime's intra-op spinning explains it; see the section below.

## After intra-op spinning off (2026-12-09)

Change: `OnnxParser::load` (`src/onnx.rs`) calls `with_intra_op_spinning(false)`. Output unchanged: `analyze` and `check`, text and JSON, on `parser-sample.md` and `tests/fixtures/example.md` gave identical stdout (md5 match) with the old and new binaries; `VERNIER_TEST_MODEL=… cargo test --test model` 5 passed, `--test onnx` 9 passed. Evidence and the logit identity: `docs/specs/001-vernier/2026-12-09-next-work-questions-answered.md`, Q2.

Measured with the method above (`cargo build --release`, `check --format compact --model-path "$VERNIER_TEST_MODEL" parser-sample.md`), old and new binaries interleaved, same session:

| Binary | Wall (s), 3 runs | Median wall | Median per 1000 words (964 words) | User CPU (s), 3 runs | Peak RSS |
| :--- | :--- | :--- | :--- | :--- | :--- |
| old: spinning on (default) | 46.2, 39.3, 32.8 | 39.3 s | ≈ 41 s | 508, 499, 438 | 800–812 MB |
| new: spinning off | 34.0, 25.5, 28.7 | 28.7 s | ≈ 30 s | 191, 194, 198 | 807–837 MB |

Machine load during the runs: load average 21–28 on 16 logical cores (`uptime`), `powersave` governor, shared with other sessions; no idle machine was available. The old numbers of 2026-09-28 above are kept unchanged.

The new median (28.7 s) is within the M3b spike's whole-sample 28.7–29.2 s, so the known gap is closed on this machine. The budget (≤ 60 s per 1000 words) holds in both rows. The CPU saving (≈ 2.6× here, ≈ 3.3× in the spike) does not depend on load; the wall-time figure does.
