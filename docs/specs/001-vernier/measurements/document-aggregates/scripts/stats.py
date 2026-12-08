#!/usr/bin/env python3
"""Statistics for the d001 aggregate experiment (stdlib only).

Reads out/{clear,os,os-eq,repo}.csv (from the `d001-agg` binary) and data/clear_labels.csv;
writes out/stats-full.md (every feature) and out/stats-key.md (key features with bootstrap CIs).
Hardness orientation: every feature is oriented so that higher = harder (FRE features negated).
"""
import csv, math, random, statistics as st, operator, sys
from collections import defaultdict

random.seed(20261208)
OUT = "out"
B = int(sys.argv[1]) if len(sys.argv) > 1 else 1000


def load(name):
    rows = list(csv.DictReader(open(f"{OUT}/{name}.csv")))
    by = defaultdict(dict)
    for r in rows:
        by[r["half"]][r["file"]] = r
    return by


def num(r, k):
    v = r.get(k, "")
    if v == "":
        return None
    x = float(v)
    return -x if k.startswith("fre.") else x


def ranks(x):
    idx = sorted(range(len(x)), key=lambda i: x[i])
    r = [0.0] * len(x)
    i = 0
    while i < len(idx):
        j = i
        while j + 1 < len(idx) and x[idx[j + 1]] == x[idx[i]]:
            j += 1
        for k in range(i, j + 1):
            r[idx[k]] = (i + j) / 2 + 1
        i = j + 1
    return r


def pearson(x, y):
    n = len(x)
    mx, my = sum(x) / n, sum(y) / n
    dx = [a - mx for a in x]
    dy = [b - my for b in y]
    sxy = sum(map(operator.mul, dx, dy))
    sxx = sum(map(operator.mul, dx, dx))
    syy = sum(map(operator.mul, dy, dy))
    return sxy / math.sqrt(sxx * syy) if sxx > 0 and syy > 0 else float("nan")


def spearman(x, y):
    pairs = [(a, b) for a, b in zip(x, y) if a is not None and b is not None]
    if len(pairs) < 5:
        return float("nan"), len(pairs)
    a, b = zip(*pairs)
    return pearson(ranks(list(a)), ranks(list(b))), len(pairs)


def sb(r):
    return 2 * r / (1 + r) if r == r and r > -1 else float("nan")


def split_half(by, feat):
    files = [f for f in by["odd"] if f in by["even"]]
    o = [num(by["odd"][f], feat) for f in files]
    e = [num(by["even"][f], feat) for f in files]
    r, n = spearman(o, e)
    return sb(r), n


def clear_target(by):
    lab = {r["id"]: r for r in csv.DictReader(open("data/clear_labels.csv"))}
    files = sorted(by["all"])
    diff = [-float(lab[f.split("/")[-1][:-4]]["bt_easiness"]) for f in files]
    cat = [lab[f.split("/")[-1][:-4]]["category"] for f in files]
    return files, diff, cat


def os_triples(by):
    t = defaultdict(dict)
    for f in by["all"]:
        lv, name = f.split("/")[-2], f.split("/")[-1]
        t[name][lv] = f
    return [d for d in t.values() if len(d) == 3]


def os_acc(by, triples, feat, sample=None):
    sample = sample if sample is not None else range(len(triples))
    hit = tot = 0.0
    for i in sample:
        d = triples[i]
        v = {lv: num(by["all"][d[lv]], feat) for lv in d}
        for lo, hi in (("ele", "int"), ("int", "adv"), ("ele", "adv")):
            if v[lo] is None or v[hi] is None:
                continue
            tot += 1
            hit += 1 if v[hi] > v[lo] else 0.5 if v[hi] == v[lo] else 0
    return hit / tot if tot else float("nan")


def fmt(x, d=3):
    return "–" if x is None or x != x else f"{x:.{d}f}"


def main():
    clear, osb, oseq, repo = load("clear"), load("os"), load("os-eq"), load("repo")
    feats = [k for k in next(iter(clear["all"].values())).keys() if k not in ("file", "half")]
    files, diff, cat = clear_target(clear)
    triples = os_triples(osb)
    triples_eq = os_triples(oseq)
    rfiles = sorted(repo["all"])
    res = {}
    for f in feats:
        x = [num(clear["all"][p], f) for p in files]
        rho, n = spearman(x, diff)
        lit = [i for i, c in enumerate(cat) if c == "Lit"]
        inf = [i for i, c in enumerate(cat) if c == "Info"]
        rho_lit, _ = spearman([x[i] for i in lit], [diff[i] for i in lit])
        rho_inf, _ = spearman([x[i] for i in inf], [diff[i] for i in inf])
        len_c, _ = spearman(x, [num(clear["all"][p], "n_sent") for p in files])
        len_r, _ = spearman([num(repo["all"][p], f) for p in rfiles], [num(repo["all"][p], "n_sent") for p in rfiles])
        res[f] = dict(clear=rho, n=n, lit=rho_lit, info=rho_inf, os=os_acc(osb, triples, f), oseq=os_acc(oseq, triples_eq, f),
                      rel_clear=split_half(clear, f)[0], rel_os=split_half(osb, f)[0], rel_repo=split_half(repo, f)[0],
                      len_clear=len_c, len_repo=len_r)
    with open(f"{OUT}/stats-full.md", "w") as o:
        o.write("| feature | ρ CLEAR (n) | ρ Lit | ρ Info | OS acc | OS acc eq-words | split-half CLEAR | split-half OS | split-half repo | ρ with n_sent CLEAR | ρ with n_sent repo |\n")
        o.write("|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|\n")
        for f in feats:
            r = res[f]
            o.write(f"| {f} | {fmt(r['clear'])} ({r['n']}) | {fmt(r['lit'])} | {fmt(r['info'])} | {fmt(r['os'])} | {fmt(r['oseq'])} | "
                    f"{fmt(r['rel_clear'])} | {fmt(r['rel_os'])} | {fmt(r['rel_repo'])} | {fmt(r['len_clear'])} | {fmt(r['len_repo'])} |\n")
    # bootstrap CIs for the key features
    key = []
    for m in ("fkgl", "fre", "fog", "len", "nom"):
        key += [f"{m}.whole", f"{m}.s.f8.mean", f"{m}.s.f8.q50", f"{m}.s.f8.q75", f"{m}.s.f8.q90", f"{m}.s.f8.max",
                f"{m}.s.f0.max", f"{m}.s.f4.max", f"{m}.s.ft.max", f"{m}.p.f0.max", f"{m}.p.f0.q90", f"{m}.w.f0.max", f"{m}.w.f0.q90", f"{m}.ws.f0.max"]
    n = len(files)
    dr = ranks(diff)
    xr = {}
    for f in key:
        x = [num(clear["all"][p], f) for p in files]
        assert all(v is not None for v in x), f
        xr[f] = ranks(x)
    boots = defaultdict(list)
    for _ in range(B):
        s = [random.randrange(n) for _ in range(n)]
        d = [dr[i] for i in s]
        for f in key:
            boots[f].append(pearson([xr[f][i] for i in s], d))
    osboot = defaultdict(list)
    osboot_eq = defaultdict(list)
    for _ in range(B):
        s = [random.randrange(len(triples)) for _ in range(len(triples))]
        for f in key:
            osboot[f].append(os_acc(osb, triples, f, s))
            osboot_eq[f].append(os_acc(oseq, triples_eq, f, s))

    def ci(v):
        v = sorted(v)
        return v[int(0.025 * len(v))], v[int(0.975 * len(v)) - 1]

    with open(f"{OUT}/stats-key.md", "w") as o:
        o.write(f"Bootstrap: {B} resamples (CLEAR: excerpts; OneStop: aligned titles). Δ = paired difference to the metric's `s.f8.max` (worst sentence of ≥ 8 words), 95 % CI.\n\n")
        for m in ("fkgl", "fre", "fog", "len", "nom"):
            o.write(f"\n#### {m}\n\n| feature | ρ CLEAR [95 % CI] | Δρ vs s.f8.max [CI] | OS acc [CI] | OS acc eq-words [CI] | Δacc eq vs s.f8.max [CI] | split-half CLEAR / OS / repo | ρ n_sent repo |\n|---|---|---|---|---|---|---|---:|\n")
            ref = f"{m}.s.f8.max"
            for f in [k for k in key if k.startswith(m + ".")]:
                r = res[f]
                c = ci(boots[f])
                dd = ci([a - b for a, b in zip(boots[f], boots[ref])])
                oc, oe = ci(osboot[f]), ci(osboot_eq[f])
                de = ci([a - b for a, b in zip(osboot_eq[f], osboot_eq[ref])])
                o.write(f"| {f} | {fmt(r['clear'])} [{fmt(c[0])}, {fmt(c[1])}] | [{fmt(dd[0])}, {fmt(dd[1])}] | {fmt(r['os'])} [{fmt(oc[0])}, {fmt(oc[1])}] | "
                        f"{fmt(r['oseq'])} [{fmt(oe[0])}, {fmt(oe[1])}] | [{fmt(de[0])}, {fmt(de[1])}] | {fmt(r['rel_clear'],2)} / {fmt(r['rel_os'],2)} / {fmt(r['rel_repo'],2)} | {fmt(r['len_repo'],2)} |\n")
        # baselines
        o.write("\n#### baselines\n\n| feature | ρ CLEAR | OS acc | OS acc eq-words |\n|---|---:|---:|---:|\n")
        for f in ("n_sent", "n_words"):
            o.write(f"| {f} | {fmt(res[f]['clear'])} | {fmt(res[f]['os'])} | {fmt(res[f]['oseq'])} |\n")
    print("wrote out/stats-full.md, out/stats-key.md")


if __name__ == "__main__":
    main()
