//! End-to-end checks of the `vernier` binary (spec 001 M1, M2, M4, M5).

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use clap::Parser;
use vernier::analysis::{FileAnalysis, Thresholds, analyze};
use vernier::cli::Cli;
use vernier::diagnostic::{Style, diagnostics, render_text};
use vernier::prose::SourceFormat;
use vernier::summary::{
    FileSummary, LocatedUnits, RunFile, SentenceColumns, locate_units, render, render_run,
    render_sentences, sentence_rows, summarize, summarize_run,
};
use vernier::worst::Aggregate;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// `analyze`'s default thresholds; a summary does not depend on them.
const THRESHOLDS: Thresholds = Thresholds {
    max_sentence_len: 25,
    max_mdd: 3.0,
    max_tree_depth: 5,
    max_clauses: 2,
};

/// The library's summary of `source`, read from `path`, analyzed without a parser.
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn unparsed_summary(path: &Path, source: &str) -> FileSummary {
    let format = SourceFormat::from_path(path);
    summarize(
        source,
        format,
        &analyze(source, format, &THRESHOLDS),
        Aggregate::Worst,
    )
    .unwrap()
}

fn missing() -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR")).join("vernier-no-such-file.md")
}

// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn vernier(args: &[&str], files: &[&Path]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vernier"))
        .args(args)
        .args(files)
        .output()
        .unwrap()
}

/// The summary line the library computes for a file, so the expectation comes from the core.
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn expected_line(path: &Path) -> String {
    let source = std::fs::read_to_string(path).unwrap();
    render(path, &unparsed_summary(path, &source))
}

/// The run block the library computes for `paths` analyzed without a parser, in that order
/// (delta 001 M7 criterion 5), with its newline.
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn expected_run(paths: &[&Path]) -> String {
    let read: Vec<(String, String, FileAnalysis, SourceFormat)> = paths
        .iter()
        .map(|p| {
            let source = std::fs::read_to_string(p).unwrap();
            let format = SourceFormat::from_path(p);
            let analysis = analyze(&source, format, &THRESHOLDS);
            (p.display().to_string(), source, analysis, format)
        })
        .collect();
    let measured: Vec<(FileSummary, LocatedUnits)> = read
        .iter()
        .map(|(_, source, analysis, format)| {
            (
                summarize(source, *format, analysis, Aggregate::Worst).unwrap(),
                locate_units(source, analysis).unwrap(),
            )
        })
        .collect();
    let files: Vec<RunFile<'_>> = read
        .iter()
        .zip(&measured)
        .map(|((path, _, analysis, _), (summary, units))| RunFile {
            path,
            analysis,
            summary,
            units,
        })
        .collect();
    format!(
        "{}\n",
        render_run(&summarize_run(&files, Aggregate::Worst).unwrap())
    )
}

/// The library's summary of a file.
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn library_summary(path: &Path) -> FileSummary {
    let source = std::fs::read_to_string(path).unwrap();
    unparsed_summary(path, &source)
}

/// The `worst`, `at` and `whole file` cells of the table row of `name` among `lines`, if the
/// row is there: a row's cells hold no two spaces in a row, so two spaces part them.
fn cells<'a>(lines: &[&'a str], name: &str) -> Option<[&'a str; 3]> {
    lines.iter().find_map(|line| {
        let mut parts = line
            .split("  ")
            .map(str::trim)
            .filter(|cell| !cell.is_empty());
        (parts.next() == Some(name)).then_some(())?;
        let found: Vec<&str> = parts.collect();
        found.try_into().ok()
    })
}

/// The `whole file` cell of the table row of `name` among `lines`, if the row is there.
fn whole_file<'a>(lines: &[&'a str], name: &str) -> Option<&'a str> {
    cells(lines, name).map(|[_, _, whole]| whole)
}

/// Asserts that the table rows of `path` hold the library's counts and scores (2 decimals)
/// under `whole file`.
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn assert_rows_follow_the_library(table: &[&str], path: &Path) {
    let summary = library_summary(path);
    let (c, r) = (summary.counts, summary.readability.unwrap());
    for (name, count) in [
        ("sentences", c.sentences),
        ("syllables", c.syllables),
        ("complex words", c.complex_words),
    ] {
        assert_eq!(
            whole_file(table, name),
            Some(count.to_string().as_str()),
            "{name}"
        );
    }
    for (name, value) in [
        ("Flesch Reading Ease", r.flesch_reading_ease),
        ("Flesch-Kincaid Grade", r.flesch_kincaid_grade),
        ("Gunning Fog", r.gunning_fog),
        ("sentence length", r.average_sentence_length),
    ] {
        assert_eq!(
            whole_file(table, name),
            Some(format!("{value:.2}").as_str()),
            "{name}"
        );
    }
}

/// Given a readable Markdown file and a readable plain-text file
/// When `vernier analyze` runs on both
/// Then each file's summary line is followed by its table, whose rows give its sentence counts
/// and its four scores to 2 decimals as the library computes them, then the run block's line,
/// header and 13 rows (delta 001 M7 criterion 5), and it exits 0
#[test]
fn analyze_prints_surface_metrics() {
    let (md, txt) = (fixture("sample.md"), fixture("plain.txt"));
    let out = vernier(&["analyze"], &[&md, &txt]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();
    let per_file = 2 + vernier::summary::METRICS.len();
    assert_eq!(lines.len(), 2 * per_file + 2 + 13, "{stdout}");
    for (i, path) in [&md, &txt].into_iter().enumerate() {
        assert_rows_follow_the_library(&lines[per_file * i..per_file * (i + 1)], path);
    }
    // Witnesses: sample.md holds 4 sentences (paragraph, two tight items, blockquote); plain.txt
    // holds 2 hard-wrapped sentences of 9 syllables and no complex word.
    assert_eq!(
        whole_file(&lines[..per_file], "sentences"),
        Some("4"),
        "{stdout}"
    );
    let plain = &lines[per_file..];
    assert_eq!(
        (
            whole_file(plain, "sentences"),
            whole_file(plain, "syllables"),
            whole_file(plain, "complex words")
        ),
        (Some("2"), Some("9"), Some("0"))
    );
}

/// Given a Markdown file holding the NOMZ sentence (4 nominalizations of 14 words)
/// When `vernier analyze` runs on it
/// Then its nominalization row gives the ratio as the library renders it, `4 of 14` words under
/// `worst` and `whole file`, and its passive voice row says absent (no parse)
#[test]
fn analyze_prints_the_nominalization_ratio() {
    let path = fixture("nominal.md");
    let out = vernier(&["analyze"], &[&path]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8(out.stdout).unwrap();
    let expected = expected_line(&path);
    let (lines, library): (Vec<&str>, Vec<&str>) =
        (stdout.lines().collect(), expected.lines().collect());
    let ratio = cells(&lines, "nominalization ratio");
    assert_eq!(ratio, cells(&library, "nominalization ratio"), "{stdout}");
    let [worst, _, whole] = ratio.unwrap_or_default();
    assert!(worst.contains("(4 of 14 words)"), "{worst}");
    assert!(whole.contains("(4 of 14 words)"), "{whole}");
    assert_eq!(
        whole_file(&lines, "passive voice"),
        Some("absent (no parse)"),
        "{stdout}"
    );
}

/// Given the file with a 30-word sentence, which `check` flags
/// When `vernier analyze` runs on it
/// Then it prints M1's line and the table, its header `metric`, `worst`, `at`, `whole file`,
/// with one row per metric, and exits 0
#[test]
fn analyze_prints_a_metrics_table_and_exits_0_on_a_flagged_file() {
    let path = fixture("long.md");
    let out = vernier(&["analyze"], &[&path]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();
    assert!(
        lines[0].starts_with(&format!("{}: ", path.display())),
        "{stdout}"
    );
    assert_eq!(
        cells(&lines[1..2], "metric"),
        Some(["worst", "at", "whole file"]),
        "{stdout}"
    );
    for name in vernier::summary::METRICS {
        assert!(cells(&lines, name).is_some(), "{name}: {stdout}");
    }
}

/// Runs `vernier` from the crate's directory, so a relative path reads as the spec writes it.
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn vernier_in_the_crate(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vernier"))
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .args(args)
        .output()
        .unwrap()
}

/// Given `tests/fixtures/long.md` (37 words, so one passage, the whole file) and no model
/// When `vernier analyze tests/fixtures/long.md` runs
/// Then it prints M6 criterion 9's table exactly, the no-model notice on stderr, and exits 0
#[test]
fn analyze_prints_the_long_fixtures_table_exactly() {
    let out = vernier_in_the_crate(&["analyze", "tests/fixtures/long.md"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "tests/fixtures/long.md: 2 prose spans, 37 words\n\
         \x20 metric                    worst              at    whole file\n\
         \x20 sentences                 -                  -     3\n\
         \x20 syllables                 -                  -     53\n\
         \x20 complex words             -                  -     2\n\
         \x20 Flesch Reading Ease       73.13              3:1   73.13\n\
         \x20 Flesch-Kincaid Grade      6.12               3:1   6.12\n\
         \x20 Gunning Fog               7.10               3:1   7.10\n\
         \x20 sentence length           30                 3:20  12.33\n\
         \x20 mean dependency distance  absent (no parse)  -     absent (no parse)\n\
         \x20 tree depth                absent (no parse)  -     -\n\
         \x20 subordinate clauses       absent (no parse)  -     -\n\
         \x20 center-embedding          absent (no parse)  -     -\n\
         \x20 nominalization ratio      0.000              -     0.000 (0 of 37 words)\n\
         \x20 passive voice             -                  -     absent (no parse)\n"
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        format!("{NO_MODEL}\n")
    );
}

/// Given `check` with `--aggregate p90`
/// When it runs
/// Then clap refuses it as a usage error: exit 2, clap's text naming `--aggregate` on stderr,
/// nothing on stdout (delta 001 M7 criterion 2)
#[test]
fn check_refuses_the_aggregate_option() {
    let args = ["check", "--aggregate", "p90", "tests/fixtures/long.md"];
    let out = vernier_in_the_crate(&args);
    let rendered = Cli::try_parse_from([&["vernier"], &args[..]].concat())
        .unwrap_err()
        .render()
        .to_string();
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&out.stderr), rendered);
    assert!(rendered.contains("'--aggregate'"), "{rendered}");
    assert!(out.stdout.is_empty());
}

/// Given `analyze` with `--sentences` on `tests/fixtures/sample.md`
/// When it runs
/// Then the switch is accepted: exit 0 (delta 002 M8 criterion 1)
#[test]
fn analyze_accepts_the_sentences_switch() {
    let out = vernier_in_the_crate(&["analyze", "--sentences", "tests/fixtures/sample.md"]);
    assert_eq!(out.status.code(), Some(0));
}

/// Given `analyze --help` and `check --help`
/// When they run
/// Then `analyze`'s stdout names `--sentences`; `check`'s does not (delta 002 M8 criterion 1)
#[test]
fn analyze_help_lists_the_sentences_switch() {
    let analyze = vernier_in_the_crate(&["analyze", "--help"]);
    let check = vernier_in_the_crate(&["check", "--help"]);
    assert!(String::from_utf8_lossy(&analyze.stdout).contains("--sentences"));
    assert!(!String::from_utf8_lossy(&check.stdout).contains("--sentences"));
}

/// Given `check` with `--sentences`
/// When it runs
/// Then clap refuses it as a usage error: exit 2, clap's text naming `--sentences` on stderr,
/// nothing on stdout (delta 002 M8 criterion 1)
#[test]
fn check_refuses_the_sentences_switch() {
    let args = ["check", "--sentences", "tests/fixtures/long.md"];
    let out = vernier_in_the_crate(&args);
    let rendered = Cli::try_parse_from([&["vernier"], &args[..]].concat())
        .unwrap_err()
        .render()
        .to_string();
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&out.stderr), rendered);
    assert!(rendered.contains("'--sentences'"), "{rendered}");
    assert!(out.stdout.is_empty());
}

/// Given `tests/fixtures/passages.md` (15 sentences, 5 passages) and no model
/// When `vernier analyze --aggregate p90 tests/fixtures/passages.md` runs
/// Then it prints delta 001 M7 criterion 9's table exactly: the header `p90`, the passage
/// metrics as their worst, sentence length 11 at 3:82; the no-model notice on stderr; exit 0
#[test]
fn analyze_prints_the_passages_fixtures_p90_table_exactly() {
    let out = vernier_in_the_crate(&[
        "analyze",
        "--aggregate",
        "p90",
        "tests/fixtures/passages.md",
    ]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "tests/fixtures/passages.md: 5 prose spans, 127 words\n\
         \x20 metric                    p90                      at    whole file\n\
         \x20 sentences                 -                        -     15\n\
         \x20 syllables                 -                        -     197\n\
         \x20 complex words             -                        -     18\n\
         \x20 Flesch Reading Ease       56.33                    3:82  67.01\n\
         \x20 Flesch-Kincaid Grade      7.66                     3:82  6.02\n\
         \x20 Gunning Fog               10.44                    3:82  9.06\n\
         \x20 sentence length           11                       3:82  8.47\n\
         \x20 mean dependency distance  absent (no parse)        -     absent (no parse)\n\
         \x20 tree depth                absent (no parse)        -     -\n\
         \x20 subordinate clauses       absent (no parse)        -     -\n\
         \x20 center-embedding          absent (no parse)        -     -\n\
         \x20 nominalization ratio      0.093 (10 of 107 words)  3:82  0.079 (10 of 127 words)\n\
         \x20 passive voice             -                        -     absent (no parse)\n"
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        format!("{NO_MODEL}\n")
    );
}

/// Given `tests/fixtures/passages.md` (127 words in 15 sentences; its worst FRE, FKGL and Fog in
/// the passage from 3:82 to 11:20, its worst nominalization ratio in the coverage passage) and no
/// model
/// When `vernier analyze tests/fixtures/passages.md` runs
/// Then it prints M6 criterion 10's table exactly, the no-model notice on stderr, and exits 0
#[test]
fn analyze_prints_the_passages_fixtures_table_exactly() {
    let out = vernier_in_the_crate(&["analyze", "tests/fixtures/passages.md"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        "tests/fixtures/passages.md: 5 prose spans, 127 words\n\
         \x20 metric                    worst                    at    whole file\n\
         \x20 sentences                 -                        -     15\n\
         \x20 syllables                 -                        -     197\n\
         \x20 complex words             -                        -     18\n\
         \x20 Flesch Reading Ease       56.33                    3:82  67.01\n\
         \x20 Flesch-Kincaid Grade      7.66                     3:82  6.02\n\
         \x20 Gunning Fog               10.44                    3:82  9.06\n\
         \x20 sentence length           30                       9:1   8.47\n\
         \x20 mean dependency distance  absent (no parse)        -     absent (no parse)\n\
         \x20 tree depth                absent (no parse)        -     -\n\
         \x20 subordinate clauses       absent (no parse)        -     -\n\
         \x20 center-embedding          absent (no parse)        -     -\n\
         \x20 nominalization ratio      0.093 (10 of 107 words)  3:82  0.079 (10 of 127 words)\n\
         \x20 passive voice             -                        -     absent (no parse)\n"
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        format!("{NO_MODEL}\n")
    );
}

/// Given `long.md` and `passages.md`, in that order, and no model
/// When `vernier analyze` runs on both from the crate's directory
/// Then it prints each file's table as it does alone (M6 criteria 9 and 10), then delta 001 M7
/// criterion 8's run block exactly; the no-model notice on stderr; exit 0
#[test]
fn analyze_prints_the_run_block_of_two_files_exactly() {
    let (long, passages) = ("tests/fixtures/long.md", "tests/fixtures/passages.md");
    let alone = |path| {
        String::from_utf8_lossy(&vernier_in_the_crate(&["analyze", path]).stdout).into_owned()
    };
    let out = vernier_in_the_crate(&["analyze", long, passages]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        alone(long)
            + &alone(passages)
            + "run: 2 files, 7 prose spans, 164 words\n\
               \x20 metric                    worst                    at                               whole run\n\
               \x20 sentences                 -                        -                                18\n\
               \x20 syllables                 -                        -                                250\n\
               \x20 complex words             -                        -                                20\n\
               \x20 Flesch Reading Ease       56.33                    tests/fixtures/passages.md:3:82  68.62\n\
               \x20 Flesch-Kincaid Grade      7.66                     tests/fixtures/passages.md:3:82  5.95\n\
               \x20 Gunning Fog               10.44                    tests/fixtures/passages.md:3:82  8.52\n\
               \x20 sentence length           30                       tests/fixtures/long.md:3:20      9.11\n\
               \x20 mean dependency distance  absent (no parse)        -                                absent (no parse)\n\
               \x20 tree depth                absent (no parse)        -                                -\n\
               \x20 subordinate clauses       absent (no parse)        -                                -\n\
               \x20 center-embedding          absent (no parse)        -                                -\n\
               \x20 nominalization ratio      0.093 (10 of 107 words)  tests/fixtures/passages.md:3:82  0.061 (10 of 164 words)\n\
               \x20 passive voice             -                        -                                absent (no parse)\n"
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        format!("{NO_MODEL}\n")
    );
}

/// Given `long.md` and `passages.md` and no model
/// When `vernier analyze --format compact` runs on both
/// Then it prints what the text format prints, the run block included (delta 001 M7
/// criterion 5: `text` or `compact`)
#[test]
fn analyze_prints_the_run_block_in_compact_too() {
    let files = ["tests/fixtures/long.md", "tests/fixtures/passages.md"];
    let text = vernier_in_the_crate(&[&["analyze"], &files[..]].concat());
    let compact = vernier_in_the_crate(&[&["analyze", "--format", "compact"], &files[..]].concat());
    assert!(String::from_utf8_lossy(&text.stdout).contains("\nrun: 2 files"));
    assert_eq!(compact.stdout, text.stdout);
    assert_eq!(compact.status.code(), Some(0));
}

/// Given a readable Markdown file and a readable plain-text file
/// When `vernier analyze` runs on both
/// Then it prints one summary per file, in order, then the run block of both (delta 001 M7
/// criterion 5), and exits 0
#[test]
fn analyze_prints_span_and_word_counts_per_file() {
    let (md, txt) = (fixture("sample.md"), fixture("plain.txt"));
    let out = vernier(&["analyze"], &[&md, &txt]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8(out.stdout).unwrap();
    assert_eq!(
        stdout,
        format!("{}\n{}\n", expected_line(&md), expected_line(&txt)) + &expected_run(&[&md, &txt])
    );
}

/// What `analyze --sentences` prints for `sample.md` without a model: delta 002 M8 criterion 8.
const SAMPLE_WITH_SENTENCES: &str = "\
         tests/fixtures/sample.md: 7 prose spans, 26 words\n\
         \x20 metric                    worst                  at   whole file\n\
         \x20 sentences                 -                      -    4\n\
         \x20 syllables                 -                      -    52\n\
         \x20 complex words             -                      -    7\n\
         \x20 Flesch Reading Ease       31.04                  7:1  31.04\n\
         \x20 Flesch-Kincaid Grade      10.55                  7:1  10.55\n\
         \x20 Gunning Fog               13.37                  7:1  13.37\n\
         \x20 sentence length           13                     7:1  6.50\n\
         \x20 mean dependency distance  absent (no parse)      -    absent (no parse)\n\
         \x20 tree depth                absent (no parse)      -    -\n\
         \x20 subordinate clauses       absent (no parse)      -    -\n\
         \x20 center-embedding          absent (no parse)      -    -\n\
         \x20 nominalization ratio      0.038 (1 of 26 words)  7:1  0.038 (1 of 26 words)\n\
         \x20 passive voice             -                      -    absent (no parse)\n\
         \x20 sentence  words  FRE     FKGL   Fog    nominalizations  flags\n\
         \x20 7:1       13     -21.11  19.43  23.66  1                -\n\
         \x20 9:3       7      103.04  0.63   2.80   0                -\n\
         \x20 10:3      3      34.59   9.18   14.53  0                -\n\
         \x20 12:3      3      62.79   5.25   1.20   0                -\n";

/// The same with `--max-sentence-len 10`: the row 7:1 reads `LongSentence`.
const SAMPLE_WITH_SENTENCES_LONG_LIMIT: &str = "\
         tests/fixtures/sample.md: 7 prose spans, 26 words\n\
         \x20 metric                    worst                  at   whole file\n\
         \x20 sentences                 -                      -    4\n\
         \x20 syllables                 -                      -    52\n\
         \x20 complex words             -                      -    7\n\
         \x20 Flesch Reading Ease       31.04                  7:1  31.04\n\
         \x20 Flesch-Kincaid Grade      10.55                  7:1  10.55\n\
         \x20 Gunning Fog               13.37                  7:1  13.37\n\
         \x20 sentence length           13                     7:1  6.50\n\
         \x20 mean dependency distance  absent (no parse)      -    absent (no parse)\n\
         \x20 tree depth                absent (no parse)      -    -\n\
         \x20 subordinate clauses       absent (no parse)      -    -\n\
         \x20 center-embedding          absent (no parse)      -    -\n\
         \x20 nominalization ratio      0.038 (1 of 26 words)  7:1  0.038 (1 of 26 words)\n\
         \x20 passive voice             -                      -    absent (no parse)\n\
         \x20 sentence  words  FRE     FKGL   Fog    nominalizations  flags\n\
         \x20 7:1       13     -21.11  19.43  23.66  1                LongSentence\n\
         \x20 9:3       7      103.04  0.63   2.80   0                -\n\
         \x20 10:3      3      34.59   9.18   14.53  0                -\n\
         \x20 12:3      3      62.79   5.25   1.20   0                -\n";

/// Given `tests/fixtures/sample.md` and no model
/// When `vernier analyze --sentences tests/fixtures/sample.md` runs
/// Then it prints delta 002 M8 criterion 8's lines exactly, the no-model notice on stderr, exit 0
#[test]
fn analyze_prints_the_samples_sentence_table_exactly() {
    let out = vernier_in_the_crate(&["analyze", "--sentences", "tests/fixtures/sample.md"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), SAMPLE_WITH_SENTENCES);
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        format!("{NO_MODEL}\n")
    );
}

/// Given `sample.md`, no model and `--max-sentence-len 10`
/// When `vernier analyze --sentences` runs on it
/// Then the output is criterion 8's, except that the row 7:1 (13 words) reads `LongSentence`
/// under `flags`: the thresholds reach the rows
#[test]
fn a_long_sentence_limit_flags_its_row() {
    let out = vernier_in_the_crate(&[
        "analyze",
        "--sentences",
        "--max-sentence-len",
        "10",
        "tests/fixtures/sample.md",
    ]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        SAMPLE_WITH_SENTENCES_LONG_LIMIT
    );
}

/// Given `sample.md` and no model
/// When `vernier analyze --sentences --format compact` runs on it
/// Then it prints what the text format prints, the sentence table included (delta 002 M8
/// criterion 2: `text` or `compact`)
#[test]
fn analyze_prints_the_sentence_table_in_compact_too() {
    let args = ["--sentences", "tests/fixtures/sample.md"];
    let text = vernier_in_the_crate(&[&["analyze"], &args[..]].concat());
    let compact = vernier_in_the_crate(&[&["analyze", "--format", "compact"], &args[..]].concat());
    assert_eq!(String::from_utf8_lossy(&text.stdout), SAMPLE_WITH_SENTENCES);
    assert_eq!(compact.stdout, text.stdout);
    assert_eq!(compact.status.code(), Some(0));
}

/// The sentence table the library computes for a file analyzed without a parser, with its
/// newline (delta 002 M8 criterion 2).
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn expected_sentence_table(path: &Path) -> String {
    let source = std::fs::read_to_string(path).unwrap();
    let analysis = analyze(&source, SourceFormat::from_path(path), &THRESHOLDS);
    let units = locate_units(&source, &analysis).unwrap();
    let rows = sentence_rows(&analysis, &units.sentences, &THRESHOLDS);
    format!("{}\n", render_sentences(&rows, SentenceColumns::Surface))
}

/// Where the lines `block` start in `lines` at or after `from`, if they do.
fn find_block(lines: &[&str], block: &[&str], from: usize) -> Option<usize> {
    (from..lines.len()).find(|&at| lines[at..].starts_with(block))
}

/// Given lists of files, some unreadable, in `text` and `compact`, under `worst` and `p90`
/// When `analyze` runs on each list with and without `--sentences`
/// Then each readable file's sentence table follows that file's table directly (the line before
/// it is the file table's last row, `passive voice`), in file order, and taking the tables out
/// leaves exactly the output without `--sentences` (delta 002 M8 criteria 2 and 4)
// why: a test; a missing table is a failure to report, not a typed outcome.
#[allow(clippy::panic)]
#[test]
fn sentence_tables_sit_under_their_files_and_change_nothing_else() {
    let [sample, long, passages, nominal, plain, example] = [
        "sample.md",
        "long.md",
        "passages.md",
        "nominal.md",
        "plain.txt",
        "example.md",
    ]
    .map(fixture);
    let gone = missing();
    let lists: [Vec<&Path>; 4] = [
        vec![&sample],
        vec![&sample, &long],
        vec![&passages, &nominal, &plain],
        vec![&gone, &example, &sample],
    ];
    for list in &lists {
        for format in ["text", "compact"] {
            for aggregate in ["worst", "p90"] {
                let base = ["analyze", "--format", format, "--aggregate", aggregate];
                let without = vernier(&base, list);
                let with = vernier(&[&base[..], &["--sentences"]].concat(), list);
                assert_eq!(with.status.code(), without.status.code());
                let (with, without) = (
                    String::from_utf8_lossy(&with.stdout).into_owned(),
                    String::from_utf8_lossy(&without.stdout).into_owned(),
                );
                let context = format!("{list:?} {format} {aggregate}");
                let lines: Vec<&str> = with.lines().collect();
                let mut kept: Vec<&str> = Vec::new();
                let mut from = 0;
                for path in list.iter().filter(|p| p.exists()) {
                    let table = expected_sentence_table(path);
                    let block: Vec<&str> = table.lines().collect();
                    let Some(at) = find_block(&lines, &block, from) else {
                        panic!("{context}: no table for {}", path.display());
                    };
                    assert!(
                        at > 0 && lines[at - 1].starts_with("  passive voice"),
                        "{context}: {}: {:?}",
                        path.display(),
                        lines.get(at.wrapping_sub(1))
                    );
                    kept.extend(&lines[from..at]);
                    from = at + block.len();
                }
                kept.extend(&lines[from..]);
                assert_eq!(kept.join("\n") + "\n", without, "{context}");
            }
        }
    }
}

/// Given an empty file
/// When `vernier analyze --sentences` runs on it
/// Then the sentence table is the header row alone, the last line of stdout (delta 002 M8
/// criterion 2)
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
#[test]
fn a_file_without_a_sentence_gets_the_header_alone() {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("vernier-empty.md");
    std::fs::write(&path, "").unwrap();
    let out = vernier(&["analyze", "--sentences"], &[&path]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&out.stdout);
    let header = render_sentences(&[], SentenceColumns::Surface);
    assert_eq!(stdout.lines().last(), Some(header.as_str()));
    assert_eq!(header.lines().count(), 1);
}

/// Given a path that does not exist
/// When `vernier analyze` and `vernier check` run on it
/// Then each names the file on stderr and exits 2
#[test]
fn unreadable_file_is_named_and_exits_2() {
    let path = missing();
    for command in ["analyze", "check"] {
        let out = vernier(&[command], &[&path]);
        assert_eq!(out.status.code(), Some(2), "{command}");
        let stderr = String::from_utf8(out.stderr).unwrap();
        assert!(
            stderr.contains(&path.display().to_string()),
            "{command}: {stderr}"
        );
    }
}

/// Given a readable file followed by an unreadable one
/// When `vernier analyze` runs on both
/// Then the readable file is still summarized, the unreadable one is named, and it exits 2
#[test]
fn an_unreadable_file_does_not_hide_the_others() {
    let (md, gone) = (fixture("sample.md"), missing());
    let out = vernier(&["analyze"], &[&md, &gone]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!("{}\n", expected_line(&md))
    );
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains(&gone.display().to_string())
    );
}

/// Given a file that is not UTF-8
/// When `vernier analyze` runs on it
/// Then it counts as unreadable: named on stderr, exit 2
#[test]
fn a_non_utf8_file_is_unreadable() {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join("vernier-latin1.txt");
    std::fs::write(&path, b"caf\xe9\n").unwrap();
    let out = vernier(&["analyze"], &[&path]);
    assert_eq!(out.status.code(), Some(2));
    assert!(
        String::from_utf8(out.stderr)
            .unwrap()
            .contains(&path.display().to_string())
    );
}

/// Given a readable file whose longest sentence has 13 words, and every M5 flag with a
/// sentence limit above that
/// When `vernier check` runs
/// Then it accepts the flags, flags nothing and exits 0
#[test]
fn check_accepts_every_m5_flag_and_passes_without_rules() {
    let out = vernier(
        &[
            "check",
            "--format",
            "compact",
            "--max-sentence-len",
            "30",
            "--max-mdd",
            "2.0",
            "--max-tree-depth",
            "3",
            "--max-clauses",
            "1",
        ],
        &[&fixture("sample.md")],
    );
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The notice `vernier` prints once per run without a model (M3b criterion 5).
const NO_MODEL: &str = "vernier: no --model-path given; syntactic metrics skipped";

/// Given two readable files and no `--model-path`
/// When `vernier analyze` and `vernier check --format compact` run on both
/// Then stderr holds the no-model notice exactly once, stdout is the surface output (with
/// `analyze`'s run block, delta 001 M7 criterion 5), and the exit code is judged on surface rules
#[test]
fn no_model_prints_one_notice_and_keeps_stdout() {
    let (md, long) = (fixture("sample.md"), fixture("long.md"));
    let out = vernier(&["analyze"], &[&md, &long]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!("{}\n{}\n", expected_line(&md), expected_line(&long))
            + &expected_run(&[&md, &long])
    );
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        format!("{NO_MODEL}\n")
    );
    let out = vernier(&["check", "--format", "compact"], &[&md, &long]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(&out.stderr),
        format!("{NO_MODEL}\n")
    );
}

/// A usable `config.json` for a model directory whose other files are fakes.
const CONFIG: &str = r#"{
    "max_position_embeddings": 514,
    "pad_token_id": 1,
    "id2label": {"0": "-|_|dep", "1": "NOUN|_|nsubj", "2": "VERB|_|root", "3": "X|_|goeswith"}
}"#;

/// A usable word-level `tokenizer.json` with `<s>`, `</s>` and `<mask>`.
const TOKENIZER: &str = r#"{"version": "1.0", "truncation": null, "padding": null,
    "added_tokens": [], "normalizer": null, "pre_tokenizer": {"type": "Whitespace"},
    "post_processor": null, "decoder": null,
    "model": {"type": "WordLevel", "unk_token": "[UNK]",
              "vocab": {"<s>": 0, "[UNK]": 1, "</s>": 2, "<mask>": 3}}}"#;

/// A fresh model directory named `name` holding `files` (relative path, contents).
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn model_dir(name: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("cli-model-{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("onnx")).unwrap();
    for (path, contents) in files {
        std::fs::write(dir.join(path), contents).unwrap();
    }
    dir
}

/// Runs `vernier` with `ORT_DYLIB_PATH` set to `runtime`.
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn vernier_with_runtime(args: &[&str], runtime: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vernier"))
        .args(args)
        .arg(fixture("sample.md"))
        .env("ORT_DYLIB_PATH", runtime)
        .output()
        .unwrap()
}

/// Asserts that every command in every format, with `--model-path dir` and the runtime
/// `runtime`, exits 2, prints nothing on stdout and names `named` on stderr.
fn assert_load_fails(dir: &Path, runtime: &Path, named: &Path) {
    let dir = dir.display().to_string();
    for command in ["analyze", "check"] {
        for format in ["text", "compact", "json"] {
            let args = [command, "--format", format, "--model-path", &dir];
            let out = vernier_with_runtime(&args, runtime);
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(2), "{command} {format}: {stderr}");
            assert!(out.stdout.is_empty(), "{command} {format}");
            let expected = format!("vernier: cannot load the model {dir}: ");
            assert!(
                stderr.starts_with(&expected),
                "{command} {format}: {stderr}"
            );
            let named = named.display().to_string();
            assert!(stderr.contains(&named), "{command} {format}: {stderr}");
        }
    }
}

/// Given `--model-path` naming a directory that does not exist
/// When `vernier analyze` and `vernier check` run in each format
/// Then each names the directory on stderr, processes no file and exits 2 (M3b 6, M5 2)
#[test]
fn a_missing_model_is_named_and_exits_2() {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-model-none");
    assert_load_fails(&dir, &dir.join("libonnxruntime.so"), &dir);
}

/// Given `--model-path` naming a path that does not exist, and one naming a regular file
/// When `vernier check` runs with each
/// Then stderr is exactly one line naming the path and the cause, `<path> does not exist` for
/// the first and `<path> is not a directory` for the second, and it exits 2 without output
/// (M3b 6)
#[test]
fn a_missing_or_non_directory_model_path_names_its_cause() {
    let gone = Path::new(env!("CARGO_TARGET_TMPDIR")).join("cli-model-none");
    let file = fixture("sample.md");
    for (path, cause) in [(&gone, "does not exist"), (&file, "is not a directory")] {
        let path = path.display().to_string();
        let out = vernier_with_runtime(
            &["check", "--model-path", &path, "x.md"],
            Path::new("no-such-lib.so"),
        );
        assert_eq!(out.status.code(), Some(2), "{path}");
        assert!(out.stdout.is_empty(), "{path}");
        assert_eq!(
            String::from_utf8(out.stderr).unwrap(),
            format!("vernier: cannot load the model {path}: {path} {cause}\n")
        );
    }
}

/// Given a model directory without `tokenizer.json`, and a runtime library that does not exist
/// When `vernier` runs with it
/// Then stderr names `tokenizer.json` (the files are checked before the runtime) and it exits 2
#[test]
fn a_model_without_its_tokenizer_is_named_and_exits_2() {
    let dir = model_dir(
        "no-tokenizer",
        &[("config.json", CONFIG), ("onnx/model.onnx", "not a model")],
    );
    assert_load_fails(
        &dir,
        &dir.join("no-such-lib.so"),
        &dir.join("tokenizer.json"),
    );
}

/// Given a model whose `max_position_embeddings` is `pad_token_id` + 4 (a limit of 0 subword
/// pieces), with every other file present and a runtime library that does not exist
/// When `vernier` runs with it
/// Then stderr names `config.json` as unusable, no file is processed and it exits 2 (M3b 1, 6)
#[test]
fn a_model_without_room_for_a_piece_is_named_and_exits_2() {
    let config = CONFIG.replace("514", "5");
    let dir = model_dir(
        "no-room",
        &[
            ("config.json", &config),
            ("tokenizer.json", TOKENIZER),
            ("onnx/model.onnx", "not a model"),
        ],
    );
    assert_load_fails(&dir, &dir.join("no-such-lib.so"), &dir.join("config.json"));
}

/// A shared library other than ONNX Runtime: one this test process has loaded (Linux), else a
/// file that is not a library at all.
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn other_library(dir: &Path) -> PathBuf {
    let maps = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
    let loaded = maps
        .lines()
        .filter_map(|line| line.split_whitespace().nth(5))
        .find(|path| path.contains("/libc.so"));
    loaded.map_or_else(
        || {
            let fake = dir.join("not-a-library.so");
            std::fs::write(&fake, "not a library").unwrap();
            fake
        },
        PathBuf::from,
    )
}

/// Given a model directory with all three files, and `ORT_DYLIB_PATH` naming a library that does
/// not exist, then one that is not ONNX Runtime
/// When `vernier` runs with it
/// Then stderr names the library, it exits 2 and it does not panic
#[test]
fn an_unloadable_runtime_is_named_and_exits_2() {
    let dir = model_dir(
        "fake",
        &[
            ("config.json", CONFIG),
            ("tokenizer.json", TOKENIZER),
            ("onnx/model.onnx", "not a model"),
        ],
    );
    let missing = dir.join("no-such-libonnxruntime.so");
    assert_load_fails(&dir, &missing, &missing);
    let other = other_library(&dir);
    assert_load_fails(&dir, &other, &other);
}

/// Runs `vernier check` and returns its exit code and stdout.
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn check(args: &[&str], files: &[&Path]) -> (Option<i32>, String) {
    let out = vernier(&[&["check"], args].concat(), files);
    (out.status.code(), String::from_utf8(out.stdout).unwrap())
}

/// Given a file with one 30-word sentence, starting on line 3, column 20
/// When `vernier check --format compact` runs with the default limit of 25 words
/// Then it prints that sentence's position and LongSentence on stdout and exits 1
#[test]
fn check_flags_a_long_sentence_and_exits_1() {
    let path = fixture("long.md");
    assert_eq!(
        check(&["--format", "compact"], &[&path]),
        (
            Some(1),
            format!(
                "{}:3:20: CognitiveOverload: LongSentence: sentence has 30 words (max 25)\n",
                path.display()
            )
        )
    );
}

/// Given the file with one 30-word sentence
/// When `vernier check` runs with the default `text` format
/// Then it prints one `warning[CognitiveOverload]` diagnostic at 3:20 showing the whole line, with
/// the words and LongSentence and the syntactic metrics absent (no parse), then LongSentence's
/// advice as the one `= help:` line, and exits 1
#[test]
fn check_prints_a_cognitive_overload_diagnostic() {
    let path = fixture("long.md");
    let (code, stdout) = check(&[], &[&path]);
    assert_eq!(code, Some(1));
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(
        lines[0],
        "warning[CognitiveOverload]: Sentence exceeds human working-memory capacity"
    );
    assert_eq!(lines[1].trim(), format!("--> {}:3:20", path.display()));
    let source_line = std::fs::read_to_string(&path)
        .unwrap()
        .lines()
        .nth(2)
        .unwrap()
        .to_owned();
    assert!(lines.iter().any(|l| l.ends_with(&source_line)), "{stdout}");
    let listed: Vec<&str> = lines.iter().map(|l| l.trim()).collect();
    assert!(
        listed.contains(&"- words: 30 (LongSentence, max 25)"),
        "{stdout}"
    );
    assert!(
        listed.contains(&"- mean dependency distance: absent (no parse)"),
        "{stdout}"
    );
    let helps: Vec<&str> = listed
        .iter()
        .copied()
        .filter(|l| l.starts_with("= help:"))
        .collect();
    assert_eq!(
        helps,
        ["= help: Split the sentence into shorter ones."],
        "{stdout}"
    );
}

/// Given a sentence that starts at line 1, column 15 and is hard-wrapped over three lines
/// When `vernier check --max-sentence-len 5` runs
/// Then the diagnostic points at 1:15, opens the underline under column 15 of line 1 and
/// closes it on line 3
#[test]
fn check_underlines_a_hard_wrapped_sentence() {
    let path = fixture("wrapped.md");
    let (code, stdout) = check(&["--max-sentence-len", "5"], &[&path]);
    assert_eq!(code, Some(1));
    let lines: Vec<&str> = stdout.lines().collect();
    assert_eq!(lines[1].trim(), format!("--> {}:1:15", path.display()));
    let first = lines
        .iter()
        .position(|l| l.ends_with("Short opener. This sentence is"))
        .unwrap();
    let text_at = lines[first].len() - "Short opener. This sentence is".len();
    let opening = lines[first + 1];
    assert!(opening.trim_end().ends_with('^'), "{stdout}");
    assert_eq!(opening.trim_end().len() - 1, text_at + 14, "{stdout}");
    let last = lines
        .iter()
        .position(|l| l.ends_with("of the file until it ends."))
        .unwrap();
    let closing = lines[last + 1].trim();
    assert!(
        closing.starts_with("| |_") && closing.ends_with('^'),
        "{stdout}"
    );
}

/// Given a sentence hard-wrapped over the 14 lines 3 to 16 of `tall.md`, after a first paragraph
/// When `vernier check --max-sentence-len 5` runs
/// Then the diagnostic shows every one of those lines, each with its line number and whole text,
/// folds none away (`...`), shows no line outside the sentence, and closes the underline after
/// line 16 (M5 criterion 1: "over all its lines")
#[test]
fn check_shows_every_line_of_a_tall_sentence() {
    let path = fixture("tall.md");
    let source = std::fs::read_to_string(&path).unwrap();
    let (code, stdout) = check(&["--max-sentence-len", "5"], &[&path]);
    assert_eq!(code, Some(1));
    assert_eq!(
        stdout.lines().nth(1).map(str::trim),
        Some(format!("--> {}:3:15", path.display()).as_str())
    );
    let numbered: Vec<usize> = stdout
        .lines()
        .filter_map(|l| l.split_once(" |").and_then(|(n, _)| n.trim().parse().ok()))
        .collect();
    assert_eq!(numbered, (3..=16).collect::<Vec<_>>(), "{stdout}");
    for (n, text) in source.lines().enumerate().skip(2) {
        let shown = stdout
            .lines()
            .find(|l| l.trim_start().starts_with(&format!("{} |", n + 1)));
        assert!(shown.is_some_and(|l| l.ends_with(text)), "{n}: {stdout}");
    }
    assert!(!stdout.lines().any(|l| l.starts_with("...")), "{stdout}");
    let last = stdout
        .lines()
        .position(|l| l.trim_start().starts_with("16 |"))
        .unwrap();
    let closing = stdout.lines().nth(last + 1).unwrap().trim();
    assert!(
        closing.starts_with("| |_") && closing.ends_with('^'),
        "{stdout}"
    );
}

/// Given the file with a long sentence
/// When `vernier check` writes to a pipe, with `NO_COLOR` unset and set
/// Then the output holds no escape codes
#[test]
fn check_writes_no_escape_codes_off_a_terminal() {
    for no_color in [None, Some("1")] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_vernier"));
        command
            .arg("check")
            .arg(fixture("long.md"))
            .env_remove("NO_COLOR");
        if let Some(value) = no_color {
            command.env("NO_COLOR", value);
        }
        let out = command.output().unwrap();
        assert_eq!(out.status.code(), Some(1));
        assert!(!out.stdout.contains(&0x1b), "{no_color:?}");
        assert!(
            out.stdout.starts_with(b"warning[CognitiveOverload]"),
            "{no_color:?}"
        );
    }
}

/// Given the file with one 30-word sentence
/// When `vernier check --format compact` runs
/// Then it prints one `path:line:col: CognitiveOverload: message` line for that sentence and exits 1
#[test]
fn check_compact_prints_one_line_per_flagged_sentence() {
    let path = fixture("long.md");
    assert_eq!(
        check(&["--format", "compact"], &[&path]),
        (
            Some(1),
            format!(
                "{}:3:20: CognitiveOverload: LongSentence: sentence has 30 words (max 25)\n",
                path.display()
            )
        )
    );
}

/// Given the file with one 30-word sentence
/// When `vernier check --format compact` runs with `--max-sentence-len` 29, then 30
/// Then 29 flags it and exits 1, while 30 flags nothing and exits 0
#[test]
fn max_sentence_len_raises_the_bar() {
    let path = fixture("long.md");
    let (code, stdout) = check(
        &["--format", "compact", "--max-sentence-len", "29"],
        &[&path],
    );
    assert_eq!(code, Some(1));
    assert!(
        stdout.ends_with("LongSentence: sentence has 30 words (max 29)\n"),
        "{stdout}"
    );
    assert_eq!(
        check(
            &["--format", "compact", "--max-sentence-len", "30"],
            &[&path]
        ),
        (Some(0), String::new())
    );
}

/// Given the sample file, whose longest sentence has 13 words
/// When `vernier check` runs with the default limit of 25
/// Then it flags nothing and exits 0
#[test]
fn check_on_sample_exits_0() {
    assert_eq!(
        check(&[], &[&fixture("sample.md")]),
        (Some(0), String::new())
    );
}

/// `check`'s text for the file at `path` (relative to the crate) under the default thresholds
/// without a model: each diagnostic as `render_text` writes it without color, then an empty line.
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn diagnostics_text(path: &str) -> String {
    let source = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap();
    let file = analyze(&source, SourceFormat::Markdown, &THRESHOLDS);
    diagnostics(&source, &file, &THRESHOLDS)
        .unwrap()
        .iter()
        .map(|d| format!("{}\n\n", render_text(path, &source, d, Style::Plain)))
        .collect()
}

/// Given `tests/fixtures/long.md` (one 30-word sentence at 3:20) and no model
/// When `vernier check tests/fixtures/long.md` runs from the crate's directory
/// Then after its diagnostic and the empty line it prints the file line naming the worst
/// sentence length, its position and the maximum 25, then an empty line, and exits 1
/// (M7 criterion 6)
#[test]
fn check_names_the_worst_broken_rule_after_the_diagnostics() {
    let path = "tests/fixtures/long.md";
    let out = vernier_in_the_crate(&["check", path]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!(
            "{}{path}: worst sentence length 30 at 3:20 (max 25)\n\n",
            diagnostics_text(path)
        )
    );
}

/// Given `tests/fixtures/long.md` (flagged) and `tests/fixtures/nominal.md` (14 words, no
/// diagnostic) and no model
/// When `vernier check` runs on both, in that order, from the crate's directory
/// Then it prints long.md's diagnostic, its file line and an empty line, nothing for nominal.md,
/// and last the run line without an empty line after it; it exits 1 with the no-model notice
/// (M7 criterion 10)
#[test]
fn check_counts_a_file_without_a_diagnostic_toward_the_run() {
    let long = "tests/fixtures/long.md";
    let out = vernier_in_the_crate(&["check", long, "tests/fixtures/nominal.md"]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!(
            "{}tests/fixtures/long.md: worst sentence length 30 at 3:20 (max 25)\n\
             \n\
             run: worst sentence length 30 at tests/fixtures/long.md:3:20 (max 25)\n",
            diagnostics_text(long)
        )
    );
    assert_eq!(
        String::from_utf8(out.stderr).unwrap(),
        format!("{NO_MODEL}\n")
    );
}

/// Given `tests/fixtures/long.md` and `tests/fixtures/passages.md` (each with a 30-word
/// sentence) and no model
/// When `vernier check` runs on both from the crate's directory
/// Then each file's diagnostics are followed by its file line and an empty line, and the run
/// line names the earlier file's sentence on the tie, with its path, last (M7 criterion 8)
#[test]
fn check_prints_each_files_line_and_the_run_line() {
    let (long, passages) = ("tests/fixtures/long.md", "tests/fixtures/passages.md");
    let out = vernier_in_the_crate(&["check", long, passages]);
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        format!(
            "{}{long}: worst sentence length 30 at 3:20 (max 25)\n\n\
             {}{passages}: worst sentence length 30 at 9:1 (max 25)\n\n\
             run: worst sentence length 30 at tests/fixtures/long.md:3:20 (max 25)\n",
            diagnostics_text(long),
            diagnostics_text(passages)
        )
    );
}

/// Given `tests/fixtures/long.md` and `tests/fixtures/nominal.md` (14 words, whose worst
/// sentence is 14 words long) and `--max-sentence-len 10`
/// When `vernier check` runs on both from the crate's directory
/// Then each file line and the run line name the maximum the command line gave, 10, as the
/// diagnostic does, not the default 25 (M7 criteria 6 and 7)
#[test]
fn check_lines_name_the_thresholds_the_command_line_gave() {
    let out = vernier_in_the_crate(&[
        "check",
        "--max-sentence-len",
        "10",
        "tests/fixtures/long.md",
        "tests/fixtures/nominal.md",
    ]);
    assert_eq!(out.status.code(), Some(1));
    let stdout = String::from_utf8(out.stdout).unwrap();
    let lines: Vec<&str> = stdout.lines().collect();
    assert!(
        lines.contains(&"tests/fixtures/long.md: worst sentence length 30 at 3:20 (max 10)"),
        "{stdout}"
    );
    assert!(
        lines.contains(&"tests/fixtures/nominal.md: worst sentence length 14 at 1:1 (max 10)"),
        "{stdout}"
    );
    assert_eq!(
        lines.last(),
        Some(&"run: worst sentence length 30 at tests/fixtures/long.md:3:20 (max 10)")
    );
    assert!(!stdout.contains("(max 25)"), "{stdout}");
}

/// Given `tests/fixtures/passages.md` named twice (30 sentences pooled, the longest 30 words,
/// the 27th shortest, rank ceil(0.9 * 30), 11 words)
/// When `vernier analyze --aggregate p90` runs on it
/// Then the run block is headed `p90` and its sentence length is the pooled p90, 11, at the
/// first file's unit, not the worst, 30 (M7 criterion 2 for criterion 5)
#[test]
fn analyze_p90_run_block_reads_the_pooled_p90() {
    let passages = "tests/fixtures/passages.md";
    let out = vernier_in_the_crate(&["analyze", "--aggregate", "p90", passages, passages]);
    assert_eq!(out.status.code(), Some(0));
    let stdout = String::from_utf8(out.stdout).unwrap();
    let (_, run) = stdout.split_once("run: 2 files").unwrap();
    let rows: Vec<Vec<&str>> = run
        .lines()
        .skip(1)
        .map(|l| l.split_whitespace().collect())
        .collect();
    assert_eq!(rows[0], ["metric", "p90", "at", "whole", "run"]);
    let length = rows
        .iter()
        .find(|r| r.starts_with(&["sentence", "length"]))
        .unwrap();
    assert_eq!(
        length[..],
        [
            "sentence",
            "length",
            "11",
            "tests/fixtures/passages.md:3:82",
            "8.47"
        ]
    );
}

/// Given the sample file and the plain-text file, neither breaking a rule
/// When `vernier check` runs on both
/// Then it prints nothing, neither file lines nor a run line, and exits 0 (M7 criterion 7)
#[test]
fn check_prints_no_run_line_without_a_file_line() {
    assert_eq!(
        check(&[], &[&fixture("sample.md"), &fixture("plain.txt")]),
        (Some(0), String::new())
    );
}

/// Given the long-sentence file and a missing file
/// When `vernier check` runs on both
/// Then one file is reported, so no line starts `run:`, and it exits 2 (M7 criterion 7)
#[test]
fn check_prints_no_run_line_for_one_reported_file() {
    let (code, stdout) = check(&[], &[&fixture("long.md"), &missing()]);
    assert_eq!(code, Some(2));
    assert!(
        !stdout.lines().any(|line| line.starts_with("run:")),
        "{stdout}"
    );
}

/// Given the long-sentence file and `nominal.md` (no diagnostic)
/// When `vernier check --format compact` runs on both
/// Then it prints long.md's one compact line and neither a file line nor a run line (the
/// delta's Non-Goal on `compact`)
#[test]
fn check_compact_prints_no_file_or_run_line() {
    let long = fixture("long.md");
    let (code, stdout) = check(&["--format", "compact"], &[&long, &fixture("nominal.md")]);
    assert_eq!(code, Some(1));
    let (_, alone) = check(&["--format", "compact"], &[&long]);
    assert_eq!(alone.lines().count(), 1, "{alone}");
    assert_eq!(stdout, alone);
}

/// Given the sample file and a limit of 10 words
/// When `vernier check --format compact` runs
/// Then exactly its 13-word sentence (line 7, column 1) is flagged and it exits 1
#[test]
fn check_flags_the_samples_13_word_sentence_over_a_limit_of_10() {
    let path = fixture("sample.md");
    assert_eq!(
        check(
            &["--format", "compact", "--max-sentence-len", "10"],
            &[&path]
        ),
        (
            Some(1),
            format!(
                "{}:7:1: CognitiveOverload: LongSentence: sentence has 13 words (max 10)\n",
                path.display()
            )
        )
    );
}

/// Given a file with a long sentence and a file that cannot be read
/// When `vernier check` runs on both
/// Then the long sentence is still flagged, and the unreadable file wins: exit 2
#[test]
fn an_unreadable_file_wins_over_a_flag() {
    let (code, stdout) = check(&[], &[&fixture("long.md"), &missing()]);
    assert_eq!(code, Some(2));
    assert!(stdout.contains("LongSentence"), "{stdout}");
}

/// Runs `vernier` and parses its stdout as one JSON document.
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn json(args: &[&str], files: &[&Path]) -> (Option<i32>, serde_json::Value) {
    let out = vernier(args, files);
    let stdout = String::from_utf8(out.stdout).unwrap();
    (out.status.code(), serde_json::from_str(&stdout).unwrap())
}

/// Given the long-sentence file and the sample file
/// When `vernier check --format json` runs on both
/// Then stdout is one document (schema_version 2) listing both files in order, the long
/// sentence's diagnostic at the position compact prints, the sample without diagnostics, and it
/// exits 1
#[test]
fn json_is_one_document_for_all_files() {
    let (long, sample) = (fixture("long.md"), fixture("sample.md"));
    let (code, value) = json(&["check", "--format", "json"], &[&long, &sample]);
    assert_eq!(code, Some(1));
    assert_eq!(value["schema_version"], 2);
    let files = value["files"].as_array().unwrap();
    assert_eq!(files.len(), 2);
    assert_eq!(files[0]["path"], long.display().to_string());
    assert_eq!(files[1]["path"], sample.display().to_string());
    let d = &files[0]["diagnostics"][0];
    let (_, compact) = check(&["--format", "compact"], &[&long]);
    let position = format!("{}:{}:{}:", long.display(), d["line"], d["column"]);
    assert!(compact.starts_with(&position), "{compact} vs {position}");
    assert_eq!(
        files[1]["diagnostics"],
        serde_json::Value::Array(Vec::new())
    );
    assert_eq!(files[1]["metrics"]["sentences"], 4);
}

/// Given `tests/fixtures/long.md` (one passage, from 3:1 to 5:22)
/// When `vernier analyze --format json` runs on it
/// Then its FKGL is the delta's illustration, worst and whole file 6.122702702702707 from 3:1 to
/// 5:22 (M6 criterion 7)
#[test]
fn analyze_json_prints_the_long_fixtures_fkgl_object() {
    let (code, value) = json(&["analyze", "--format", "json"], &[&fixture("long.md")]);
    assert_eq!(code, Some(0));
    assert_eq!(
        value["files"][0]["metrics"]["flesch_kincaid_grade"],
        serde_json::json!({
            "worst": 6.122702702702707,
            "line": 3,
            "column": 1,
            "end_line": 5,
            "end_column": 22,
            "whole_file": 6.122702702702707
        })
    );
}

/// Given `long.md` and `passages.md`
/// When `vernier analyze --format json` runs on both, with each aggregate, and `check --format
/// json` on `long.md` alone
/// Then `run` holds 2 files, the run's sentence length 30 at long.md 3:20 with its path and the
/// whole run's 164/18, the FKGL passage in passages.md ending at 11:20, the same object keyed
/// `p90` under `--aggregate p90`; one file's document has `run` null and `aggregate` `worst`
/// (W10, M7 criterion 4)
#[test]
fn analyze_json_holds_the_run_of_two_files() {
    let (long, passages) = (fixture("long.md"), fixture("passages.md"));
    let (code, value) = json(&["analyze", "--format", "json"], &[&long, &passages]);
    assert_eq!(code, Some(0));
    let run = &value["run"];
    assert_eq!(run["files"], 2);
    let length = |key: &str| {
        serde_json::json!({
            key: 30,
            "path": long.display().to_string(),
            "line": 3,
            "column": 20,
            "whole_run": 164.0 / 18.0
        })
    };
    assert_eq!(run["metrics"]["sentence_length"], length("worst"));
    let fkgl = &run["metrics"]["flesch_kincaid_grade"];
    assert_eq!(fkgl["path"], passages.display().to_string());
    assert_eq!(
        (&fkgl["end_line"], &fkgl["end_column"]),
        (&serde_json::json!(11), &serde_json::json!(20))
    );
    let (_, p90) = json(
        &["analyze", "--format", "json", "--aggregate", "p90"],
        &[&long, &passages],
    );
    assert_eq!(p90["run"]["metrics"]["sentence_length"], length("p90"));
    let (_, one) = json(&["check", "--format", "json"], &[&long]);
    assert_eq!(one["run"], serde_json::Value::Null);
    assert_eq!(one["aggregate"], "worst");
}

/// Given the long-sentence file and the sample file
/// When `vernier check --format json` runs on both
/// Then its document holds their run as analyze's does: `run.files` 2, under `aggregate`
/// `worst` (M7 criterion 4)
#[test]
fn check_json_holds_the_run_of_two_files() {
    let (long, sample) = (fixture("long.md"), fixture("sample.md"));
    let (code, value) = json(&["check", "--format", "json"], &[&long, &sample]);
    assert_eq!(code, Some(1));
    assert_eq!(value["run"]["files"], 2);
    assert_eq!(value["aggregate"], "worst");
}

/// Given the long-sentence file, the sample file and a missing file
/// When `analyze` and `check` run with `--format json`
/// Then analyze exits 0 even with a diagnostic, check exits 1 on the long file and 0 on the
/// sample, and a missing file makes it exit 2 while the document lists the readable files
#[test]
fn json_exit_codes_follow_the_command() {
    let (long, sample, gone) = (fixture("long.md"), fixture("sample.md"), missing());
    let (code, value) = json(&["analyze", "--format", "json"], &[&long]);
    assert_eq!(code, Some(0));
    assert_eq!(
        value["files"][0]["diagnostics"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(json(&["check", "--format", "json"], &[&sample]).0, Some(0));
    assert_eq!(json(&["check", "--format", "json"], &[&long]).0, Some(1));
    let (code, value) = json(&["check", "--format", "json"], &[&long, &gone]);
    assert_eq!(code, Some(2));
    assert_eq!(value["files"].as_array().map(Vec::len), Some(1));
}

/// Given the sample file
/// When `vernier analyze` runs with `--format compact`
/// Then it prints the same table as the text format
#[test]
fn analyze_prints_the_table_in_compact_too() {
    let path = fixture("sample.md");
    let text = vernier(&["analyze"], &[&path]).stdout;
    let compact = vernier(&["analyze", "--format", "compact"], &[&path]).stdout;
    assert_eq!(
        String::from_utf8(compact).unwrap(),
        String::from_utf8(text).unwrap()
    );
}

/// Runs `vernier` with its stdout on a pipe whose read end is already closed, so every write to
/// stdout fails (a broken pipe, as under `| head -1`).
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn vernier_into_a_closed_pipe(args: &[&str], files: &[&Path]) -> Output {
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    Command::new(env!("CARGO_BIN_EXE_vernier"))
        .args(args)
        .args(files)
        .stdout(writer)
        .output()
        .unwrap()
}

/// Given the long-sentence file, which every command and format writes something for, and a
/// stdout whose reader has gone
/// When `analyze` and `check` run in each format
/// Then each exits 2 without panicking, and says so besides the no-model notice in exactly one
/// stderr line, `vernier: cannot write to stdout: <cause>` (M5 2)
#[test]
fn a_closed_stdout_exits_2_without_a_panic() {
    let long = fixture("long.md");
    let broken_pipe = std::io::Error::from_raw_os_error(EPIPE);
    let expected = format!("vernier: cannot write to stdout: {broken_pipe}");
    for command in ["analyze", "check"] {
        for format in ["text", "compact", "json"] {
            let out = vernier_into_a_closed_pipe(&[command, "--format", format], &[&long, &long]);
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(2), "{command} {format}: {stderr}");
            assert!(!stderr.contains("panicked"), "{command} {format}: {stderr}");
            let others: Vec<&str> = stderr.lines().filter(|line| *line != NO_MODEL).collect();
            assert_eq!(others, [expected.as_str()], "{command} {format}");
        }
    }
}

/// Linux's `EPIPE`: the error of a write to a pipe whose reader has gone.
const EPIPE: i32 = 32;

/// A stderr whose every write fails: a pipe whose reader has gone, and `/dev/full`.
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn failing_stderrs() -> [(&'static str, Stdio); 2] {
    let (reader, writer) = std::io::pipe().unwrap();
    drop(reader);
    let full = std::fs::OpenOptions::new()
        .write(true)
        .open("/dev/full")
        .unwrap();
    [("closed pipe", writer.into()), ("/dev/full", full.into())]
}

/// Given a missing file, or the long-sentence file for `check`, and a stderr that refuses every
/// write (a pipe whose reader has gone, or `/dev/full`)
/// When `check`, `check --format json` and `analyze` run on it
/// Then none panics (exit 101): each exits with the code the other clauses give, 2 for the
/// missing file and 1 for the flagged one, and JSON still lists no file (M5 2)
#[test]
fn a_failed_stderr_write_keeps_the_exit_code() {
    let (gone, long) = (missing(), fixture("long.md"));
    let runs: [(&[&str], &Path, i32); 4] = [
        (&["check"], &gone, 2),
        (&["check", "--format", "json"], &gone, 2),
        (&["analyze"], &gone, 2),
        (&["check"], &long, 1),
    ];
    for (args, file, expected) in runs {
        for (stderr, sink) in failing_stderrs() {
            let out = Command::new(env!("CARGO_BIN_EXE_vernier"))
                .args(args)
                .arg(file)
                .stderr(sink)
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(expected), "{args:?} {stderr}");
            if args.contains(&"json") {
                let doc: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
                assert_eq!(doc["files"], serde_json::json!([]), "{stderr}");
            }
        }
    }
}

/// Given the long-sentence file, and stdout and stderr each closed (`>&-`, `2>&-`) rather than a
/// pipe whose reader has gone
/// When `check` runs on it in each format
/// Then it exits 1 as with a working stdout: the standard library reopens a closed standard
/// descriptor on `/dev/null`, so a closed descriptor reads as `/dev/null` (M5 2)
#[test]
fn a_closed_descriptor_reads_as_dev_null() {
    let long = fixture("long.md");
    for format in ["text", "compact", "json"] {
        for closed in [">&-", "2>&-", ">&- 2>&-"] {
            let out = Command::new("sh")
                .arg("-c")
                .arg(format!("exec \"$0\" \"$@\" {closed}"))
                .arg(env!("CARGO_BIN_EXE_vernier"))
                .args(["check", "--format", format])
                .arg(&long)
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(1), "{format} {closed}");
        }
    }
}

/// A stdout whose every write fails: a pipe whose reader has gone, and `/dev/full`, each with the
/// cause a write to it gives.
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn failing_stdouts() -> [(std::io::Error, Stdio); 2] {
    let [(_, pipe), (_, full)] = failing_stderrs();
    [
        (std::io::Error::from_raw_os_error(EPIPE), pipe),
        (std::io::Error::from_raw_os_error(ENOSPC), full),
    ]
}

/// Linux's `ENOSPC`: the error of a write to `/dev/full`.
const ENOSPC: i32 = 28;

/// The command lines on which clap shows its help or the version on stdout.
const HELP_AND_VERSION: [&[&str]; 8] = [
    &["--help"],
    &["-h"],
    &["check", "--help"],
    &["analyze", "-h"],
    &["help"],
    &["help", "check"],
    &["--version"],
    &["-V"],
];

/// Given each command line that shows the help or the version, and a stdout that refuses every
/// write (a pipe whose reader has gone, or `/dev/full`)
/// When `vernier` runs with it
/// Then it exits 2 without a panic and says so in exactly one stderr line,
/// `vernier: cannot write to stdout: <cause>` (M5 2)
#[test]
fn help_or_version_into_a_failed_stdout_exits_2() {
    for args in HELP_AND_VERSION {
        for (cause, sink) in failing_stdouts() {
            let out = Command::new(env!("CARGO_BIN_EXE_vernier"))
                .args(args)
                .stdout(sink)
                .output()
                .unwrap();
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(2), "{args:?} {cause}: {stderr}");
            assert_eq!(
                stderr,
                format!("vernier: cannot write to stdout: {cause}\n"),
                "{args:?}"
            );
        }
    }
}

/// Given each command line that shows the help or the version, and a working stdout (a pipe)
/// When `vernier` runs with it, with `CLICOLOR_FORCE` unset and set to 1
/// Then it exits 0 with clap's rendering of it on stdout, uncoloured off a terminal and in clap's
/// colours where anstream's choice (the one clap's own printing makes) forces them, and nothing
/// on stderr (M5 8)
#[test]
fn help_or_version_is_clap_s_text() {
    for args in HELP_AND_VERSION {
        let rendered = Cli::try_parse_from([&["vernier"], args].concat())
            .unwrap_err()
            .render();
        for (force, expected) in [
            (None, rendered.to_string()),
            (Some("1"), rendered.ansi().to_string()),
        ] {
            let mut command = Command::new(env!("CARGO_BIN_EXE_vernier"));
            command.args(args).env_remove("CLICOLOR_FORCE");
            if let Some(value) = force {
                command.env("CLICOLOR_FORCE", value);
            }
            let out = command.output().unwrap();
            assert_eq!(out.status.code(), Some(0), "{args:?} {force:?}");
            assert_eq!(
                String::from_utf8(out.stdout).unwrap(),
                expected,
                "{args:?} {force:?}"
            );
            assert!(out.stderr.is_empty(), "{args:?} {force:?}");
        }
    }
}

/// Given command lines clap refuses, and a stderr that works (a pipe) or refuses every write
/// When `vernier` runs with each
/// Then it exits 2 without a panic, and a working stderr holds clap's rendering of the error,
/// uncoloured off a terminal (M5 2)
#[test]
fn a_usage_error_is_clap_s_text_on_stderr() {
    for args in USAGE_ERRORS {
        let out = vernier(args, &[]);
        let rendered = Cli::try_parse_from([&["vernier"], args].concat())
            .unwrap_err()
            .render()
            .to_string();
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert_eq!(String::from_utf8(out.stderr).unwrap(), rendered, "{args:?}");
        for (stderr, sink) in failing_stderrs() {
            let out = Command::new(env!("CARGO_BIN_EXE_vernier"))
                .args(args)
                .stderr(sink)
                .output()
                .unwrap();
            assert_eq!(out.status.code(), Some(2), "{args:?} {stderr}");
            assert!(out.stdout.is_empty(), "{args:?} {stderr}");
        }
    }
}

/// Command lines clap refuses (`vernier` alone shows the help on stderr, as a usage error).
const USAGE_ERRORS: [&[&str]; 5] = [
    &["check"],
    &["check", "--format", "xml", "x.md"],
    &["check", "--max-mdd", "0", "x.md"],
    &["analyze", "--no-such-flag", "x.md"],
    &[],
];

/// Given command lines clap refuses: a command without files, an unknown format, a `--max-mdd`
/// of 0, an unknown flag, no command
/// When `vernier` runs with each
/// Then it exits 2, prints nothing on stdout and says why on stderr (M5 2)
#[test]
fn a_usage_error_exits_2() {
    let sample = fixture("sample.md");
    let sample = sample.to_str().unwrap_or_default();
    for args in [
        vec!["check"],
        vec!["analyze"],
        vec!["check", "--format", "xml", sample],
        vec!["check", "--max-mdd", "0", sample],
        vec!["analyze", "--no-such-flag", sample],
        vec![],
    ] {
        let out = vernier(&args, &[]);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}");
        assert!(!out.stderr.is_empty(), "{args:?}");
    }
}

/// Given `sample.md` and `long.md`, and an empty file
/// When `analyze` and `check` run in JSON, with and without `--sentences`
/// Then every file object has the key `sentences`: `null` unless `analyze --sentences` is given
/// (`check` too), else an array with one object per sentence (the file's `metrics.sentences`),
/// the empty file's `[]`; `schema_version` stays 2 (delta 002 M8 criterion 7)
// why: a test; an empty file that cannot be written is a failure to report.
#[allow(clippy::unwrap_used)]
#[test]
fn json_sentences_are_null_unless_asked() {
    let (sample, long) = (fixture("sample.md"), fixture("long.md"));
    let empty = Path::new(env!("CARGO_TARGET_TMPDIR")).join("vernier-empty-json.md");
    std::fs::write(&empty, "").unwrap();
    let files: [&Path; 3] = [&sample, &long, &empty];
    for args in [
        &["analyze", "--format", "json"][..],
        &["check", "--format", "json"],
    ] {
        let (_, value) = json(args, &files);
        for file in value["files"].as_array().unwrap() {
            let object = file.as_object().unwrap();
            assert!(object.contains_key("sentences"), "{args:?}: {file}");
            assert!(object["sentences"].is_null(), "{args:?}: {file}");
        }
    }
    let (code, value) = json(&["analyze", "--sentences", "--format", "json"], &files);
    assert_eq!(code, Some(0));
    assert_eq!(value["schema_version"], 2);
    let counts = [4, 3, 0].map(serde_json::Value::from);
    for (file, count) in value["files"].as_array().unwrap().iter().zip(counts) {
        assert_eq!(file["metrics"]["sentences"], count, "{file}");
        let rows = file["sentences"].as_array().unwrap();
        assert_eq!(rows.len() as u64, count.as_u64().unwrap(), "{file}");
    }
}

/// Given `sample.md` and no model
/// When `vernier analyze --sentences --format json` runs on it
/// Then its first sentence's object is delta 002 M8's illustration, key for key
#[test]
fn analyze_json_holds_the_samples_first_sentence() {
    let (code, value) = json(
        &["analyze", "--sentences", "--format", "json"],
        &[&fixture("sample.md")],
    );
    assert_eq!(code, Some(0));
    let illustration = serde_json::json!({
        "line": 7, "column": 1, "end_line": 7, "end_column": 110, "words": 13,
        "syllables": 33, "complex_words": 6,
        "flesch_reading_ease": -21.11384615384611,
        "flesch_kincaid_grade": 19.43384615384615,
        "gunning_fog": 23.661538461538463,
        "nominalizations": 1, "nominalization_ratio": 0.07692307692307693,
        "mean_dependency_distance": null, "tree_depth": null, "subordinate_clauses": null,
        "center_embedding": null, "passives": null, "flags": []
    });
    assert_eq!(value["files"][0]["sentences"][0], illustration);
}
