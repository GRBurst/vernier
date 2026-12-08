//! sentences: one CSV row per sentence (surface counts and scores; with `parse`, syntax too).
//! Usage: sentences <list> <out.csv> [parse <shard> <shards>]
//! The parse needs the model .sdd/m3b-spike/models/rbeg-onnx and ONNX Runtime (ORT_DYLIB_PATH).
use std::io::Write;
use std::path::{Path, PathBuf};

use d001_agg::{format_of, terminated, TH};
use vernier::analysis::{analyze, analyze_parsed, FileAnalysis};
use vernier::onnx::OnnxParser;
use vernier::position::LineIndex;
use vernier::prose::blocks;

const MODEL: &str = "../m3b-spike/models/rbeg-onnx";

fn f(v: Option<f64>) -> String { v.map_or(String::new(), |v| format!("{v:.4}")) }

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let list = std::fs::read_to_string(&a[1]).expect("list");
    let parse = a.get(3).is_some_and(|m| m == "parse");
    let (shard, shards): (usize, usize) = if parse { (a[4].parse().unwrap(), a[5].parse().unwrap()) } else { (0, 1) };
    let mut parser = parse.then(|| {
        let rt = std::env::var_os("ORT_DYLIB_PATH").map(PathBuf::from).expect("ORT_DYLIB_PATH");
        OnnxParser::load(Path::new(MODEL), &rt).expect("model")
    });
    let mut out = std::io::BufWriter::new(std::fs::File::create(&a[2]).expect("out"));
    writeln!(out, "file,idx,block,line,col,words,syllables,complex,terminated,fre,fkgl,fog,nom,nomw,parsed,passives,dd_total,dd_deps,depth,clauses,ce,text").unwrap();
    for (i, path) in list.lines().filter(|l| !l.is_empty()).enumerate() {
        if i % shards != shard { continue; }
        let src = std::fs::read_to_string(path).expect("read");
        let fmt = format_of(Path::new(path));
        let an: FileAnalysis = match parser.as_mut() {
            Some(p) => match analyze_parsed(&src, fmt, &TH, p) { Ok(x) => x, Err(e) => { eprintln!("{path}: {e}"); continue } },
            None => analyze(&src, fmt, &TH),
        };
        let starts: Vec<(usize, usize)> = blocks(&src, fmt).iter().enumerate()
            .flat_map(|(i, b)| b.iter().map(move |s| (s.range().start, i))).collect();
        let idx = LineIndex::new(&src);
        for (k, s) in an.sentences.iter().filter(|s| s.counts.words > 0).enumerate() {
            let st = s.source_range.start;
            let block = starts.iter().take_while(|(b, _)| *b <= st).last().map_or(0, |x| x.1);
            let pos = idx.position(st).map(|p| (p.line(), p.column())).unwrap_or((0, 0));
            let r = s.readability;
            let text: String = src[s.source_range.clone()].split_whitespace().collect::<Vec<_>>().join(" ").replace('"', "'");
            let syn = s.syntax.parsed();
            let ce = syn.and_then(|p| p.metrics.center_embeddings.iter().map(|c| c.words_between).max());
            writeln!(out, "\"{path}\",{k},{block},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},\"{}\"",
                pos.0, pos.1, s.counts.words, s.counts.syllables, s.counts.complex_words, u8::from(terminated(&src[s.source_range.clone()])),
                f(r.map(|r| r.flesch_reading_ease)), f(r.map(|r| r.flesch_kincaid_grade)), f(r.map(|r| r.gunning_fog)),
                s.nominalizations.nominalizations, s.nominalizations.words, u8::from(syn.is_some()),
                syn.map_or(String::new(), |p| p.passives.len().to_string()),
                syn.map_or(String::new(), |p| p.metrics.distance.total.to_string()),
                syn.map_or(String::new(), |p| p.metrics.distance.dependencies.to_string()),
                syn.map_or(String::new(), |p| p.metrics.depth.to_string()),
                syn.map_or(String::new(), |p| p.metrics.clauses.to_string()),
                ce.map_or(String::new(), |c| c.to_string()),
                text.chars().take(200).collect::<String>()).unwrap();
        }
        out.flush().unwrap();
    }
}
