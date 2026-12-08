#!/usr/bin/env python3
"""Where the worst sentence and the worst 100-word window lie, on the repo corpus (stdlib only).

Reads out/sent-repo.csv; writes out/windows-loc.md: per metric, how often the worst sentence
(>= 8 words) is the file's longest sentence, how often the worst sliding window (from each sentence
the shortest run of >= 100 words, as src/lib.rs `sliding`) contains the longest sentence, and the
worst sentence vs worst window of the longest files.
"""
import importlib.util, os
here = os.path.dirname(__file__)
s = importlib.util.spec_from_file_location("sentences", os.path.join(here, "sentences.py"))
T = importlib.util.module_from_spec(s); s.loader.exec_module(T)


def score(m, w, syl, cx, n, nom=0, nomw=1):
    if m == "nom":
        return nom / nomw
    asl, spw = w / n, syl / w
    return {"fkgl": 0.39 * asl + 11.8 * spw - 15.59,
            "fre": -(206.835 - 1.015 * asl - 84.6 * spw),
            "fog": 0.4 * (asl + 100 * cx / w)}[m]


def windows(sents):
    """(start, end_exclusive) of each sliding window; whole text when no run reaches 100 words."""
    out = []
    for i in range(len(sents)):
        w, j = 0, i
        while j < len(sents) and w < 100:
            w += int(sents[j]["words"]); j += 1
        if w >= 100:
            out.append((i, j))
    return out or [(0, len(sents))]


def pooled(m, run):
    w = sum(int(x["words"]) for x in run)
    return score(m, w, sum(int(x["syllables"]) for x in run), sum(int(x["complex"]) for x in run), len(run),
                 sum(int(x["nom"]) for x in run), max(1, sum(int(x["nomw"]) for x in run)))


def main():
    by = T.load("repo")
    o = open("out/windows-loc.md", "w")
    o.write("| metric | files | worst sentence (≥8 w) is the longest | worst window contains the longest | worst window = whole file (<100 w or 1 window) | worst sentence (≥8 w) is an audit's `Severity:` paragraph | worst window contains one |\n|---|---:|---:|---:|---:|---:|---:|\n")
    detail = []
    for m in ("fkgl", "fog", "fre", "nom"):
        n = a = b = c = d = e = 0
        for f, ss in sorted(by.items()):
            ss = [x for x in ss if int(x["words"]) > 0]
            if not ss:
                continue
            n += 1
            longest = max(range(len(ss)), key=lambda i: (int(ss[i]["words"]), -i))
            _, ws = T.worst(ss, m, lambda x: int(x["words"]) >= 8)
            a += ws is not None and ws is ss[longest]
            wins = windows(ss)
            best = max(wins, key=lambda r: (pooled(m, ss[r[0]:r[1]]), -r[0]))
            b += best[0] <= longest < best[1]
            c += len(wins) == 1
            d += ws is not None and "Severity:" in ws["text"]
            e += any("Severity:" in x["text"] for x in ss[best[0]:best[1]])
            if m == "fkgl" and len(ss) >= 100:
                bw = pooled(m, ss[best[0]:best[1]])
                detail.append(f"| {f.split('d001-corpus/')[-1]} | {len(ss)} | {T.hard(ws, m):.1f} at {ws['line']}:{ws['col']} ({ws['words']} w) | {bw:.1f} at {ss[best[0]]['line']}:{ss[best[0]]['col']} ({best[1]-best[0]} sentences, {sum(int(x['words']) for x in ss[best[0]:best[1]])} w) |")
        o.write(f"| {m} | {n} | {a} | {b} | {c} | {d} | {e} |\n")
    o.write("\nFKGL in files of ≥100 sentences:\n\n| file | sentences | worst sentence | worst sliding window |\n|---|---:|---|---|\n" + "\n".join(detail) + "\n")
    o.close()
    print(open("out/windows-loc.md").read())




def metadata_influence():
    """In the files with an audit `Severity:` paragraph: the worst value with and without it."""
    by = T.load("repo")
    o = open("out/windows-loc.md", "a")
    o.write("\nInfluence of the audits' `Severity:` metadata paragraph: worst value with it minus without it, over the files that have one (median, max; and files where it changes at all).\n\n"
            "| metric | files | worst sentence (≥8 w): median Δ, max Δ, files changed | worst sliding window: median Δ, max Δ, files changed |\n|---|---:|---|---|\n")
    for m in ("fkgl", "fog", "fre", "nom"):
        ds, dw = [], []
        for f, ss in sorted(by.items()):
            ss = [x for x in ss if int(x["words"]) > 0]
            if not any("Severity:" in x["text"] for x in ss):
                continue
            rest = [x for x in ss if "Severity:" not in x["text"]]
            def w_s(z):
                v, _ = T.worst(z, m, lambda x: int(x["words"]) >= 8); return v
            def w_w(z):
                return max(pooled(m, z[a:b]) for a, b in windows(z))
            ds.append(w_s(ss) - w_s(rest)); dw.append(w_w(ss) - w_w(rest))
        med = lambda v: sorted(v)[(len(v) - 1) // 2]
        o.write(f"| {m} | {len(ds)} | {med(ds):.3f}, {max(ds):.3f}, {sum(abs(x) > 1e-9 for x in ds)} | {med(dw):.3f}, {max(dw):.3f}, {sum(abs(x) > 1e-9 for x in dw)} |\n")
    o.close()


if __name__ == "__main__":
    main()
    metadata_influence()
    print(open("out/windows-loc.md").read())
