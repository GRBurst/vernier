| metric | files | worst sentence (≥8 w) is the longest | worst window contains the longest | worst window = whole file (<100 w or 1 window) | worst sentence (≥8 w) is an audit's `Severity:` paragraph | worst window contains one |
|---|---:|---:|---:|---:|---:|---:|
| fkgl | 56 | 35 | 43 | 9 | 0 | 3 |
| fog | 56 | 30 | 39 | 9 | 0 | 4 |
| fre | 56 | 20 | 34 | 9 | 2 | 4 |
| nom | 56 | 7 | 23 | 9 | 6 | 20 |

FKGL in files of ≥100 sentences:

| file | sentences | worst sentence | worst sliding window |
|---|---:|---|---|
| docs/CONSTITUTION.md | 105 | 18.5 at 27:3 (27 w) | 11.7 at 3:47 (8 sentences, 106 w) |
| docs/HANDOVER.md | 101 | 30.8 at 110:137 (74 w) | 18.6 at 109:165 (3 sentences, 131 w) |
| docs/specs/001-vernier/gates.md | 185 | 50.2 at 168:5 (127 w) | 50.2 at 168:5 (1 sentences, 127 w) |
| docs/specs/001-vernier/research/licenses.md | 133 | 24.7 at 77:5 (49 w) | 14.7 at 71:409 (6 sentences, 124 w) |
| docs/specs/001-vernier/research/m3b-parser-spike.md | 112 | 21.2 at 191:1 (51 w) | 19.2 at 191:1 (3 sentences, 130 w) |
| docs/specs/001-vernier/research/metrics.md | 219 | 32.3 at 127:5 (57 w) | 20.1 at 33:5 (3 sentences, 121 w) |
| docs/specs/001-vernier/spec.md | 143 | 55.8 at 213:3 (142 w) | 55.8 at 213:3 (1 sentences, 142 w) |

Influence of the audits' `Severity:` metadata paragraph: worst value with it minus without it, over the files that have one (median, max; and files where it changes at all).

| metric | files | worst sentence (≥8 w): median Δ, max Δ, files changed | worst sliding window: median Δ, max Δ, files changed |
|---|---:|---|---|
| fkgl | 25 | 0.000, 0.000, 0 | 0.000, 0.120, 3 |
| fog | 25 | 0.000, 0.000, 0 | 0.000, 0.187, 4 |
| fre | 25 | 0.000, 9.689, 2 | 0.000, 3.118, 4 |
| nom | 25 | 0.000, 0.125, 6 | 0.009, 0.028, 20 |
