#!/usr/bin/env python3
"""The coverage passage of delta 001 on the repo corpus (stdlib only): writes out/coverage.md.

The measured sliding windows (src/lib.rs `sliding`, scripts/windows_loc.py `windows`) stop at
100 words, so the sentences after the last window's end lie in none. Delta 001 adds one passage
ending with the file's last sentence where no window does: the shortest run ending with it that
holds >= 100 words (it starts where the last window starts). Per file: the trailing sentences in
no window, and each metric's worst window value without and with that passage.
"""
import importlib.util, os
here = os.path.dirname(__file__)
def load(name):
    s = importlib.util.spec_from_file_location(name, os.path.join(here, name + ".py"))
    m = importlib.util.module_from_spec(s); s.loader.exec_module(m); return m
T = load("sentences"); W = load("windows_loc")


def coverage(ss, wins):
    """The run ending with the last sentence that holds >= 100 words, if no window ends there."""
    if len(wins) == 1 and sum(int(x["words"]) for x in ss) < 100:
        return None                      # under 100 words: one window, the whole file
    if any(b == len(ss) for _, b in wins):
        return None
    w, a = 0, len(ss)
    while a > 0 and w < 100:
        a -= 1; w += int(ss[a]["words"])
    return (a, len(ss))


def main():
    by = T.load("repo")
    rows, changed = [], []
    files = 0
    for f, ss in sorted(by.items()):
        ss = [x for x in ss if int(x["words"]) > 0]
        if not ss:
            continue
        files += 1
        wins = W.windows(ss)
        end = max(b for _, b in wins)
        if end < len(ss):
            rows.append(f"| {f.split('d001-corpus/')[-1]} | {len(ss) - end} | {sum(int(x['words']) for x in ss[end:])} |")
        cov = coverage(ss, wins)
        if cov is None:
            continue
        for m in ("fre", "fkgl", "fog", "nom"):
            before = max(W.pooled(m, ss[a:b]) for a, b in wins)
            after = max(before, W.pooled(m, ss[cov[0]:cov[1]]))
            if after != before:
                shown = (lambda h: -h) if m == "fre" else (lambda h: h)
                changed.append(f"| {f.split('d001-corpus/')[-1]} | {m} | {shown(before):.2f} | {shown(after):.2f} |")
    o = open("out/coverage.md", "w")
    o.write(f"Files: {files}; with trailing sentences in no sliding window: {len(rows)}.\n\n"
            "| file | trailing sentences in no window | their words |\n|---|---:|---:|\n" + "\n".join(rows) + "\n\n"
            f"Worst window value changed by the coverage passage (FRE shown as its own value, lower = harder): {len(changed)}.\n\n"
            "| file | metric | worst without | worst with |\n|---|---|---:|---:|\n" + "\n".join(changed) + "\n")
    o.close()
    print(open("out/coverage.md").read())


if __name__ == "__main__":
    main()
