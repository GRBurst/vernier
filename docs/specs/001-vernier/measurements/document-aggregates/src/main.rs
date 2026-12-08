//! features: one CSV row per (file, half) with every surface feature.
//! Usage: features <list-of-paths-file> <out.csv> [budget.csv (path,words)]
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;

use d001_agg::{features, format_of, sentence_units, truncate, Half, TH};
use vernier::analysis::analyze;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let list = std::fs::read_to_string(&a[1]).expect("list");
    let budget: HashMap<String, usize> = a.get(3).map(|b| std::fs::read_to_string(b).expect("budget").lines()
        .filter_map(|l| { let (p, n) = l.rsplit_once(',')?; Some((p.to_owned(), n.parse().ok()?)) }).collect()).unwrap_or_default();
    let mut out = std::io::BufWriter::new(std::fs::File::create(&a[2]).expect("out"));
    let mut header: Option<Vec<String>> = None;
    for path in list.lines().filter(|l| !l.is_empty()) {
        let src = std::fs::read_to_string(path).expect("read");
        let fmt = format_of(Path::new(path));
        let an = analyze(&src, fmt, &TH);
        let sents = truncate(sentence_units(&src, fmt, &an), budget.get(path).copied());
        for (hname, half) in [("all", Half::All), ("odd", Half::Odd), ("even", Half::Even)] {
            let f = features(&sents, half);
            if header.is_none() {
                let h: Vec<String> = f.keys().cloned().collect();
                writeln!(out, "file,half,{}", h.join(",")).unwrap();
                header = Some(h);
            }
            let cells: Vec<String> = header.as_ref().unwrap().iter()
                .map(|k| f.get(k).copied().flatten().map_or(String::new(), |v| format!("{v:.6}"))).collect();
            writeln!(out, "\"{path}\",{hname},{}", cells.join(",")).unwrap();
        }
    }
}
