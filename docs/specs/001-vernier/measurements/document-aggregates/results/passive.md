Parsed CLEAR subset: 300 excerpts parsed completely (of 300 started; random sample of 300, seed 20261208), 2968 parsed sentences, 0 not parsed (too long for the model).

Passive constructions per parsed sentence: 0: 2414 (81.3 %), 1: 455 (15.3 %), 2: 79 (2.7 %), ≥3: 20 (0.7 %).

Worst sentence's passive count per excerpt: 0: 70, 1: 159, 2: 54, 3: 13, 4: 3, 6: 1.

| aggregate | ρ with difficulty (−BT_easiness) [95 % CI, 1000 resamples] | ρ with excerpt words |
|---|---|---:|
| passive: file count | 0.293 [0.175, 0.406] (n 300) | 0.060 |
| passive: per 100 words | 0.289 [0.174, 0.396] (n 300) | -0.065 |
| passive: share of sentences with one | 0.374 [0.266, 0.478] (n 300) | -0.020 |
| passive: worst sentence's count (max) | 0.256 [0.143, 0.370] (n 300) | 0.034 |
| passive: worst 100-word window's count | 0.259 [0.148, 0.379] (n 300) | 0.038 |
| MDD: pooled (whole file) | 0.409 [0.303, 0.494] (n 300) | 0.058 |
| MDD: worst sentence (max) | 0.251 [0.137, 0.364] (n 300) | 0.127 |
| MDD: p90 of sentences | 0.373 [0.271, 0.473] (n 300) | 0.034 |
| tree depth: mean | 0.419 [0.317, 0.522] (n 300) | -0.006 |
| tree depth: worst sentence (max) | 0.367 [0.255, 0.456] (n 300) | 0.021 |
| clauses: per sentence (mean) | 0.260 [0.155, 0.367] (n 300) | -0.060 |
| clauses: worst sentence (max) | 0.167 [0.052, 0.277] (n 300) | 0.006 |
| center-embedding: worst (max, none = 0) | 0.241 [0.132, 0.347] (n 300) | 0.130 |
| baseline: words | 0.097 [-0.015, 0.201] (n 300) | 1.000 |
| baseline: sentences | -0.424 [-0.520, -0.323] (n 300) | 0.241 |

Paired differences of ρ (row minus column), 95 % percentile bootstrap over excerpts, 1000 resamples:

| a | b | Δρ | 95 % CI |
|---|---|---:|---|
| passive: share of sentences with one | passive: worst sentence's count (max) | +0.118 | [+0.062, +0.172] |
| passive: file count | passive: worst sentence's count (max) | +0.037 | [-0.014, +0.084] |
| passive: per 100 words | passive: worst sentence's count (max) | +0.033 | [-0.021, +0.082] |
| passive: share of sentences with one | passive: file count | +0.081 | [+0.041, +0.124] |
| MDD: pooled (whole file) | MDD: worst sentence (max) | +0.158 | [+0.100, +0.218] |
| tree depth: mean | tree depth: worst sentence (max) | +0.052 | [-0.029, +0.137] |
| clauses: per sentence (mean) | clauses: worst sentence (max) | +0.093 | [+0.020, +0.173] |
