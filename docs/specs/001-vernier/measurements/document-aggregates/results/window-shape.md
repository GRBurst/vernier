| corpus | files | under 100 words | median windows per file | files with ≤ 9 windows (p90 = max) | files with ≤ 9 sentences of ≥ 8 words | median sentences per window | median words per window |
|---|---:|---:|---:|---:|---:|---:|---:|
| repo | 56 | 8 | 7.5 | 30 | 25 | 7 | 108 |
| os | 567 | 0 | 29 | 3 | 0 | 6 | 109 |
| clear | 4724 | 0 | 4 | 4509 | 3643 | 6 | 108 |

Run-level worst over the repo corpus (56 files; FRE shown as its own value, lower = harder):

| metric | worst sentence (≥ 8 words) | worst sliding window |
|---|---|---|
| fkgl | 55.828 at docs/specs/001-vernier/spec.md:213:3 (142 w) | 55.828 at docs/specs/001-vernier/spec.md:213:3 (1 sentences, 142 w) |
| fog | 58.772 at docs/specs/001-vernier/spec.md:213:3 (142 w) | 58.772 at docs/specs/001-vernier/spec.md:213:3 (1 sentences, 142 w) |
| fre | -53.652 at docs/specs/001-vernier/research/metrics.md:266:3 (13 w) | -52.280 at docs/specs/001-vernier/spec.md:213:3 (1 sentences, 142 w) |
| nom | 0.286 at tests/fixtures/nominal.md:1:1 (14 w) | 0.286 at tests/fixtures/nominal.md:1:1 (1 sentences, 14 w) |
| len | 142 at docs/specs/001-vernier/spec.md:213:3 (142 w) | – |

Medians over the repo corpus's files (FRE: lower = harder; files without a candidate left out):

| metric | whole file | worst sentence (≥ 8 words) | worst sliding window |
|---|---:|---:|---:|
| fkgl | 8.659 | 19.017 | 11.450 |
| fog | 10.287 | 22.000 | 14.333 |
| fre | 62.148 | 20.380 | 46.549 |
| nom | 0.018 | 0.111 | 0.036 |
