#!/usr/bin/env python3
"""Per-sentence analyses for the d001 aggregate experiment (stdlib only).

Reads out/sent-{repo,os,clear}.csv (from the `sentences` binary), out/os-budget.csv and
data/clear_labels.csv; writes out/sentences.md: the floor sweep of the worst value, how far a
sentence's score is its length, and how often p90 equals the worst value.
"""
import csv, math, operator, statistics as st
from collections import defaultdict
import importlib.util, os

spec = importlib.util.spec_from_file_location("stats", os.path.join(os.path.dirname(__file__), "stats.py"))
S = importlib.util.module_from_spec(spec); spec.loader.exec_module(S)
OUT = "out"


def load(name):
    by = defaultdict(list)
    for r in csv.DictReader(open(f"{OUT}/sent-{name}.csv")):
        by[r["file"]].append(r)
    return by


def hard(r, m):
    """Oriented per-sentence value (higher = harder)."""
    if m == "nom":
        return int(r["nom"]) / int(r["nomw"])
    v = float(r[m])
    return -v if m == "fre" else v


def worst(sents, m, keep):
    c = [s for s in sents if keep(s)]
    if not c:
        return None, None
    best = c[0]
    for s in c[1:]:
        if hard(s, m) > hard(best, m):
            best = s
    return hard(best, m), best


FLOORS = [("none", lambda s: True)] + [(f"≥{k}", (lambda k: lambda s: int(s["words"]) >= k)(k)) for k in (2, 4, 6, 8, 10, 12, 15)] + [
    ("terminated", lambda s: s["terminated"] == "1"), ("≥8 & terminated", lambda s: int(s["words"]) >= 8 and s["terminated"] == "1")]


def truncate(sents, budget):
    out, n = [], 0
    for s in sents:
        if n >= budget:
            break
        out.append(s)
        n += int(s["words"])
    return out


def main():
    repo, osd, clear = load("repo"), load("os"), load("clear")
    lab = {r["id"]: -float(r["bt_easiness"]) for r in csv.DictReader(open("data/clear_labels.csv"))}
    budget = {p: int(n) for p, n in (l.strip().rsplit(",", 1) for l in open(f"{OUT}/os-budget.csv"))}
    os_eq = {f: truncate(s, budget[f]) for f, s in osd.items()}
    triples = defaultdict(dict)
    for f in os_eq:
        triples[f.split("/")[-1]][f.split("/")[-2]] = f
    cfiles = sorted(clear)
    o = open(f"{OUT}/sentences.md", "w")
    o.write("## Floor sweep of the worst value (max over candidate sentences)\n\n")
    o.write("CLEAR: Spearman ρ of the worst value (oriented: higher = harder) with −BT_easiness, n = files with a candidate. OneStop eq-words: pairwise ordering accuracy of the three levels at equal word budgets (ties 0.5). Repo (56 files of ecabef0): files whose worst lies on a sentence of ≤ 3 words; on an audit's `Severity:` metadata paragraph; with no candidate.\n\n")
    for m in ("fre", "fkgl", "fog", "nom"):
        o.write(f"\n### {m}\n\n| candidates | ρ CLEAR (n) | OS acc eq-words | repo worst ≤3 words | repo worst on metadata | repo no candidate | sentences dropped CLEAR | dropped repo |\n|---|---:|---:|---:|---:|---:|---:|---:|\n")
        for name, keep in FLOORS:
            x = [worst(clear[f], m, keep)[0] for f in cfiles]
            rho, n = S.spearman(x, [lab[f.split("/")[-1][:-4]] for f in cfiles])
            hit = tot = 0.0
            for d in triples.values():
                v = {lv: worst(os_eq[p], m, keep)[0] for lv, p in d.items()}
                for lo, hi in (("ele", "int"), ("int", "adv"), ("ele", "adv")):
                    if v[lo] is None or v[hi] is None:
                        continue
                    tot += 1
                    hit += 1 if v[hi] > v[lo] else 0.5 if v[hi] == v[lo] else 0
            short = meta = none = 0
            for f, s in repo.items():
                val, b = worst(s, m, keep)
                if b is None:
                    none += 1
                    continue
                short += int(b["words"]) <= 3
                meta += "Severity:" in b["text"]
            dc = sum(not keep(s) for ss in clear.values() for s in ss) / sum(len(ss) for ss in clear.values())
            dr = sum(not keep(s) for ss in repo.values() for s in ss) / sum(len(ss) for ss in repo.values())
            o.write(f"| {name} | {rho:.3f} ({n}) | {hit / tot:.3f} | {short} | {meta} | {none} | {dc:.1%} | {dr:.1%} |\n")
    # how much of a sentence's score is its length
    o.write("\n## A sentence's score and its length\n\n| corpus | metric | ρ(score, words) over sentences ≥ 8 words | files whose worst (≥ 8 words) is also the longest sentence |\n|---|---|---:|---:|\n")
    for cname, data in (("repo", repo), ("OneStop", osd), ("CLEAR", clear)):
        allc = [s for ss in data.values() for s in ss if int(s["words"]) >= 8]
        for m in ("fkgl", "fog", "fre"):
            rho, _ = S.spearman([hard(s, m) for s in allc], [int(s["words"]) for s in allc])
            same = tot = 0
            for ss in data.values():
                _, b = worst(ss, m, lambda s: int(s["words"]) >= 8)
                if b is None:
                    continue
                tot += 1
                longest = max(int(s["words"]) for s in ss)
                same += int(b["words"]) == longest
            o.write(f"| {cname} | {m} | {rho:.3f} | {same}/{tot} ({same / tot:.0%}) |\n")
    # p90 = max
    o.write("\n## Files where the nearest-rank p90 equals the worst value (FKGL, sentences ≥ 8 words)\n\n| corpus | files | ≤ 9 candidates | p90 = worst |\n|---|---:|---:|---:|\n")
    for cname, data in (("repo", repo), ("OneStop", osd), ("CLEAR", clear)):
        few = eq = tot = 0
        for ss in data.values():
            v = sorted(float(s["fkgl"]) for s in ss if int(s["words"]) >= 8)
            if not v:
                continue
            tot += 1
            few += len(v) <= 9
            eq += S_rank(v, 0.9) == v[-1]
        o.write(f"| {cname} | {tot} | {few} | {eq} |\n")
    o.close()
    print("wrote out/sentences.md")


def S_rank(v, p):
    return v[max(1, math.ceil(p * len(v))) - 1]


if __name__ == "__main__":
    main()
