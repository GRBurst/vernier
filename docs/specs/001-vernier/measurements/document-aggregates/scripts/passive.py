#!/usr/bin/env python3
"""Passive voice and syntactic aggregates on the parsed CLEAR subset (stdlib only).

Reads out/probe-*.csv and out/parsed-*.csv (the `sentences` binary in parse mode, over
out/clear-parse.list), out/sent-clear.csv (to keep only excerpts parsed completely) and
data/clear_labels.csv; writes out/passive.md. Difficulty = -BT_easiness; Spearman with a
percentile bootstrap over excerpts (B from env BOOT, default 1000).
"""
import csv, glob, os, random, importlib.util
from collections import defaultdict, Counter
here = os.path.dirname(__file__)
s = importlib.util.spec_from_file_location("stats", os.path.join(here, "stats.py"))
S = importlib.util.module_from_spec(s); s.loader.exec_module(S)
random.seed(20261208)
B = int(os.environ.get("BOOT", "1000"))

rows = defaultdict(dict)
for p in sorted(glob.glob("out/probe-*.csv") + glob.glob("out/parsed-*.csv")):
    for r in csv.DictReader(open(p)):
        rows[r["file"]][int(r["idx"])] = r
total = Counter(r["file"] for r in csv.DictReader(open("out/sent-clear.csv")))
files = sorted(f for f in rows if len(rows[f]) == total[f])
lab = {r["id"]: -float(r["bt_easiness"]) for r in csv.DictReader(open("data/clear_labels.csv"))}
y = [lab[os.path.basename(f)[:-4]] for f in files]

def sents(f):
    return [rows[f][i] for i in sorted(rows[f])]
def parsed(f):
    return [r for r in sents(f) if r["parsed"] == "1"]
def mdd(r):
    return int(r["dd_total"]) / int(r["dd_deps"]) if r["dd_deps"] not in ("", "0") else None

def win_passives(f):
    """Passives in the worst sliding window (from each parsed sentence the shortest run of >= 100 words)."""
    ps = parsed(f); best = None
    for i in range(len(ps)):
        w = c = 0; j = i
        while j < len(ps) and w < 100:
            w += int(ps[j]["words"]); c += int(ps[j]["passives"]); j += 1
        if w >= 100 and (best is None or c > best):
            best = c
    return best if best is not None else sum(int(r["passives"]) for r in ps)

def nr(v, p):
    v = sorted(v); return v[max(1, -(-int(p * len(v) * 1000) // 1000)) - 1] if v else None

feats = {
    "passive: file count": lambda f: sum(int(r["passives"]) for r in parsed(f)),
    "passive: per 100 words": lambda f: 100 * sum(int(r["passives"]) for r in parsed(f)) / sum(int(r["words"]) for r in parsed(f)),
    "passive: share of sentences with one": lambda f: sum(int(r["passives"]) > 0 for r in parsed(f)) / len(parsed(f)),
    "passive: worst sentence's count (max)": lambda f: max(int(r["passives"]) for r in parsed(f)),
    "passive: worst 100-word window's count": win_passives,
    "MDD: pooled (whole file)": lambda f: sum(int(r["dd_total"]) for r in parsed(f)) / max(1, sum(int(r["dd_deps"]) for r in parsed(f))),
    "MDD: worst sentence (max)": lambda f: max((m for m in map(mdd, parsed(f)) if m is not None), default=None),
    "MDD: p90 of sentences": lambda f: nr([m for m in map(mdd, parsed(f)) if m is not None], 0.9),
    "tree depth: mean": lambda f: sum(int(r["depth"]) for r in parsed(f)) / len(parsed(f)),
    "tree depth: worst sentence (max)": lambda f: max(int(r["depth"]) for r in parsed(f)),
    "clauses: per sentence (mean)": lambda f: sum(int(r["clauses"]) for r in parsed(f)) / len(parsed(f)),
    "clauses: worst sentence (max)": lambda f: max(int(r["clauses"]) for r in parsed(f)),
    "center-embedding: worst (max, none = 0)": lambda f: max((int(r["ce"]) for r in parsed(f) if r["ce"] != ""), default=0),
    "baseline: words": lambda f: sum(int(r["words"]) for r in sents(f)),
    "baseline: sentences": lambda f: len(sents(f)),
}

def boot(x):
    n = len(x); out = []
    for _ in range(B):
        idx = [random.randrange(n) for _ in range(n)]
        out.append(S.spearman([x[i] for i in idx], [y[i] for i in idx])[0])
    out.sort()
    return out[int(0.025 * B)], out[int(0.975 * B) - 1]

o = open("out/passive.md", "w")
allp = [r for f in files for r in parsed(f)]
tl = sum(1 for f in files for r in sents(f) if r["parsed"] != "1")
dist = Counter(min(int(r["passives"]), 3) for r in allp)
o.write(f"Parsed CLEAR subset: {len(files)} excerpts parsed completely (of {len(rows)} started; random sample of 300, seed 20261208), "
        f"{len(allp)} parsed sentences, {tl} not parsed (too long for the model).\n\n")
o.write("Passive constructions per parsed sentence: " + ", ".join(f"{'≥3' if k == 3 else k}: {dist[k]} ({100 * dist[k] / len(allp):.1f} %)" for k in range(4)) + ".\n\n")
mx = Counter(feats["passive: worst sentence's count (max)"](f) for f in files)
o.write("Worst sentence's passive count per excerpt: " + ", ".join(f"{k}: {mx[k]}" for k in sorted(mx)) + ".\n\n")
o.write(f"| aggregate | ρ with difficulty (−BT_easiness) [95 % CI, {B} resamples] | ρ with excerpt words |\n|---|---|---:|\n")
words = [feats["baseline: words"](f) for f in files]
for name, fn in feats.items():
    x = [fn(f) for f in files]
    rho, n = S.spearman(x, y)
    lo, hi = boot(x)
    o.write(f"| {name} | {rho:.3f} [{lo:.3f}, {hi:.3f}] (n {n}) | {S.spearman(x, words)[0]:.3f} |\n")
pairs = [("passive: share of sentences with one", "passive: worst sentence's count (max)"),
         ("passive: file count", "passive: worst sentence's count (max)"),
         ("passive: per 100 words", "passive: worst sentence's count (max)"),
         ("passive: share of sentences with one", "passive: file count"),
         ("MDD: pooled (whole file)", "MDD: worst sentence (max)"),
         ("tree depth: mean", "tree depth: worst sentence (max)"),
         ("clauses: per sentence (mean)", "clauses: worst sentence (max)")]
o.write(f"\nPaired differences of ρ (row minus column), 95 % percentile bootstrap over excerpts, {B} resamples:\n\n| a | b | Δρ | 95 % CI |\n|---|---|---:|---|\n")
for a_, b_ in pairs:
    xa = [feats[a_](f) for f in files]; xb = [feats[b_](f) for f in files]
    d = S.spearman(xa, y)[0] - S.spearman(xb, y)[0]; n = len(files); ds = []
    for _ in range(B):
        idx = [random.randrange(n) for _ in range(n)]
        yy = [y[i] for i in idx]
        ds.append(S.spearman([xa[i] for i in idx], yy)[0] - S.spearman([xb[i] for i in idx], yy)[0])
    ds.sort()
    o.write(f"| {a_} | {b_} | {d:+.3f} | [{ds[int(0.025 * B)]:+.3f}, {ds[int(0.975 * B) - 1]:+.3f}] |\n")
o.close()
print(open("out/passive.md").read())
