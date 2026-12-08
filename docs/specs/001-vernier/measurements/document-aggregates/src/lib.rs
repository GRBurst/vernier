//! d001 aggregate experiment: per-file features over units, floors and aggregates, computed with
//! vernier's own library. Scratch, not part of vernier.
use std::collections::BTreeMap;
use std::path::Path;

use vernier::analysis::{FileAnalysis, SentenceAnalysis};
use vernier::nominalization::NominalizationCount;
use vernier::prose::{blocks, SourceFormat};
use vernier::readability::{readability, SurfaceCounts};

/// vernier's CLI defaults (src/cli.rs).
pub const TH: vernier::analysis::Thresholds = vernier::analysis::Thresholds {
    max_sentence_len: 25, max_mdd: 3.0, max_tree_depth: 5, max_clauses: 2,
};

/// One unit (a sentence, a paragraph or a window of sentences): pooled counts and its flags.
#[derive(Clone, Copy, Default)]
pub struct Unit { pub c: SurfaceCounts, pub n: NominalizationCount, pub terminated: bool }

impl Unit {
    fn add(self, o: Unit) -> Unit { Unit { c: self.c + o.c, n: self.n + o.n, terminated: o.terminated } }
    /// Metric values: (name, value) with `fre` raw (lower = harder).
    pub fn values(&self) -> [(&'static str, Option<f64>); 5] {
        let r = readability(self.c);
        [
            ("fre", r.map(|r| r.flesch_reading_ease)),
            ("fkgl", r.map(|r| r.flesch_kincaid_grade)),
            ("fog", r.map(|r| r.gunning_fog)),
            ("len", r.map(|r| r.average_sentence_length)),
            ("nom", self.n.ratio()),
        ]
    }
}

/// `.`/`?`/`!` after stripping trailing whitespace, emphasis, brackets and quotes (as floor.rs).
pub fn terminated(text: &str) -> bool {
    let t = text.trim_end_matches(|c: char| c.is_whitespace() || "*_)\"'”’]`".contains(c));
    t.ends_with(['.', '?', '!'])
}

/// The sentences of a file as units, each with the index of its paragraph (vernier block).
pub fn sentence_units(src: &str, fmt: SourceFormat, a: &FileAnalysis) -> Vec<(Unit, usize)> {
    let starts: Vec<(usize, usize)> = blocks(src, fmt).iter().enumerate()
        .flat_map(|(i, b)| b.iter().map(move |s| (s.range().start, i))).collect();
    a.sentences.iter().filter(|s| s.counts.words > 0).map(|s: &SentenceAnalysis| {
        let start = s.source_range.start;
        // the block whose last span starting at or before the sentence start
        let block = starts.iter().take_while(|(st, _)| *st <= start).last().map_or(0, |x| x.1);
        (Unit { c: s.counts, n: s.nominalizations, terminated: terminated(&src[s.source_range.clone()]) }, block)
    }).collect()
}

/// Paragraph units: the sentences of one block pooled.
pub fn paragraphs(sents: &[(Unit, usize)]) -> Vec<Unit> {
    let mut out: Vec<Unit> = vec![];
    let mut last = usize::MAX;
    for (u, b) in sents {
        if *b == last { let l = out.len() - 1; out[l] = out[l].add(*u); } else { out.push(*u); last = *b; }
    }
    out
}

/// Non-overlapping windows of consecutive sentences of at least `min` words; a remainder below
/// `min` joins the last window (or is the only window).
pub fn windows(sents: &[Unit], min: usize) -> Vec<Unit> {
    let mut out: Vec<Unit> = vec![];
    let mut cur: Option<Unit> = None;
    for u in sents {
        let c = cur.map_or(*u, |c| c.add(*u));
        if c.c.words >= min { out.push(c); cur = None; } else { cur = Some(c); }
    }
    if let Some(c) = cur { match out.last_mut() { Some(l) => *l = l.add(c), None => out.push(c) } }
    out
}

/// Sliding windows: from every sentence, the shortest run of at least `min` words; runs that
/// reach the end short are dropped unless none is complete (then the whole text is one window).
pub fn sliding(sents: &[Unit], min: usize) -> Vec<Unit> {
    let mut out = vec![];
    for i in 0..sents.len() {
        let mut c = Unit::default();
        for u in &sents[i..] { c = c.add(*u); if c.c.words >= min { break; } }
        if c.c.words >= min { out.push(c); }
    }
    if out.is_empty() && !sents.is_empty() { out.push(sents.iter().copied().fold(Unit::default(), Unit::add)); }
    out
}

/// Nearest-rank quantile of ascending values.
pub fn rank(sorted: &[f64], p: f64) -> f64 {
    let r = ((p * sorted.len() as f64).ceil() as usize).clamp(1, sorted.len());
    sorted[r - 1]
}

/// Aggregates in the hard direction: for `fre` (lower = harder) the quantiles are mirrored.
pub fn aggregates(metric: &str, vals: &[f64]) -> Vec<(&'static str, Option<f64>)> {
    let names = ["mean", "q50", "q75", "q90", "max"];
    if vals.is_empty() { return names.iter().map(|n| (*n, None)).collect(); }
    let mut v = vals.to_vec();
    v.sort_by(|a, b| a.total_cmp(b));
    let low = metric == "fre";
    let q = |p: f64| rank(&v, if low { 1.0 - p } else { p });
    // why: q50 with mirrored p 0.5 is the same nearest rank as p 0.5 only for odd n; keep it simple
    let mean = v.iter().sum::<f64>() / v.len() as f64;
    vec![("mean", Some(mean)), ("q50", Some(rank(&v, 0.5))), ("q75", Some(q(0.75))), ("q90", Some(q(0.9))),
         ("max", Some(if low { v[0] } else { v[v.len() - 1] }))]
}

/// Features of one set of units under a unit label and floor label.
pub fn unit_features(out: &mut BTreeMap<String, Option<f64>>, unit: &str, floor: &str, units: &[Unit]) {
    for (i, (metric, _)) in Unit::default().values().iter().enumerate() {
        let vals: Vec<f64> = units.iter().filter_map(|u| u.values()[i].1).collect();
        for (agg, v) in aggregates(metric, &vals) { out.insert(format!("{metric}.{unit}.{floor}.{agg}"), v); }
    }
}

/// All surface features of a list of sentences (already a half or the whole file).
pub fn features(sents: &[(Unit, usize)], half: Half) -> BTreeMap<String, Option<f64>> {
    let mut f = BTreeMap::new();
    let pick = |i: usize| match half { Half::All => true, Half::Odd => i % 2 == 1, Half::Even => i % 2 == 0 };
    let s_all: Vec<Unit> = sents.iter().map(|x| x.0).collect();
    let s: Vec<Unit> = s_all.iter().enumerate().filter(|(i, _)| pick(*i)).map(|x| *x.1).collect();
    let whole = s.iter().copied().fold(Unit::default(), Unit::add);
    for (m, v) in whole.values() { f.insert(format!("{m}.whole"), v); }
    f.insert("n_sent".into(), Some(s.len() as f64));
    f.insert("n_words".into(), Some(whole.c.words as f64));
    for (floor, keep) in [("f0", 0usize), ("f4", 4), ("f8", 8)] {
        let c: Vec<Unit> = s.iter().filter(|u| u.c.words >= keep).copied().collect();
        unit_features(&mut f, "s", floor, &c);
    }
    let t: Vec<Unit> = s.iter().filter(|u| u.terminated).copied().collect();
    unit_features(&mut f, "s", "ft", &t);
    let p: Vec<Unit> = paragraphs(sents).into_iter().enumerate().filter(|(i, _)| pick(*i)).map(|x| x.1).collect();
    for (floor, keep) in [("f0", 0usize), ("f4", 4), ("f8", 8)] {
        let c: Vec<Unit> = p.iter().filter(|u| u.c.words >= keep).copied().collect();
        unit_features(&mut f, "p", floor, &c);
    }
    let w: Vec<Unit> = windows(&s_all, 100).into_iter().enumerate().filter(|(i, _)| pick(*i)).map(|x| x.1).collect();
    unit_features(&mut f, "w", "f0", &w);
    // sliding windows overlap, so a half is taken over the half's own sentences
    unit_features(&mut f, "ws", "f0", &sliding(&s, 100));
    f
}

#[derive(Clone, Copy)]
pub enum Half { All, Odd, Even }

/// Keep sentences until the budget of words is reached (the crossing sentence included).
pub fn truncate(sents: Vec<(Unit, usize)>, budget: Option<usize>) -> Vec<(Unit, usize)> {
    let Some(b) = budget else { return sents };
    let mut n = 0;
    sents.into_iter().take_while(|(u, _)| { let keep = n < b; n += u.c.words; keep }).collect()
}

pub fn format_of(p: &Path) -> SourceFormat { SourceFormat::from_path(p) }
