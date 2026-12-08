#!/usr/bin/env python3
"""Paired bootstrap of the worst value's validity between word floors (CLEAR ρ, OneStop eq-words
accuracy); writes out/floor-ci.md. Stdlib only; reuses stats.py and sentences.py."""
import csv, random, importlib.util, os
from collections import defaultdict

here = os.path.dirname(__file__)
def mod(n):
    s = importlib.util.spec_from_file_location(n, os.path.join(here, n + ".py")); m = importlib.util.module_from_spec(s); s.loader.exec_module(m); return m
S, T = mod("stats"), mod("sentences")
random.seed(20261208)
B = int(os.environ.get("BOOT", "1000"))

clear, osd = T.load("clear"), T.load("os")
lab = {r["id"]: -float(r["bt_easiness"]) for r in csv.DictReader(open("data/clear_labels.csv"))}
budget = {p: int(n) for p, n in (l.strip().rsplit(",", 1) for l in open("out/os-budget.csv"))}
os_eq = {f: T.truncate(s, budget[f]) for f, s in osd.items()}
triples = defaultdict(dict)
for f in os_eq:
    triples[f.split("/")[-1]][f.split("/")[-2]] = f
triples = list(triples.values())
cfiles = sorted(clear)
y = [lab[f.split("/")[-1][:-4]] for f in cfiles]
floors = (4, 8, 10, 12)
o = open("out/floor-ci.md", "w")
o.write(f"Paired bootstrap ({B} resamples), Δ to the floor ≥ 8; files without a candidate are dropped pairwise.\n\n| metric | floor | ρ CLEAR | Δρ vs ≥8 [95 % CI] | OS acc eq | Δacc vs ≥8 [95 % CI] |\n|---|---|---:|---|---:|---|\n")
for m in ("fre", "fkgl", "fog", "nom"):
    xs = {k: [T.worst(clear[f], m, lambda s, k=k: int(s["words"]) >= k)[0] for f in cfiles] for k in floors}
    keep = [i for i in range(len(cfiles)) if all(xs[k][i] is not None for k in floors)]
    yr = S.ranks([y[i] for i in keep])
    xr = {k: S.ranks([xs[k][i] for i in keep]) for k in floors}
    osv = {k: [{lv: T.worst(os_eq[p], m, lambda s, k=k: int(s["words"]) >= k)[0] for lv, p in d.items()} for d in triples] for k in floors}
    def acc(k, sample):
        hit = tot = 0.0
        for i in sample:
            v = osv[k][i]
            for lo, hi in (("ele", "int"), ("int", "adv"), ("ele", "adv")):
                if v[lo] is None or v[hi] is None: continue
                tot += 1; hit += 1 if v[hi] > v[lo] else 0.5 if v[hi] == v[lo] else 0
        return hit / tot
    bc, bo = defaultdict(list), defaultdict(list)
    n = len(keep)
    for _ in range(B):
        s = [random.randrange(n) for _ in range(n)]
        yy = [yr[i] for i in s]
        for k in floors:
            bc[k].append(S.pearson([xr[k][i] for i in s], yy))
        t = [random.randrange(len(triples)) for _ in triples]
        for k in floors:
            bo[k].append(acc(k, t))
    ci = lambda v: (sorted(v)[int(0.025 * len(v))], sorted(v)[int(0.975 * len(v)) - 1])
    for k in floors:
        dc = ci([a - b for a, b in zip(bc[k], bc[8])]); do = ci([a - b for a, b in zip(bo[k], bo[8])])
        o.write(f"| {m} | ≥{k} | {S.pearson(xr[k], yr):.3f} | [{dc[0]:+.3f}, {dc[1]:+.3f}] | {acc(k, range(len(triples))):.3f} | [{do[0]:+.3f}, {do[1]:+.3f}] |\n")
o.close()
print("wrote out/floor-ci.md")
