## Floor sweep of the worst value (max over candidate sentences)

CLEAR: Spearman ρ of the worst value (oriented: higher = harder) with −BT_easiness, n = files with a candidate. OneStop eq-words: pairwise ordering accuracy of the three levels at equal word budgets (ties 0.5). Repo (56 files of ecabef0): files whose worst lies on a sentence of ≤ 3 words; on an audit's `Severity:` metadata paragraph; with no candidate.


### fre

| candidates | ρ CLEAR (n) | OS acc eq-words | repo worst ≤3 words | repo worst on metadata | repo no candidate | sentences dropped CLEAR | dropped repo |
|---|---:|---:|---:|---:|---:|---:|---:|
| none | 0.451 (4724) | 0.699 | 12 | 13 | 0 | 0.0% | 0.0% |
| ≥2 | 0.457 (4724) | 0.705 | 10 | 13 | 0 | 1.0% | 2.7% |
| ≥4 | 0.483 (4724) | 0.714 | 0 | 13 | 0 | 4.1% | 9.0% |
| ≥6 | 0.509 (4724) | 0.732 | 0 | 13 | 0 | 10.3% | 16.2% |
| ≥8 | 0.528 (4724) | 0.750 | 0 | 2 | 0 | 18.2% | 24.8% |
| ≥10 | 0.537 (4718) | 0.757 | 0 | 0 | 0 | 26.6% | 32.2% |
| ≥12 | 0.541 (4697) | 0.774 | 0 | 0 | 0 | 35.0% | 40.5% |
| ≥15 | 0.546 (4618) | 0.808 | 0 | 0 | 4 | 46.9% | 52.6% |
| terminated | 0.451 (4724) | 0.702 | 8 | 0 | 0 | 0.7% | 12.2% |
| ≥8 & terminated | 0.528 (4724) | 0.750 | 0 | 0 | 0 | 18.6% | 28.9% |

### fkgl

| candidates | ρ CLEAR (n) | OS acc eq-words | repo worst ≤3 words | repo worst on metadata | repo no candidate | sentences dropped CLEAR | dropped repo |
|---|---:|---:|---:|---:|---:|---:|---:|
| none | 0.528 (4724) | 0.869 | 7 | 4 | 0 | 0.0% | 0.0% |
| ≥2 | 0.530 (4724) | 0.877 | 5 | 4 | 0 | 1.0% | 2.7% |
| ≥4 | 0.533 (4724) | 0.883 | 0 | 4 | 0 | 4.1% | 9.0% |
| ≥6 | 0.533 (4724) | 0.884 | 0 | 4 | 0 | 10.3% | 16.2% |
| ≥8 | 0.532 (4724) | 0.886 | 0 | 0 | 0 | 18.2% | 24.8% |
| ≥10 | 0.532 (4718) | 0.888 | 0 | 0 | 0 | 26.6% | 32.2% |
| ≥12 | 0.529 (4697) | 0.886 | 0 | 0 | 0 | 35.0% | 40.5% |
| ≥15 | 0.517 (4618) | 0.890 | 0 | 0 | 4 | 46.9% | 52.6% |
| terminated | 0.528 (4724) | 0.876 | 5 | 0 | 0 | 0.7% | 12.2% |
| ≥8 & terminated | 0.532 (4724) | 0.886 | 0 | 0 | 0 | 18.6% | 28.9% |

### fog

| candidates | ρ CLEAR (n) | OS acc eq-words | repo worst ≤3 words | repo worst on metadata | repo no candidate | sentences dropped CLEAR | dropped repo |
|---|---:|---:|---:|---:|---:|---:|---:|
| none | 0.508 (4724) | 0.830 | 9 | 3 | 0 | 0.0% | 0.0% |
| ≥2 | 0.510 (4724) | 0.840 | 6 | 3 | 0 | 1.0% | 2.7% |
| ≥4 | 0.515 (4724) | 0.847 | 0 | 3 | 0 | 4.1% | 9.0% |
| ≥6 | 0.519 (4724) | 0.859 | 0 | 3 | 0 | 10.3% | 16.2% |
| ≥8 | 0.523 (4724) | 0.859 | 0 | 0 | 0 | 18.2% | 24.8% |
| ≥10 | 0.523 (4718) | 0.865 | 0 | 0 | 0 | 26.6% | 32.2% |
| ≥12 | 0.520 (4697) | 0.869 | 0 | 0 | 0 | 35.0% | 40.5% |
| ≥15 | 0.510 (4618) | 0.871 | 0 | 0 | 4 | 46.9% | 52.6% |
| terminated | 0.508 (4724) | 0.833 | 7 | 0 | 0 | 0.7% | 12.2% |
| ≥8 & terminated | 0.524 (4724) | 0.859 | 0 | 0 | 0 | 18.6% | 28.9% |

### nom

| candidates | ρ CLEAR (n) | OS acc eq-words | repo worst ≤3 words | repo worst on metadata | repo no candidate | sentences dropped CLEAR | dropped repo |
|---|---:|---:|---:|---:|---:|---:|---:|
| none | 0.353 (4724) | 0.505 | 13 | 25 | 0 | 0.0% | 0.0% |
| ≥2 | 0.352 (4724) | 0.503 | 11 | 25 | 0 | 1.0% | 2.7% |
| ≥4 | 0.353 (4724) | 0.506 | 0 | 25 | 0 | 4.1% | 9.0% |
| ≥6 | 0.363 (4724) | 0.507 | 0 | 25 | 0 | 10.3% | 16.2% |
| ≥8 | 0.376 (4724) | 0.519 | 0 | 6 | 0 | 18.2% | 24.8% |
| ≥10 | 0.390 (4718) | 0.522 | 0 | 0 | 0 | 26.6% | 32.2% |
| ≥12 | 0.406 (4697) | 0.526 | 0 | 0 | 0 | 35.0% | 40.5% |
| ≥15 | 0.411 (4618) | 0.559 | 0 | 0 | 4 | 46.9% | 52.6% |
| terminated | 0.352 (4724) | 0.500 | 7 | 0 | 0 | 0.7% | 12.2% |
| ≥8 & terminated | 0.375 (4724) | 0.518 | 0 | 0 | 0 | 18.6% | 28.9% |

## A sentence's score and its length

| corpus | metric | ρ(score, words) over sentences ≥ 8 words | files whose worst (≥ 8 words) is also the longest sentence |
|---|---|---:|---:|
| repo | fkgl | 0.737 | 35/56 (62%) |
| repo | fog | 0.738 | 30/56 (54%) |
| repo | fre | 0.398 | 20/56 (36%) |
| OneStop | fkgl | 0.786 | 351/567 (62%) |
| OneStop | fog | 0.737 | 308/567 (54%) |
| OneStop | fre | 0.485 | 95/567 (17%) |
| CLEAR | fkgl | 0.784 | 3444/4724 (73%) |
| CLEAR | fog | 0.763 | 3268/4724 (69%) |
| CLEAR | fre | 0.491 | 2025/4724 (43%) |

## Files where the nearest-rank p90 equals the worst value (FKGL, sentences ≥ 8 words)

| corpus | files | ≤ 9 candidates | p90 = worst |
|---|---:|---:|---:|
| repo | 56 | 25 | 25 |
| OneStop | 567 | 0 | 0 |
| CLEAR | 4724 | 3643 | 3659 |
