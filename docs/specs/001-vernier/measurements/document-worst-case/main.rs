//! d001 spike: whole-file value vs per-sentence worst case. Scratch, not part of vernier.
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use vernier::analysis::{analyze, analyze_parsed, FileAnalysis, SentenceAnalysis, Syntax, Thresholds};
use vernier::onnx::OnnxParser;
use vernier::position::LineIndex;
use vernier::prose::SourceFormat;

const ROOT: &str = "../..";
/// The corpus root: `VERNIER_CORPUS` (a checkout of the pinned commit), else the repository.
fn corpus() -> PathBuf { std::env::var_os("VERNIER_CORPUS").map_or_else(|| PathBuf::from(ROOT), PathBuf::from) }
const MODEL: &str = ".sdd/m3b-spike/models/rbeg-onnx";
const ORT_FALLBACK: &str = ".sdd/m3b-spike/onnxruntime/lib/libonnxruntime.so";
/// vernier's CLI defaults (src/cli.rs).
const TH: Thresholds = Thresholds { max_sentence_len: 25, max_mdd: 3.0, max_tree_depth: 5, max_clauses: 2 };
const MIN_WORDS: [usize; 5] = [0, 4, 5, 6, 8];

#[derive(Clone)]
struct Obs { v: f64, words: usize, at: String, text: String }

#[derive(Clone, Copy, PartialEq)]
enum Worst { High, Low }

/// Nearest-rank percentile of ascending-sorted values.
fn nearest_rank(sorted: &[f64], p: f64) -> f64 {
    let rank = ((p * sorted.len() as f64).ceil() as usize).clamp(1, sorted.len());
    sorted[rank - 1]
}

struct Series { obs: Vec<Obs>, worst: Worst }

impl Series {
    /// Extreme (first on ties) among sentences with >= `min` words.
    fn extreme(&self, min: usize) -> Option<&Obs> {
        let mut best: Option<&Obs> = None;
        for o in self.obs.iter().filter(|o| o.words >= min) {
            let better = match (best, self.worst) {
                (None, _) => true,
                (Some(b), Worst::High) => o.v > b.v,
                (Some(b), Worst::Low) => o.v < b.v,
            };
            if better { best = Some(o); }
        }
        best
    }
    /// Worst-tail 10%: p90 for High, p10 for Low.
    fn tail(&self, min: usize) -> Option<f64> {
        let mut v: Vec<f64> = self.obs.iter().filter(|o| o.words >= min).map(|o| o.v).collect();
        if v.is_empty() { return None; }
        v.sort_by(|a, b| a.total_cmp(b));
        Some(nearest_rank(&v, if self.worst == Worst::High { 0.9 } else { 0.1 }))
    }
}

fn series(sentences: &[SentenceAnalysis], source: &str, index: &LineIndex, worst: Worst,
          f: impl Fn(&SentenceAnalysis) -> Option<f64>) -> Series {
    let obs = sentences.iter().filter(|s| s.counts.words > 0).filter_map(|s| {
        let v = f(s)?;
        let at = index.position(s.source_range.start).map(|p| format!("{}:{}", p.line(), p.column())).unwrap_or_default();
        let text: String = source[s.source_range.clone()].split_whitespace().collect::<Vec<_>>().join(" ");
        Some(Obs { v, words: s.counts.words, at, text: text.chars().take(60).collect() })
    }).collect();
    Series { obs, worst }
}

fn cell(o: Option<&Obs>, d: usize) -> String {
    o.map_or("–".into(), |o| format!("{:.d$} ({}w)", o.v, o.words))
}
fn esc(s: &str) -> String { s.replace('|', "\\|").replace('`', "'") }
fn ext_cell(o: Option<&Obs>) -> String {
    o.map_or("–".into(), |o| format!("{} `{}`", o.at, esc(&o.text)))
}
fn num(v: Option<f64>, d: usize) -> String { v.map_or("–".into(), |v| format!("{v:.d$}")) }

struct Fam { name: &'static str, whole_label: &'static str, d: usize, worst: Worst }

/// One file's data for a family.
struct Row { file: String, whole: Option<f64>, s: Series }

fn family_table(out: &mut String, fam: &Fam, rows: &[Row]) {
    let (ext, tl) = if fam.worst == Worst::High { ("max", "p90") } else { ("min", "p10") };
    let _ = writeln!(out, "### {}\n", fam.name);
    let _ = writeln!(out, "| file | {} | {ext} all | {ext} ≥5w | {tl} all | {tl} ≥5w | extreme sentence (all) |", fam.whole_label);
    let _ = writeln!(out, "|---|---:|---:|---:|---:|---:|---|");
    for r in rows {
        let _ = writeln!(out, "| {} | {} | {} | {} | {} | {} | {} |", r.file, num(r.whole, fam.d),
            cell(r.s.extreme(0), fam.d), cell(r.s.extreme(5), fam.d),
            num(r.s.tail(0), fam.d), num(r.s.tail(5), fam.d), ext_cell(r.s.extreme(0)));
    }
    let _ = writeln!(out);
    sweep(out, fam, rows);
}

fn median(mut v: Vec<f64>) -> Option<f64> {
    if v.is_empty() { return None; }
    v.sort_by(|a, b| a.total_cmp(b));
    Some(v[(v.len() - 1) / 2])
}

/// Across files: per min-words filter, the median extreme, the median tail, and how many files have
/// an extreme sentence of <= 3 words, and how many differ from the unfiltered extreme.
fn sweep(out: &mut String, fam: &Fam, rows: &[Row]) {
    let _ = writeln!(out, "Min-words sweep for {} over {} files (median over files; lower-median for even counts):\n", fam.name, rows.len());
    let _ = writeln!(out, "| min words | median extreme | median worst-tail | files whose extreme is ≤3 words | files with no sentence left |");
    let _ = writeln!(out, "|---:|---:|---:|---:|---:|");
    for &m in &MIN_WORDS {
        let ex: Vec<&Obs> = rows.iter().filter_map(|r| r.s.extreme(m)).collect();
        let tl: Vec<f64> = rows.iter().filter_map(|r| r.s.tail(m)).collect();
        let short = ex.iter().filter(|o| o.words <= 3).count();
        let _ = writeln!(out, "| {m} | {} | {} | {short} | {} |", num(median(ex.iter().map(|o| o.v).collect()), fam.d),
            num(median(tl), fam.d), rows.len() - ex.len());
    }
    let wholes: Vec<f64> = rows.iter().filter_map(|r| r.whole).collect();
    let _ = writeln!(out, "\nMedian whole-file value: {}. Files where extreme (all) is on a sentence of ≤3 words: {}/{}.\n",
        num(median(wholes), fam.d), rows.iter().filter(|r| r.s.extreme(0).is_some_and(|o| o.words <= 3)).count(), rows.len());
}

fn git_ls(pattern: &str) -> Vec<String> {
    let o = Command::new("git").args(["ls-files", pattern]).current_dir(corpus()).output().expect("git");
    String::from_utf8_lossy(&o.stdout).lines().map(str::to_owned).collect()
}

fn read(file: &str) -> (String, SourceFormat) {
    let p = corpus().join(file);
    (std::fs::read_to_string(&p).expect("read"), SourceFormat::from_path(Path::new(file)))
}

fn surface(out: &mut String, files: &[String]) {
    let mut rows: Vec<(String, FileAnalysis, String)> = vec![];
    for f in files {
        let (src, fmt) = read(f);
        rows.push((f.clone(), analyze(&src, fmt, &TH), src));
    }
    let _ = writeln!(out, "## Surface pass ({} tracked *.md files, no model)\n", files.len());
    let _ = writeln!(out, "### Sizes\n\n| file | words | sentences | ≤3-word sentences | share ≤3w | avg sentence words |\n|---|---:|---:|---:|---:|---:|");
    for (f, a, _) in &rows {
        let short = a.sentences.iter().filter(|s| s.counts.words <= 3).count();
        let n = a.sentences.len();
        let avg = a.readability.map(|r| r.average_sentence_length);
        let _ = writeln!(out, "| {f} | {} | {n} | {short} | {} | {} |", a.totals.words, num((n > 0).then(|| short as f64 / n as f64 * 100.0), 0).to_string() + "%", num(avg, 1));
    }
    let _ = writeln!(out);
    type Get = fn(&SentenceAnalysis) -> Option<f64>;
    let fams: [(Fam, Get, fn(&FileAnalysis) -> Option<f64>); 5] = [
        (Fam { name: "Flesch Reading Ease (lower = harder)", whole_label: "whole FRE", d: 1, worst: Worst::Low },
            |s| s.readability.map(|r| r.flesch_reading_ease), |a| a.readability.map(|r| r.flesch_reading_ease)),
        (Fam { name: "Flesch-Kincaid Grade", whole_label: "whole FKGL", d: 1, worst: Worst::High },
            |s| s.readability.map(|r| r.flesch_kincaid_grade), |a| a.readability.map(|r| r.flesch_kincaid_grade)),
        (Fam { name: "Gunning Fog", whole_label: "whole Fog", d: 1, worst: Worst::High },
            |s| s.readability.map(|r| r.gunning_fog), |a| a.readability.map(|r| r.gunning_fog)),
        (Fam { name: "Sentence length (words)", whole_label: "avg words", d: 0, worst: Worst::High },
            |s| Some(s.counts.words as f64), |a| a.readability.map(|r| r.average_sentence_length)),
        (Fam { name: "Nominalization ratio (surface)", whole_label: "whole ratio", d: 3, worst: Worst::High },
            |s| s.nominalizations.ratio(), |a| a.nominalizations.ratio()),
    ];
    for (fam, get, whole) in &fams {
        let rs: Vec<Row> = rows.iter().map(|(f, a, src)| {
            let idx = LineIndex::new(src);
            Row { file: f.clone(), whole: whole(a), s: series(&a.sentences, src, &idx, fam.worst, get) }
        }).collect();
        family_table(out, fam, &rs);
    }
}

fn parsed(out: &mut String, files: &[String]) -> Result<(), String> {
    let runtime = std::env::var_os("ORT_DYLIB_PATH").filter(|p| !p.is_empty()).map(PathBuf::from)
        .unwrap_or_else(|| Path::new(ROOT).join(ORT_FALLBACK));
    let mut parser = OnnxParser::load(&Path::new(ROOT).join(MODEL), &runtime)
        .map_err(|e| format!("cannot load the model {MODEL} (runtime {}): {e}", runtime.display()))?;
    let _ = writeln!(out, "## Parsed pass ({} files)\n", files.len());
    let mut rows: Vec<(String, FileAnalysis, String)> = vec![];
    for f in files {
        let (src, fmt) = read(f);
        eprintln!("parsing {f} …");
        let a = analyze_parsed(&src, fmt, &TH, &mut parser).map_err(|e| format!("{f}: {e}"))?;
        rows.push((f.clone(), a, src));
    }
    let _ = writeln!(out, "### Parse coverage and pooled values\n\n| file | sentences | parsed | too long for model | pooled MDD | passives | sentences with a passive |\n|---|---:|---:|---:|---:|---:|---:|");
    for (f, a, _) in &rows {
        let n = a.sentences.len();
        let p = a.sentences.iter().filter(|s| s.syntax.parsed().is_some()).count();
        let tl = a.sentences.iter().filter(|s| matches!(s.syntax, Syntax::TooLong { .. })).count();
        let wp = a.sentences.iter().filter(|s| s.syntax.parsed().is_some_and(|x| !x.passives.is_empty())).count();
        let _ = writeln!(out, "| {f} | {n} | {p} | {tl} | {} | {} | {wp} |", num(a.mean_dependency_distance().ok(), 2),
            a.passives.map_or("–".into(), |p| p.to_string()));
    }
    let _ = writeln!(out);
    type Get = fn(&SentenceAnalysis) -> Option<f64>;
    let fams: [(Fam, Get, fn(&FileAnalysis) -> Option<f64>); 4] = [
        (Fam { name: "Mean dependency distance (per sentence vs pooled Σ|dd|/Σdeps)", whole_label: "pooled MDD", d: 2, worst: Worst::High },
            |s| s.syntax.parsed().and_then(|p| p.metrics.mdd()), |a| a.mean_dependency_distance().ok()),
        (Fam { name: "Tree depth (edges)", whole_label: "–", d: 0, worst: Worst::High },
            |s| s.syntax.parsed().map(|p| p.metrics.depth as f64), |_| None),
        (Fam { name: "Subordinate clauses (clausal dependents)", whole_label: "–", d: 0, worst: Worst::High },
            |s| s.syntax.parsed().map(|p| p.metrics.clauses as f64), |_| None),
        (Fam { name: "Longest center-embedding (words between subject and verb; 0 = none)", whole_label: "–", d: 0, worst: Worst::High },
            |s| s.syntax.parsed().map(|p| p.metrics.center_embeddings.iter().map(|c| c.words_between).max().unwrap_or(0) as f64), |_| None),
    ];
    for (fam, get, whole) in &fams {
        let rs: Vec<Row> = rows.iter().map(|(f, a, src)| {
            let idx = LineIndex::new(src);
            Row { file: f.clone(), whole: whole(a), s: series(&a.sentences, src, &idx, fam.worst, get) }
        }).collect();
        family_table(out, fam, &rs);
    }
    Ok(())
}

fn main() {
    let mode = std::env::args().nth(1).unwrap_or_default();
    let mut out = String::from("# d001 spike results (generated by `cargo run --release`)\n\n");
    let _ = writeln!(out, "Thresholds: max_sentence_len 25, max_mdd 3.0, max_tree_depth 5, max_clauses 2. Cells `value (Nw)` = value on a sentence of N words. Worst-tail = p90 (p10 for FRE), nearest rank.\n");
    let md = git_ls("*.md");
    if mode != "parsed" { surface(&mut out, &md); }
    if mode != "surface" {
        let mut audits = git_ls("docs/audits/*.md");
        audits.sort_by_key(|f| std::fs::metadata(corpus().join(f)).map(|m| m.len()).unwrap_or(0));
        let mut files = vec!["README.md".to_owned()];
        files.extend(audits.into_iter().take(3));
        if let Err(e) = parsed(&mut out, &files) {
            let _ = writeln!(out, "## Parsed pass\n\nSTOPPED: {e}\n");
            eprintln!("{e}");
        }
    }
    let name = if mode.is_empty() { "results.md".to_owned() } else { format!("results-{mode}.md") };
    std::fs::write(&name, &out).expect("write");
    println!("wrote {name} ({} bytes)", out.len());
}
