#!/usr/bin/env python3
"""Fetch-free data preparation for the d001 aggregate experiment (stdlib only).

Inputs (downloaded by run.sh into data/):
  data/OneStopEnglishCorpus-master/  (unzipped GitHub archive, CC BY-SA 4.0)
  data/clear.xlsx                     (CLEAR corpus, CC BY-NC-SA 4.0)
Outputs:
  data/os/{ele,int,adv}/<title>.txt   one plain-text file per article and level, a blank line between
                                      the corpus's lines (each line is one paragraph); level headers dropped
  data/clear/<id>.txt                 one plain-text file per excerpt, paragraphs as in the excerpt
  data/clear_labels.csv               id, bt_easiness, bt_se, category, the corpus's FRE/FKGL, paragraph and sentence counts
"""
import csv, os, re, sys, zipfile
import xml.etree.ElementTree as ET

D = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "data")
LEVELS = {"ele": "Ele-Txt", "int": "Int-Txt", "adv": "Adv-Txt"}
HEADERS = {"elementary", "intermediate", "advanced", "intermediate:", "elementary:", "advanced:"}


def onestop():
    base = os.path.join(D, "OneStopEnglishCorpus-master", "Texts-SeparatedByReadingLevel")
    titles = None
    for lv, folder in LEVELS.items():
        names = {f[: -len(f"-{lv}.txt")] for f in os.listdir(os.path.join(base, folder)) if f.endswith(f"-{lv}.txt")}
        titles = names if titles is None else titles & names
    for lv, folder in LEVELS.items():
        out = os.path.join(D, "os", lv)
        os.makedirs(out, exist_ok=True)
        for t in sorted(titles):
            raw = open(os.path.join(base, folder, f"{t}-{lv}.txt"), encoding="utf-8", errors="replace").read()
            raw = raw.replace("\ufeff", "")
            paras = [l.strip() for l in raw.splitlines()]
            paras = [p for p in paras if p and p.lower() not in HEADERS]
            with open(os.path.join(out, t.replace("/", "_") + ".txt"), "w", encoding="utf-8") as f:
                f.write("\n\n".join(paras) + "\n")
    print(f"OneStop: {len(titles)} aligned titles x 3 levels")


def col(ref):
    m = re.match(r"([A-Z]+)", ref)
    n = 0
    for c in m.group(1):
        n = n * 26 + ord(c) - 64
    return n - 1


def clear():
    ns = {"m": "http://schemas.openxmlformats.org/spreadsheetml/2006/main"}
    z = zipfile.ZipFile(os.path.join(D, "clear.xlsx"))
    shared = []
    for si in ET.fromstring(z.read("xl/sharedStrings.xml")).findall("m:si", ns):
        shared.append("".join(t.text or "" for t in si.iter("{%s}t" % ns["m"])))
    rows = []
    for r in ET.fromstring(z.read("xl/worksheets/sheet1.xml")).iter("{%s}row" % ns["m"]):
        cells = {}
        for c in r.findall("m:c", ns):
            v = c.find("m:v", ns)
            if c.get("t") == "inlineStr":
                val = "".join(t.text or "" for t in c.iter("{%s}t" % ns["m"]))
            elif v is None:
                continue
            elif c.get("t") == "s":
                val = shared[int(v.text)]
            else:
                val = v.text
            cells[col(c.get("r"))] = val
        rows.append([cells.get(i, "") for i in range(max(cells) + 1)] if cells else [])
    header = rows[0]
    idx = {h: i for i, h in enumerate(header)}
    print("CLEAR columns:", header)
    need = ["ID", "Excerpt", "BT_easiness", "s.e.", "Categ", "Flesch-Reading-Ease", "Flesch-Kincaid-Grade-Level", "Paragraphs", "Sentence Count"]
    for n in need:
        if n not in idx:
            sys.exit(f"missing column {n!r}")
    out = os.path.join(D, "clear")
    os.makedirs(out, exist_ok=True)
    with open(os.path.join(D, "clear_labels.csv"), "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(["id", "bt_easiness", "bt_se", "category", "fre_corpus", "fkgl_corpus", "paragraphs_corpus", "sentences_corpus"])
        n = 0
        for r in rows[1:]:
            if len(r) <= idx["Excerpt"] or not r[idx["Excerpt"]].strip():
                continue
            rid = r[idx["ID"]].split(".")[0]
            text = r[idx["Excerpt"]].replace("\r\n", "\n").replace("\r", "\n")
            # Every newline in a CLEAR excerpt separates paragraphs (checked against its Paragraphs column).
            paras = [p.strip() for p in text.split("\n") if p.strip()]
            with open(os.path.join(out, rid + ".txt"), "w", encoding="utf-8") as g:
                g.write("\n\n".join(paras) + "\n")
            w.writerow([rid] + [r[idx[k]] for k in need[2:]])
            n += 1
    print(f"CLEAR: {n} excerpts")


if __name__ == "__main__":
    onestop()
    clear()
