//! Candidate-filter experiment for delta 001 review B4. Scratch.
use std::process::Command;
use vernier::analysis::{analyze, SentenceAnalysis, Thresholds};
use vernier::prose::SourceFormat;
const TH: Thresholds = Thresholds { max_sentence_len: 25, max_mdd: 3.0, max_tree_depth: 5, max_clauses: 2 };

fn terminated(src: &str, s: &SentenceAnalysis) -> bool {
    let t = src[s.source_range.clone()].trim_end_matches(|c: char| c.is_whitespace() || "*_)\"'’”]`".contains(c));
    t.ends_with(['.', '?', '!', ':', ';'])
}
fn term_strict(src: &str, s: &SentenceAnalysis) -> bool {
    let t = src[s.source_range.clone()].trim_end_matches(|c: char| c.is_whitespace() || "*_)\"'’”]`".contains(c));
    t.ends_with(['.', '?', '!'])
}
fn median(mut v: Vec<f64>) -> f64 { v.sort_by(|a,b| a.total_cmp(b)); if v.is_empty() { f64::NAN } else { v[(v.len()-1)/2] } }

fn main() {
    let root = std::env::var("VERNIER_CORPUS").unwrap_or_else(|_| "../..".into());
    let out = Command::new("git").args(["-C", &root, "ls-files", "*.md"]).output().unwrap();
    let files: Vec<String> = String::from_utf8(out.stdout).unwrap().lines().map(String::from).collect();
    let docs: Vec<(String, String)> = files.iter().map(|f| (f.clone(), std::fs::read_to_string(format!("{root}/{f}")).unwrap())).collect();
    let analyses: Vec<_> = docs.iter().map(|(f, s)| (f, s, analyze(s, SourceFormat::from_path(std::path::Path::new(f)), &TH))).collect();
    let total: usize = analyses.iter().map(|a| a.2.sentences.len()).sum();
    let unterm: usize = analyses.iter().map(|(_, s, a)| a.sentences.iter().filter(|x| !term_strict(s, x)).count()).sum();
    println!("sentences {total}, not ending in .?! {unterm}");
    type F = fn(&str, &SentenceAnalysis) -> bool;
    let filters: [(&str, F); 6] = [
        ("all", |_, s| s.counts.words > 0),
        (">=4w", |_, s| s.counts.words >= 4),
        (">=8w", |_, s| s.counts.words >= 8),
        ("ends .?!", |src, s| s.counts.words > 0 && term_strict(src, s)),
        ("ends .?!:;", |src, s| s.counts.words > 0 && terminated(src, s)),
        ("ends .?! & >=4w", |src, s| s.counts.words >= 4 && term_strict(src, s)),
    ];
    type G = fn(&SentenceAnalysis) -> Option<f64>;
    let metrics: [(&str, G, bool); 4] = [
        ("FRE", |s| s.readability.map(|r| r.flesch_reading_ease), false),
        ("FKGL", |s| s.readability.map(|r| r.flesch_kincaid_grade), true),
        ("Fog", |s| s.readability.map(|r| r.gunning_fog), true),
        ("nomz", |s| s.nominalizations.ratio(), true),
    ];
    println!("| filter | metric | median worst | files with a worst | worst on unterminated (.?!) | worst on audit 3:3 metadata |");
    for (fname, filt) in &filters {
        for (mname, get, high) in &metrics {
            let mut worsts = vec![]; let (mut n, mut unt, mut meta) = (0, 0, 0);
            for (f, src, a) in &analyses {
                let mut best: Option<(&SentenceAnalysis, f64)> = None;
                for s in a.sentences.iter().filter(|s| filt(src, s)) {
                    if let Some(v) = get(s) {
                        let better = best.map_or(true, |(_, b)| if *high { v > b } else { v < b });
                        if better { best = Some((s, v)); }
                    }
                }
                if let Some((s, v)) = best {
                    n += 1; worsts.push(v);
                    if !term_strict(src, s) { unt += 1; }
                    if f.starts_with("docs/audits/") && src[s.source_range.clone()].contains("Severity") { meta += 1; }
                }
            }
            println!("| {fname} | {mname} | {:.3} | {n} | {unt} | {meta} |", median(worsts));
        }
    }
    let mut hist = [0usize; 4];
    for (_, src, a) in &analyses { for s in &a.sentences { if !term_strict(src, s) { let w = s.counts.words; hist[if w < 4 {0} else if w < 8 {1} else if w <= 25 {2} else {3}] += 1; } } }
    println!("unterminated by words: <4 {} | 4-7 {} | 8-25 {} | >25 {}", hist[0], hist[1], hist[2], hist[3]);
    for (f, src, a) in &analyses { for s in &a.sentences { if !term_strict(src, s) && s.counts.words > 25 {
        let t: String = src[s.source_range.clone()].split_whitespace().collect::<Vec<_>>().join(" "); println!("LONG {f}: {} …{}", t.chars().take(70).collect::<String>(), t.chars().rev().take(25).collect::<String>().chars().rev().collect::<String>()); } } }
    // examples of unterminated sentences >=4 words
    let mut ex = 0;
    for (f, src, a) in &analyses { for s in &a.sentences { if s.counts.words >= 4 && !term_strict(src, s) && ex < 12 {
        ex += 1; let t: String = src[s.source_range.clone()].split_whitespace().collect::<Vec<_>>().join(" "); println!("EX {f}: {}", t.chars().take(80).collect::<String>()); } } }
}
#[allow(dead_code)]
fn _x() {}
