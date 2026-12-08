#!/usr/bin/env python3
"""Shape of the sliding 100-word windows per corpus (stdlib only): writes out/window-shape.md.

Per corpus: files, files under 100 words (one window = the whole text), median windows per file,
files with at most 9 windows or 9 candidate sentences of >= 8 words (nearest-rank p90 = maximum),
median sentences and words per window.
"""
import importlib.util, os, statistics as st
here = os.path.dirname(__file__)
def load(name):
    s = importlib.util.spec_from_file_location(name, os.path.join(here, name + ".py"))
    m = importlib.util.module_from_spec(s); s.loader.exec_module(m); return m
T = load("sentences"); W = load("windows_loc")

o = open("out/window-shape.md", "w")
o.write("| corpus | files | under 100 words | median windows per file | files with ≤ 9 windows (p90 = max) | files with ≤ 9 sentences of ≥ 8 words | median sentences per window | median words per window |\n|---|---:|---:|---:|---:|---:|---:|---:|\n")
for c in ("repo", "os", "clear"):
    by = T.load(c)
    nf = under = le9w = le9s = 0; nwin = []; sper = []; wper = []
    for f, ss in by.items():
        ss = [x for x in ss if int(x["words"]) > 0]
        if not ss: continue
        nf += 1
        tot = sum(int(x["words"]) for x in ss)
        under += tot < 100
        wins = W.windows(ss)
        nwin.append(len(wins)); le9w += len(wins) <= 9
        le9s += sum(int(x["words"]) >= 8 for x in ss) <= 9
        for a, b in wins:
            sper.append(b - a); wper.append(sum(int(x["words"]) for x in ss[a:b]))
    o.write(f"| {c} | {nf} | {under} | {st.median(nwin):g} | {le9w} | {le9s} | {st.median(sper):g} | {st.median(wper):g} |\n")
o.close(); print(open("out/window-shape.md").read())

# Run-level worst over all files of the repo corpus (the fold of per-file worsts; ties keep the first file).
by = T.load("repo")
o = open("out/window-shape.md", "a")
o.write("\nRun-level worst over the repo corpus (56 files; FRE shown as its own value, lower = harder):\n\n"
        "| metric | worst sentence (≥ 8 words) | worst sliding window |\n|---|---|---|\n")
for m in ("fkgl", "fog", "fre", "nom", "len"):
    bs = bw = None
    for f, ss in sorted(by.items()):
        ss = [x for x in ss if int(x["words"]) > 0]
        if not ss: continue
        rel = f.split("d001-corpus/")[-1]
        if m == "len":
            s = max(ss, key=lambda x: int(x["words"]))
            v = int(s["words"])
            if bs is None or v > bs[0]: bs = (v, f"{rel}:{s['line']}:{s['col']} ({s['words']} w)")
            continue
        v, s = T.worst(ss, m, lambda x: int(x["words"]) >= 8)
        if s is not None and (bs is None or T.hard(s, m) > bs[0]):
            bs = (T.hard(s, m), f"{rel}:{s['line']}:{s['col']} ({s['words']} w)", s)
        for a, b in W.windows(ss):
            h = W.pooled(m, ss[a:b])
            if bw is None or h > bw[0]:
                bw = (h, f"{rel}:{ss[a]['line']}:{ss[a]['col']} ({b - a} sentences, {sum(int(x['words']) for x in ss[a:b])} w)")
    shown = lambda h: -h if m == "fre" else h
    cs = f"{bs[0]}" if m == "len" else f"{shown(bs[0]):.3f}"
    cw = "–" if bw is None else f"{shown(bw[0]):.3f} at {bw[1]}"
    o.write(f"| {m} | {cs} at {bs[1]} | {cw} |\n")
o.close(); print(open("out/window-shape.md").read())

# Medians over the repo's files: whole-file value, worst sentence (>= 8 words), worst sliding window.
import statistics as st2
o = open("out/window-shape.md", "a")
o.write("\nMedians over the repo corpus's files (FRE: lower = harder; files without a candidate left out):\n\n"
        "| metric | whole file | worst sentence (≥ 8 words) | worst sliding window |\n|---|---:|---:|---:|\n")
for m in ("fkgl", "fog", "fre", "nom"):
    wh, se, wi = [], [], []
    for f, ss in sorted(by.items()):
        ss = [x for x in ss if int(x["words"]) > 0]
        if not ss: continue
        wh.append(W.pooled(m, ss))
        v, s = T.worst(ss, m, lambda x: int(x["words"]) >= 8)
        if s is not None: se.append(v)
        wi.append(max(W.pooled(m, ss[a:b]) for a, b in W.windows(ss)))
    sh = (lambda h: -h) if m == "fre" else (lambda h: h)
    lo = lambda v: sorted(v)[(len(v) - 1) // 2]  # lower median, as document-worst-case.md
    o.write(f"| {m} | {lo([sh(v) for v in wh]):.3f} | {lo([sh(v) for v in se]):.3f} | {lo([sh(v) for v in wi]):.3f} |\n")
o.close(); print(open("out/window-shape.md").read())
