#!/usr/bin/env bash
# Reruns the measurement of ../document-aggregates.md. Copy this folder to .sdd/d001-agg of the
# repository (Cargo.toml finds vernier at ../..) and run it there, inside `devenv shell`.
# Data is fetched by URL into data/ and never committed (licenses: OneStopEnglish CC BY-SA 4.0,
# CLEAR CC BY-NC-SA 4.0). Needs network, git, unzip, curl, python3 (stdlib only).
set -euo pipefail
cd "$(dirname "$0")"
ROOT=$(git rev-parse --show-toplevel)
export CARGO_HOME=${CARGO_HOME:-$DEVENV_STATE/cargo} CARGO_TARGET_DIR=$ROOT/target
T=$CARGO_TARGET_DIR/release
mkdir -p data out

# 1. Data
[ -f data/onestop.zip ] || curl -fL -o data/onestop.zip https://github.com/nishkalavallabhi/OneStopEnglishCorpus/archive/refs/heads/master.zip
[ -d data/OneStopEnglishCorpus-master ] || (cd data && unzip -q onestop.zip)
[ -f data/clear.xlsx ] || curl -fL -o data/clear.xlsx https://github.com/scrosseye/CLEAR-Corpus/raw/main/CLEAR_corpus_final.xlsx
python3 scripts/prep.py
# the repository corpus of ../document-worst-case.md: the tracked Markdown files of commit ecabef0
[ -e ../d001-corpus ] || git -C "$ROOT" worktree add --detach .sdd/d001-corpus ecabef0

# 2. Build and per-file features (seconds)
cargo build --release --offline
ls -d "$PWD"/data/os/*/*.txt > out/os.list
ls -d "$PWD"/data/clear/*.txt > out/clear.list
(cd ../d001-corpus && git ls-files '*.md' | sed "s|^|$PWD/|") > out/repo.list
for c in repo os clear; do "$T/d001-agg" out/$c.list out/$c.csv; done
python3 - <<'PY'
import csv, collections
by = collections.defaultdict(dict)
for r in csv.DictReader(open("out/os.csv")):
    if r["half"] == "all":
        by[r["file"].split("/")[-1]][r["file"].split("/")[-2]] = (r["file"], int(float(r["n_words"])))
with open("out/os-budget.csv", "w") as f:
    for d in by.values():
        b = min(v[1] for v in d.values())
        for p, _ in d.values():
            f.write(f"{p},{b}\n")
PY
"$T/d001-agg" out/os.list out/os-eq.csv out/os-budget.csv

# 3. Per-sentence rows and the surface analyses (minutes)
for c in repo os clear; do "$T/sentences" out/$c.list out/sent-$c.csv; done
python3 scripts/stats.py 200          # out/stats-full.md, out/stats-key.md
python3 scripts/sentences.py          # out/sentences.md
BOOT=300 python3 scripts/floor_ci.py  # out/floor-ci.md
python3 scripts/windows_loc.py        # out/windows-loc.md
python3 scripts/window_shape.py       # out/window-shape.md
python3 scripts/coverage.py           # out/coverage.md (delta 001's coverage passage)

# 4. Parsed subset: 300 random CLEAR excerpts (about 1.5 h at 0.55 sentences/s); needs ORT_DYLIB_PATH
python3 - <<'PY'
import random
random.seed(20261208)
ids = [l.strip() for l in open("out/clear.list")]
open("out/clear-parse.list", "w").write("\n".join(sorted(random.sample(ids, 300))) + "\n")
PY
for k in 0 1 2 3; do "$T/sentences" out/clear-parse.list out/parsed-$k.csv parse $k 4 2> out/parsed-$k.log & done
wait
BOOT=1000 python3 scripts/passive.py  # out/passive.md
