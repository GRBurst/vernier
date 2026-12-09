//! The JSON document (spec 001 M5, M6, M7): `schema_version` 2, the aggregate shown, each
//! reported file's path, metrics and diagnostics. The output types exist only for this document, so the schema is this file.

use serde::Serialize;

use crate::diagnostic::{CODE, Diagnostic, FlagMessage, TITLE};
use crate::nominalization::NominalizationCount;
use crate::position::Position;
use crate::readability::Readability;
use crate::summary::{FileSummary, RunSpan, RunSummary, SentenceRow, Span, Summary};
use crate::worst::{Aggregate, MetricWorst};

/// The version of the document's schema.
pub const SCHEMA_VERSION: u32 = 2;

/// One readable file: its path as printed, its summary and its diagnostics.
#[derive(Debug, Clone)]
pub struct FileReport<'a> {
    pub path: String,
    pub summary: &'a FileSummary,
    pub diagnostics: &'a [Diagnostic],
    /// The rows of `analyze --sentences`; `None` writes `"sentences": null`.
    pub sentences: Option<&'a [SentenceRow]>,
}

/// The document for `files`, pretty-printed; `aggregate` names which value of each passage and
/// sentence metric the run shows.
pub fn document(
    aggregate: Aggregate,
    files: &[FileReport<'_>],
    run: Option<&RunSummary<'_>>,
) -> Result<String, serde_json::Error> {
    let document = Document {
        schema_version: SCHEMA_VERSION,
        aggregate: aggregate.label(),
        files: files.iter().map(FileJson::of).collect(),
        run: run.map(RunJson::of),
    };
    serde_json::to_string_pretty(&document)
}

#[derive(Serialize)]
struct Document<'a> {
    schema_version: u32,
    aggregate: &'static str,
    files: Vec<FileJson<'a>>,
    run: Option<RunJson<'a>>,
}

/// The run of two or more files (M7 criterion 4): how many, and its metrics as a file's with the
/// path of each value's unit and `whole_run`.
#[derive(Serialize)]
struct RunJson<'a> {
    files: usize,
    metrics: MetricsJson<RunStartJson<'a>>,
}

impl<'a> RunJson<'a> {
    fn of(run: &RunSummary<'a>) -> Self {
        Self {
            files: run.files,
            metrics: MetricsJson::of(&run.metrics, WholeJson::Run),
        }
    }
}

#[derive(Serialize)]
struct FileJson<'a> {
    path: &'a str,
    metrics: MetricsJson<FileStartJson>,
    diagnostics: Vec<DiagnosticJson<'a>>,
    sentences: Option<Vec<SentenceJson>>,
}

impl<'a> FileJson<'a> {
    fn of(report: &'a FileReport<'a>) -> Self {
        Self {
            path: &report.path,
            metrics: MetricsJson::of(report.summary, WholeJson::File),
            diagnostics: report.diagnostics.iter().map(DiagnosticJson::of).collect(),
            sentences: report
                .sentences
                .map(|rows| rows.iter().map(SentenceJson::of).collect()),
        }
    }
}

/// One sentence's own values (Definitions, *Sentence values*): a number, or `null` when absent.
#[derive(Serialize)]
struct SentenceJson {
    line: usize,
    column: usize,
    end_line: usize,
    end_column: usize,
    words: usize,
    syllables: usize,
    complex_words: usize,
    flesch_reading_ease: Option<f64>,
    flesch_kincaid_grade: Option<f64>,
    gunning_fog: Option<f64>,
    nominalizations: usize,
    nominalization_ratio: Option<f64>,
    mean_dependency_distance: Option<f64>,
    tree_depth: Option<usize>,
    subordinate_clauses: Option<usize>,
    center_embedding: Option<usize>,
    passives: Option<usize>,
    flags: Vec<&'static str>,
}

impl SentenceJson {
    fn of(row: &SentenceRow) -> Self {
        let scores = row.readability.as_ref().ok();
        let syntax = row.syntax.as_ref().ok();
        Self {
            line: row.span.start.line(),
            column: row.span.start.column(),
            end_line: row.span.end.line(),
            end_column: row.span.end.column(),
            words: row.counts.words,
            syllables: row.counts.syllables,
            complex_words: row.counts.complex_words,
            flesch_reading_ease: scores.map(|r| r.flesch_reading_ease),
            flesch_kincaid_grade: scores.map(|r| r.flesch_kincaid_grade),
            gunning_fog: scores.map(|r| r.gunning_fog),
            nominalizations: row.nominalizations.nominalizations,
            nominalization_ratio: row.nominalizations.ratio(),
            mean_dependency_distance: syntax.and_then(|x| x.mean_dependency_distance.ok()),
            tree_depth: syntax.map(|x| x.tree_depth),
            subordinate_clauses: syntax.map(|x| x.subordinate_clauses),
            // why: Definitions, *Sentence values*: a parsed sentence without one is 0 in JSON.
            center_embedding: syntax.map(|x| x.center_embedding.unwrap_or(0)),
            passives: syntax.map(|x| x.passives),
            flags: row.flags.clone(),
        }
    }
}

/// A file's metrics, each under its key (Definitions, *File metrics*); `S` is how a unit's
/// start is written.
#[derive(Serialize)]
struct MetricsJson<S> {
    prose_spans: usize,
    words: usize,
    sentences: usize,
    syllables: usize,
    complex_words: usize,
    flesch_reading_ease: PassageMetricJson<S>,
    flesch_kincaid_grade: PassageMetricJson<S>,
    gunning_fog: PassageMetricJson<S>,
    sentence_length: SentenceMetricJson<S, usize>,
    mean_dependency_distance: SentenceMetricJson<S, f64>,
    tree_depth: ParseOnlyMetricJson<S>,
    subordinate_clauses: ParseOnlyMetricJson<S>,
    center_embedding: ParseOnlyMetricJson<S>,
    nominalization_ratio: PassageMetricJson<S>,
    nominalizations: usize,
    passives: Option<usize>,
    sentences_with_passive: Option<usize>,
    parsed_sentences: usize,
}

impl<S> MetricsJson<S> {
    /// `whole` names the whole-file (or whole-run) value's key.
    fn of<L: Place<Start = S>>(s: &Summary<L>, whole: fn(Option<f64>) -> WholeJson) -> Self {
        let score = |pick: fn(&Readability) -> f64| whole(s.readability.as_ref().map(pick));
        let (p, w, a) = (&s.worst_passages, &s.worst_sentences, s.aggregate);
        Self {
            prose_spans: s.spans,
            words: s.words,
            sentences: s.counts.sentences,
            syllables: s.counts.syllables,
            complex_words: s.counts.complex_words,
            flesch_reading_ease: PassageMetricJson::of(
                a,
                &p.flesch_reading_ease,
                |x| Some(*x),
                score(|r| r.flesch_reading_ease),
            ),
            flesch_kincaid_grade: PassageMetricJson::of(
                a,
                &p.flesch_kincaid_grade,
                |x| Some(*x),
                score(|r| r.flesch_kincaid_grade),
            ),
            gunning_fog: PassageMetricJson::of(
                a,
                &p.gunning_fog,
                |x| Some(*x),
                score(|r| r.gunning_fog),
            ),
            sentence_length: SentenceMetricJson::of(
                a,
                &w.sentence_length,
                0,
                score(|r| r.average_sentence_length),
            ),
            mean_dependency_distance: SentenceMetricJson::of(
                a,
                &w.mean_dependency_distance,
                0.0,
                whole(s.mean_dependency_distance.ok()),
            ),
            tree_depth: ParseOnlyMetricJson::of(a, &w.tree_depth),
            subordinate_clauses: ParseOnlyMetricJson::of(a, &w.subordinate_clauses),
            center_embedding: ParseOnlyMetricJson::of(a, &w.center_embedding),
            nominalization_ratio: PassageMetricJson::of(
                a,
                &p.nominalization_ratio,
                NominalizationCount::ratio,
                whole(s.nominalizations.ratio()),
            ),
            nominalizations: s.nominalizations.nominalizations,
            passives: s.passive_voice.map(|v| v.passives),
            sentences_with_passive: s.passive_voice.map(|v| v.sentences_with_passive),
            parsed_sentences: s.parsed_sentences,
        }
    }
}

/// A metric's value under the key of the summary's aggregate: `worst` or `p90` (M7 criterion 2).
#[derive(Serialize)]
enum ValueJson<W> {
    #[serde(rename = "worst")]
    Worst(Option<W>),
    #[serde(rename = "p90")]
    P90(Option<W>),
}

impl<W> ValueJson<W> {
    fn of(aggregate: Aggregate, value: Option<W>) -> Self {
        match aggregate {
            Aggregate::Worst => Self::Worst(value),
            Aggregate::P90 => Self::P90(value),
        }
    }
}

/// The whole-file or whole-run value under its key.
#[derive(Serialize)]
enum WholeJson {
    #[serde(rename = "whole_file")]
    File(Option<f64>),
    #[serde(rename = "whole_run")]
    Run(Option<f64>),
}

/// A file's unit's start: its line and column.
#[derive(Serialize)]
struct FileStartJson {
    line: Option<usize>,
    column: Option<usize>,
}

/// A run's unit's start: its file's path, line and column.
#[derive(Serialize)]
struct RunStartJson<'a> {
    path: Option<&'a str>,
    line: Option<usize>,
    column: Option<usize>,
}

/// How a unit's location is written: its start (with its path in a run) and its end.
trait Place: Copy {
    type Start: Serialize;
    fn start(at: Option<Self>) -> Self::Start;
    fn end(at: Option<Self>) -> Option<Position>;
}

impl Place for Span {
    type Start = FileStartJson;
    fn start(at: Option<Self>) -> FileStartJson {
        FileStartJson {
            line: at.map(|a| a.start.line()),
            column: at.map(|a| a.start.column()),
        }
    }
    fn end(at: Option<Self>) -> Option<Position> {
        at.map(|a| a.end)
    }
}

impl<'a> Place for RunSpan<'a> {
    type Start = RunStartJson<'a>;
    fn start(at: Option<Self>) -> RunStartJson<'a> {
        RunStartJson {
            path: at.map(|a| a.path),
            line: at.map(|a| a.span.start.line()),
            column: at.map(|a| a.span.start.column()),
        }
    }
    fn end(at: Option<Self>) -> Option<Position> {
        at.map(|a| a.span.end)
    }
}

/// A worst value as written: its value (`zero` without a candidate, `None` when absent) and its
/// unit's span.
fn worst_and_span<T, W, L: Copy>(
    worst: &MetricWorst<T, L>,
    value: impl Fn(&T) -> Option<W>,
    zero: W,
) -> (Option<W>, Option<L>) {
    match worst {
        MetricWorst::Absent(_) => (None, None),
        MetricWorst::NoCandidate => (Some(zero), None),
        MetricWorst::Found { value: found, at } => (value(found), *at),
    }
}

/// A passage metric: its worst (or p90) value, that passage's start and end, the whole-file
/// value.
#[derive(Serialize)]
struct PassageMetricJson<S> {
    #[serde(flatten)]
    value: ValueJson<f64>,
    #[serde(flatten)]
    start: S,
    end_line: Option<usize>,
    end_column: Option<usize>,
    #[serde(flatten)]
    whole: WholeJson,
}

impl<S> PassageMetricJson<S> {
    fn of<T, L: Place<Start = S>>(
        aggregate: Aggregate,
        worst: &MetricWorst<T, L>,
        value: impl Fn(&T) -> Option<f64>,
        whole: WholeJson,
    ) -> Self {
        let (worst, at) = worst_and_span(worst, value, 0.0);
        let end = L::end(at);
        Self {
            value: ValueJson::of(aggregate, worst),
            start: L::start(at),
            end_line: end.map(|e| e.line()),
            end_column: end.map(|e| e.column()),
            whole,
        }
    }
}

/// A sentence metric with a whole-file value: its worst (or p90) value, that sentence's start, the
/// whole-file value.
#[derive(Serialize)]
struct SentenceMetricJson<S, W> {
    #[serde(flatten)]
    value: ValueJson<W>,
    #[serde(flatten)]
    start: S,
    #[serde(flatten)]
    whole: WholeJson,
}

impl<S, W: Copy> SentenceMetricJson<S, W> {
    // why: sentence length and MDD never lack a candidate (P13, P15: no sentences or no content
    // dependency is an absence); `MetricWorst` can still say so, and then reads `zero` as every
    // metric without a candidate does.
    fn of<L: Place<Start = S>>(
        aggregate: Aggregate,
        worst: &MetricWorst<W, L>,
        zero: W,
        whole: WholeJson,
    ) -> Self {
        let (worst, at) = worst_and_span(worst, |x| Some(*x), zero);
        Self {
            value: ValueJson::of(aggregate, worst),
            start: L::start(at),
            whole,
        }
    }
}

/// A sentence metric without a whole-file value: tree depth, subordinate clauses and
/// center-embedding.
#[derive(Serialize)]
struct ParseOnlyMetricJson<S> {
    #[serde(flatten)]
    value: ValueJson<usize>,
    #[serde(flatten)]
    start: S,
}

impl<S> ParseOnlyMetricJson<S> {
    fn of<L: Place<Start = S>>(aggregate: Aggregate, worst: &MetricWorst<usize, L>) -> Self {
        let (worst, at) = worst_and_span(worst, |x| Some(*x), 0);
        Self {
            value: ValueJson::of(aggregate, worst),
            start: L::start(at),
        }
    }
}

#[derive(Serialize)]
struct DiagnosticJson<'a> {
    code: &'static str,
    severity: &'static str,
    message: &'static str,
    line: usize,
    column: usize,
    end_line: usize,
    end_column: usize,
    flags: Vec<FlagJson<'a>>,
}

impl<'a> DiagnosticJson<'a> {
    fn of(d: &'a Diagnostic) -> Self {
        let (start, end): (Position, Position) = (d.start, d.end);
        Self {
            code: CODE,
            severity: "warning",
            message: TITLE,
            line: start.line(),
            column: start.column(),
            end_line: end.line(),
            end_column: end.column(),
            flags: d.flags.iter().map(FlagJson::of).collect(),
        }
    }
}

#[derive(Serialize)]
struct FlagJson<'a> {
    name: &'static str,
    message: &'a str,
    help: &'static str,
}

impl<'a> FlagJson<'a> {
    fn of(flag: &'a FlagMessage) -> Self {
        Self {
            name: flag.name,
            message: &flag.message,
            help: flag.help,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::FileAnalysis;
    use crate::analysis::{Thresholds, analyze};
    use crate::diagnostic::diagnostics;
    use crate::prose::SourceFormat;
    use crate::readability::{SurfaceCounts, readability};
    use crate::summary::SentenceRow;
    use crate::summary::{RunSpan, Span, locate_units, sentence_rows, summarize, summarize_run};
    use crate::testing::{
        EXAMPLE_CONLLU, EXAMPLE_TEXT, FixtureParser, PASSIVE_CONLLU, PASSIVE_TEXT, ProjectedRoots,
        any_file_analysis, any_file_summary, any_run, any_thresholds, markdown_document,
        measured_run, run_files, source_for, tokens_from_conllu, with_flags,
    };
    use crate::worst::{Aggregate, MetricWorst};
    use proptest::prelude::*;
    use serde_json::{Value, json};

    const THRESHOLDS: Thresholds = Thresholds {
        max_sentence_len: 25,
        max_mdd: 3.0,
        max_tree_depth: 5,
        max_clauses: 2,
    };

    /// The summary and diagnostics of a Markdown source under `t`.
    fn measured(source: &str, t: &Thresholds) -> (FileSummary, Vec<Diagnostic>) {
        let file = analyze(source, SourceFormat::Markdown, t);
        (
            summarize(source, SourceFormat::Markdown, &file, Aggregate::Worst).unwrap(),
            diagnostics(source, &file, t).unwrap(),
        )
    }

    fn parsed_as(aggregate: Aggregate, files: &[FileReport<'_>]) -> Value {
        serde_json::from_str(&document(aggregate, files, None).unwrap()).unwrap()
    }

    fn parsed(files: &[FileReport<'_>]) -> Value {
        parsed_as(Aggregate::Worst, files)
    }

    /// Given the long-sentence fixture and the sample fixture
    /// When their JSON document is written
    /// Then it has schema_version 2, both files in order, the long sentence's diagnostic at line 3,
    /// column 20 with its code, severity, title and flag, no diagnostic for the sample, and null for
    /// the parse-only metrics (M6 criterion 7)
    #[test]
    fn documents_the_fixtures() {
        let long = include_str!("../tests/fixtures/long.md");
        let sample = include_str!("../tests/fixtures/sample.md");
        let (long_summary, long_found) = measured(long, &THRESHOLDS);
        let (sample_summary, sample_found) = measured(sample, &THRESHOLDS);
        let value = parsed(&[
            FileReport {
                path: "long.md".to_owned(),
                summary: &long_summary,
                diagnostics: &long_found,
                sentences: None,
            },
            FileReport {
                path: "sample.md".to_owned(),
                summary: &sample_summary,
                diagnostics: &sample_found,
                sentences: None,
            },
        ]);
        assert_eq!(value["schema_version"], 2);
        assert_eq!(value["files"][0]["path"], "long.md");
        assert_eq!(value["files"][1]["path"], "sample.md");
        assert_the_long_sentence(&value["files"][0]["diagnostics"][0]);
        assert_eq!(value["files"][1]["diagnostics"], Value::Array(Vec::new()));
        let metrics = &value["files"][1]["metrics"];
        assert_eq!(metrics["sentences"], 4);
        assert_eq!(metrics["mean_dependency_distance"]["worst"], Value::Null);
        assert_eq!(
            metrics["mean_dependency_distance"]["whole_file"],
            Value::Null
        );
        assert_eq!(metrics["passives"], Value::Null);
    }

    /// Given the PASSIVE sentence and a parser that finds every sentence too long for the model
    /// When the JSON document of its summary with that parse is written
    /// Then no sentence was parsed, so `passives` and `sentences_with_passive` are null, not 0,
    /// and `parsed_sentences` is 0 (M4, M6 criterion 7)
    #[test]
    fn passives_are_null_when_every_sentence_is_too_long() {
        let source = crate::testing::PASSIVE_TEXT;
        let file = crate::analysis::analyze_parsed(
            source,
            SourceFormat::Markdown,
            &THRESHOLDS,
            &mut crate::testing::EveryTooLong,
        )
        .unwrap();
        let summary = summarize(source, SourceFormat::Markdown, &file, Aggregate::Worst).unwrap();
        let value = parsed(&[FileReport {
            path: "p.md".to_owned(),
            summary: &summary,
            diagnostics: &[],
            sentences: None,
        }]);
        let metrics = &value["files"][0]["metrics"];
        assert_eq!(metrics["passives"], Value::Null);
        assert_eq!(metrics["sentences_with_passive"], Value::Null);
        assert_eq!(metrics["parsed_sentences"], 0);
    }

    /// The long fixture's diagnostic: at 3:20, with code, severity, title and its flag.
    fn assert_the_long_sentence(d: &Value) {
        assert_eq!(
            (d["line"].as_u64(), d["column"].as_u64()),
            (Some(3), Some(20))
        );
        assert_eq!(d["code"], "CognitiveOverload");
        assert_eq!(d["severity"], "warning");
        assert_eq!(
            d["message"],
            "Sentence exceeds human working-memory capacity"
        );
        assert_eq!(d["flags"][0]["name"], "LongSentence");
        assert_eq!(d["flags"][0]["message"], "sentence has 30 words (max 25)");
        assert_eq!(
            d["flags"][0]["help"],
            "Split the sentence into shorter ones."
        );
    }

    fn document_source() -> impl Strategy<Value = String> {
        let word = prop::sample::select(vec![
            "word",
            "Café",
            "decisions",
            "**bold**",
            "implementation",
            "x2",
        ]);
        let sentence = prop::collection::vec(word, 1..10).prop_map(|w| format!("{}.", w.join(" ")));
        let para = prop::collection::vec(sentence, 1..3).prop_map(|s| s.join(" "));
        prop::collection::vec(para, 0..4).prop_map(|p| p.join("\n\n"))
    }

    fn number_or_null(value: Option<f64>) -> Value {
        value.map_or(Value::Null, Value::from)
    }

    proptest! {
        /// Given generated documents and a sentence-length limit
        /// When their JSON document is written
        /// Then every file's metrics are its summary's (P22), every diagnostic's line, column,
        /// end line and end column are its start and end positions, and its flags are its flags'
        /// names, messages and advice, in order
        #[test]
        fn the_document_carries_the_summaries_and_positions(
            sources in prop::collection::vec(document_source(), 1..3),
            max in 0usize..8,
        ) {
            let t = Thresholds { max_sentence_len: max, ..THRESHOLDS };
            let measured: Vec<(FileSummary, Vec<Diagnostic>)> = sources.iter().map(|s| measured(s, &t)).collect();
            let reports: Vec<FileReport<'_>> = measured
                .iter()
                .enumerate()
                .map(|(i, (summary, found))| FileReport { path: format!("f{i}.md"), summary, diagnostics: found, sentences: None })
                .collect();
            let value = parsed(&reports);
            prop_assert_eq!(&value["schema_version"], &Value::from(2));
            prop_assert_eq!(value["files"].as_array().map(Vec::len), Some(reports.len()));
            for (file, report) in value["files"].as_array().unwrap().iter().zip(&reports) {
                let (m, s) = (&file["metrics"], report.summary);
                prop_assert_eq!(&file["path"], &Value::from(report.path.as_str()));
                metrics_law(m, s)?;
                let listed = file["diagnostics"].as_array().unwrap();
                prop_assert_eq!(listed.len(), report.diagnostics.len());
                for (d, expected) in listed.iter().zip(report.diagnostics) {
                    let at = |key: &str| d[key].as_u64().and_then(|n| usize::try_from(n).ok());
                    prop_assert_eq!((at("line"), at("column")), (Some(expected.start.line()), Some(expected.start.column())));
                    prop_assert_eq!((at("end_line"), at("end_column")), (Some(expected.end.line()), Some(expected.end.column())));
                    let flags: Vec<(&str, &str, &str)> = d["flags"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter_map(|f| Some((f["name"].as_str()?, f["message"].as_str()?, f["help"].as_str()?)))
                        .collect();
                    let expected_flags: Vec<(&str, &str, &str)> =
                        expected.flags.iter().map(|f| (f.name, f.message.as_str(), f.help)).collect();
                    prop_assert_eq!(flags, expected_flags);
                }
            }
        }
    }

    /// The keys of `metrics`, in the order of *File metrics*.
    const KEYS: [&str; 18] = [
        "prose_spans",
        "words",
        "sentences",
        "syllables",
        "complex_words",
        "flesch_reading_ease",
        "flesch_kincaid_grade",
        "gunning_fog",
        "sentence_length",
        "mean_dependency_distance",
        "tree_depth",
        "subordinate_clauses",
        "center_embedding",
        "nominalization_ratio",
        "nominalizations",
        "passives",
        "sentences_with_passive",
        "parsed_sentences",
    ];

    fn sorted_keys(object: &Value) -> Vec<&str> {
        let mut keys: Vec<&str> = object
            .as_object()
            .map(|o| o.keys().map(String::as_str).collect())
            .unwrap_or_default();
        keys.sort_unstable();
        keys
    }

    /// How the oracle writes a unit's place: its start's keys (a file's `line`, `column`; a run's
    /// `path`, `line`, `column`), its end, and the key of the whole value.
    struct Places<L> {
        start: fn(Option<&L>) -> Value,
        end: fn(Option<&L>) -> Option<Position>,
        whole: &'static str,
    }

    /// A file's places (M6 P22).
    const FILE: Places<Span> = Places {
        start: |at| json!({"line": at.map(|a| a.start.line()), "column": at.map(|a| a.start.column())}),
        end: |at| at.map(|a| a.end),
        whole: "whole_file",
    };

    /// A run's places: the file's path beside line and column, `whole_run` (P22).
    fn run_places<'a>() -> Places<RunSpan<'a>> {
        Places {
            start: |at| {
                json!({
                    "path": at.map(|a| a.path),
                    "line": at.map(|a| a.span.start.line()),
                    "column": at.map(|a| a.span.start.column()),
                })
            },
            end: |at| at.map(|a| a.span.end),
            whole: "whole_run",
        }
    }

    /// The objects `parts` merged into one, in order.
    fn object(parts: Vec<Value>) -> Value {
        let mut merged = serde_json::Map::new();
        for part in parts {
            merged.extend(part.as_object().cloned().unwrap_or_default());
        }
        Value::Object(merged)
    }

    /// The whole value `{whole: value}` under the places' key.
    fn whole_of<L>(places: &Places<L>, value: Option<f64>) -> Value {
        let mut object = serde_json::Map::new();
        object.insert(places.whole.to_owned(), number_or_null(value));
        Value::Object(object)
    }

    /// A worst value's `worst` (written by `value`, `zero` without a candidate, null when absent)
    /// and its unit's place.
    fn worst_of<T, L: Copy>(
        worst: &MetricWorst<T, L>,
        value: impl Fn(&T) -> Value,
        zero: Value,
    ) -> (Value, Option<L>) {
        match worst {
            MetricWorst::Absent(_) => (Value::Null, None),
            MetricWorst::NoCandidate => (zero, None),
            MetricWorst::Found { value: found, at } => (value(found), *at),
        }
    }

    /// A metric object with its value under `key` (the summary's aggregate, M7 criterion 2)
    /// followed by `rest`.
    fn keyed(key: &str, value: Value, rest: Value) -> Value {
        let mut object = serde_json::Map::new();
        object.insert(key.to_owned(), value);
        object.extend(rest.as_object().cloned().unwrap_or_default());
        Value::Object(object)
    }

    fn passage_metric<T, L: Copy>(
        key: &str,
        places: &Places<L>,
        worst: &MetricWorst<T, L>,
        value: impl Fn(&T) -> Value,
        whole: Option<f64>,
    ) -> Value {
        let (worst, at) = worst_of(worst, value, Value::from(0.0));
        let end = (places.end)(at.as_ref());
        keyed(
            key,
            worst,
            object(vec![
                (places.start)(at.as_ref()),
                json!({
                    "end_line": end.map(|e| e.line()),
                    "end_column": end.map(|e| e.column()),
                }),
                whole_of(places, whole),
            ]),
        )
    }

    fn sentence_metric<T, L: Copy>(
        key: &str,
        places: &Places<L>,
        worst: &MetricWorst<T, L>,
        value: impl Fn(&T) -> Value,
        zero: Value,
        whole: Option<f64>,
    ) -> Value {
        let (worst, at) = worst_of(worst, value, zero);
        keyed(
            key,
            worst,
            object(vec![(places.start)(at.as_ref()), whole_of(places, whole)]),
        )
    }

    /// A sentence metric without a whole-file value: tree depth, clauses, center-embedding.
    fn parse_only_metric<L: Copy>(
        key: &str,
        places: &Places<L>,
        worst: &MetricWorst<usize, L>,
    ) -> Value {
        let (worst, at) = worst_of(worst, |n| Value::from(*n), Value::from(0u64));
        keyed(key, worst, (places.start)(at.as_ref()))
    }

    /// `metrics` as P22 states it for the summary `s` written with `places` (M6 P22 for a file,
    /// M7 P22 for a run), each metric's value under the summary's aggregate (M7 criterion 2, P10).
    fn expected_metrics<L: Copy>(s: &Summary<L>, places: &Places<L>) -> Value {
        let key = s.aggregate.label();
        let score = |pick: fn(&Readability) -> f64| s.readability.as_ref().map(pick);
        let (p, w) = (&s.worst_passages, &s.worst_sentences);
        let number = |x: &f64| Value::from(*x);
        let count = |n: &usize| Value::from(*n);
        let ratio = |n: &crate::nominalization::NominalizationCount| number_or_null(n.ratio());
        json!({
            "prose_spans": s.spans,
            "words": s.words,
            "sentences": s.counts.sentences,
            "syllables": s.counts.syllables,
            "complex_words": s.counts.complex_words,
            "flesch_reading_ease": passage_metric(key, places, &p.flesch_reading_ease, number, score(|r| r.flesch_reading_ease)),
            "flesch_kincaid_grade": passage_metric(key, places, &p.flesch_kincaid_grade, number, score(|r| r.flesch_kincaid_grade)),
            "gunning_fog": passage_metric(key, places, &p.gunning_fog, number, score(|r| r.gunning_fog)),
            "sentence_length": sentence_metric(key, places, &w.sentence_length, count, Value::from(0u64), score(|r| r.average_sentence_length)),
            "mean_dependency_distance": sentence_metric(key, places, &w.mean_dependency_distance, number, Value::from(0.0), s.mean_dependency_distance.ok()),
            "tree_depth": parse_only_metric(key, places, &w.tree_depth),
            "subordinate_clauses": parse_only_metric(key, places, &w.subordinate_clauses),
            "center_embedding": parse_only_metric(key, places, &w.center_embedding),
            "nominalization_ratio": passage_metric(key, places, &p.nominalization_ratio, ratio, s.nominalizations.ratio()),
            "nominalizations": s.nominalizations.nominalizations,
            "passives": s.passive_voice.map(|v| v.passives),
            "sentences_with_passive": s.passive_voice.map(|v| v.sentences_with_passive),
            "parsed_sentences": s.parsed_sentences,
        })
    }

    /// P22's metrics half: `m` holds the 18 keys, each as the summary `s` gives it.
    fn metrics_law(m: &Value, s: &FileSummary) -> Result<(), TestCaseError> {
        metrics_law_with(m, s, &FILE)
    }

    /// `m` holds the 18 keys, each as the summary `s` written with `places` gives it.
    fn metrics_law_with<L: Copy>(
        m: &Value,
        s: &Summary<L>,
        places: &Places<L>,
    ) -> Result<(), TestCaseError> {
        let mut keys = KEYS.to_vec();
        keys.sort_unstable();
        prop_assert_eq!(sorted_keys(m), keys);
        prop_assert_eq!(m, &expected_metrics(s, places));
        Ok(())
    }

    /// The document of one file `f.md` with `summary` and no diagnostic.
    fn document_of(summary: &FileSummary) -> Value {
        parsed(&[FileReport {
            path: "f.md".to_owned(),
            summary,
            diagnostics: &[],
            sentences: None,
        }])
    }

    proptest! {
        /// Given summaries with every variant of every field
        /// When their JSON document is written
        /// Then it has schema_version 2 and each metric under its key in its shape: counts
        /// (null exactly when absent), passage metrics with their unit's start and end, sentence
        /// metrics with its start and, where there is one, the whole-file value (P22)
        #[test]
        fn metrics_hold_each_file_metric_in_its_shape(s in any_file_summary()) {
            let value = document_of(&s);
            prop_assert_eq!(&value["schema_version"], &Value::from(2));
            metrics_law(&value["files"][0]["metrics"], &s)?;
        }

        /// Given generated Markdown documents and their summaries without a parse
        /// When their JSON document is written
        /// Then each metric is under its key in its shape, as the summary gives it (P22)
        #[test]
        fn a_documents_metrics_hold_its_summary(d in markdown_document()) {
            let (summary, _) = measured(&d, &THRESHOLDS);
            metrics_law(&document_of(&summary)["files"][0]["metrics"], &summary)?;
        }

        /// Given a summary (either aggregate) and an aggregate for the run
        /// When their JSON document is written
        /// Then it names the run's aggregate as `aggregate`, and each metric object holds its
        /// value under the summary's aggregate, `worst` or `p90` (P10)
        #[test]
        fn the_document_names_its_aggregate(s in any_file_summary(), p90 in any::<bool>()) {
            let a = if p90 { Aggregate::P90 } else { Aggregate::Worst };
            let report = FileReport { path: "f.md".to_owned(), summary: &s, diagnostics: &[], sentences: None };
            let value = parsed_as(a, &[report]);
            prop_assert_eq!(&value["aggregate"], &Value::from(a.label()));
            prop_assert_eq!(&value["schema_version"], &Value::from(2));
            metrics_law(&value["files"][0]["metrics"], &s)?;
        }

        /// Given runs of 0 to 4 files and an aggregate
        /// When their JSON document is written with the run's summary
        /// Then `run` is null exactly below two files; else it holds `files`, the file count, and
        /// `metrics` with the 18 keys, each metric object a file's with `whole_run` in place of
        /// `whole_file` and the unit's `path` beside its `line` and `column`, null exactly when
        /// the line is (P22)
        #[test]
        fn the_document_holds_the_run_of_two_or_more_files(run in any_run(), p90 in any::<bool>()) {
            let a = if p90 { Aggregate::P90 } else { Aggregate::Worst };
            let measured = measured_run(&run, a)?;
            let files = run_files(&run, &measured);
            let summary = summarize_run(&files, a);
            let reports: Vec<FileReport<'_>> = files
                .iter()
                .map(|f| FileReport { path: f.path.to_owned(), summary: f.summary, diagnostics: &[], sentences: None })
                .collect();
            let value: Value = serde_json::from_str(&document(a, &reports, summary.as_ref()).unwrap()).unwrap();
            let in_document = &value["run"];
            prop_assert_eq!(in_document.is_null(), run.len() < 2);
            if let Some(r) = &summary {
                prop_assert_eq!(sorted_keys(in_document), vec!["files", "metrics"]);
                prop_assert_eq!(&in_document["files"], &Value::from(run.len()));
                metrics_law_with(&in_document["metrics"], &r.metrics, &run_places())?;
            }
        }
    }

    /// The rows of `source`'s analysis `file` under `t`.
    fn rows_of(source: &str, file: &FileAnalysis, t: &Thresholds) -> Vec<SentenceRow> {
        let units = locate_units(source, file).unwrap();
        sentence_rows(file, &units.sentences, t)
    }

    /// The document of one file `f.md` with `summary`, and `sentences` as given.
    fn sentence_document(summary: &FileSummary, sentences: Option<&[SentenceRow]>) -> Value {
        parsed(&[FileReport {
            path: "f.md".to_owned(),
            summary,
            diagnostics: &[],
            sentences,
        }])
    }

    /// The 18 keys of a sentence object (Definitions, *Sentence values*).
    const SENTENCE_KEYS: [&str; 18] = [
        "column",
        "complex_words",
        "end_column",
        "end_line",
        "flags",
        "flesch_kincaid_grade",
        "flesch_reading_ease",
        "gunning_fog",
        "line",
        "mean_dependency_distance",
        "nominalization_ratio",
        "nominalizations",
        "passives",
        "center_embedding",
        "subordinate_clauses",
        "syllables",
        "tree_depth",
        "words",
    ];

    /// The object the Definitions give a row: a number, or `null` when absent; a parsed
    /// sentence's center-embedding `none` is 0.
    fn expected_sentence(row: &SentenceRow) -> Value {
        let scores = row.readability.ok();
        let syntax = row.syntax.ok();
        json!({
            "line": row.span.start.line(),
            "column": row.span.start.column(),
            "end_line": row.span.end.line(),
            "end_column": row.span.end.column(),
            "words": row.counts.words,
            "syllables": row.counts.syllables,
            "complex_words": row.counts.complex_words,
            "flesch_reading_ease": scores.map(|r| r.flesch_reading_ease),
            "flesch_kincaid_grade": scores.map(|r| r.flesch_kincaid_grade),
            "gunning_fog": scores.map(|r| r.gunning_fog),
            "nominalizations": row.nominalizations.nominalizations,
            "nominalization_ratio": row.nominalizations.ratio(),
            "mean_dependency_distance": syntax.and_then(|x| x.mean_dependency_distance.ok()),
            "tree_depth": syntax.map(|x| x.tree_depth),
            "subordinate_clauses": syntax.map(|x| x.subordinate_clauses),
            "center_embedding": syntax.map(|x| x.center_embedding.unwrap_or(0)),
            "passives": syntax.map(|x| x.passives),
            "flags": row.flags,
        })
    }

    proptest! {
        /// Given a synthetic analysis under any thresholds and its rows
        /// When the JSON document is written with them as the file's `sentences`
        /// Then the array holds one object per row in order, each with the 18 keys and the
        /// row's values, and the summed counts give the file's scores within 1e-9 and the file's
        /// nominalizations (M8 c7)
        #[test]
        fn sentence_objects_hold_their_rows(f0 in any_file_analysis(), t in any_thresholds()) {
            let f = with_flags(f0, &t);
            let src = source_for(&f);
            let rows = rows_of(&src, &f, &t);
            let summary = summarize(&src, SourceFormat::Markdown, &f, Aggregate::Worst).unwrap();
            let value = sentence_document(&summary, Some(&rows));
            let objects = value["files"][0]["sentences"].as_array().cloned().unwrap_or_default();
            prop_assert_eq!(objects.len(), rows.len());
            for (object, row) in objects.iter().zip(&rows) {
                let mut keys = SENTENCE_KEYS.to_vec();
                keys.sort_unstable();
                prop_assert_eq!(sorted_keys(object), keys);
                prop_assert_eq!(object, &expected_sentence(row));
            }
            let sum = |key: &str| -> usize {
                objects.iter().filter_map(|o| o[key].as_u64()).map(|n| n as usize).sum()
            };
            if !rows.is_empty() {
                let whole = readability(SurfaceCounts {
                    words: sum("words"),
                    sentences: rows.len(),
                    syllables: sum("syllables"),
                    complex_words: sum("complex_words"),
                });
                let (got, expected) = (whole.unwrap(), summary.readability.unwrap());
                prop_assert!((got.flesch_reading_ease - expected.flesch_reading_ease).abs() <= 1e-9);
                prop_assert!((got.flesch_kincaid_grade - expected.flesch_kincaid_grade).abs() <= 1e-9);
                prop_assert!((got.gunning_fog - expected.gunning_fog).abs() <= 1e-9);
            }
            prop_assert_eq!(sum("nominalizations"), summary.nominalizations.nominalizations);
        }

        /// Given any summary and no rows given
        /// When the JSON document is written
        /// Then the file object has the key `sentences`, and it is null, and the schema version
        /// is still 2 (M8 c7)
        #[test]
        fn sentences_is_null_unless_given(s in any_file_summary()) {
            let value = sentence_document(&s, None);
            let file = value["files"][0].as_object().unwrap();
            prop_assert!(file.contains_key("sentences"));
            prop_assert_eq!(&file["sentences"], &Value::Null);
            prop_assert_eq!(&value["schema_version"], &Value::from(2));
        }
    }

    /// Given `tests/fixtures/sample.md` without a parser
    /// When its JSON document is written with its rows
    /// Then the first sentence's object is the delta's illustration, exactly (M8 c7)
    #[test]
    fn the_samples_first_sentence_is_the_deltas_illustration() {
        let source = include_str!("../tests/fixtures/sample.md");
        let file = analyze(source, SourceFormat::Markdown, &THRESHOLDS);
        let (summary, _) = measured(source, &THRESHOLDS);
        let rows = rows_of(source, &file, &THRESHOLDS);
        let value = sentence_document(&summary, Some(&rows));
        assert_eq!(
            value["files"][0]["sentences"].as_array().map(Vec::len),
            Some(4)
        );
        assert_eq!(
            value["files"][0]["sentences"][0],
            json!({"line": 7, "column": 1, "end_line": 7, "end_column": 110, "words": 13,
                "syllables": 33, "complex_words": 6, "flesch_reading_ease": -21.11384615384611,
                "flesch_kincaid_grade": 19.43384615384615, "gunning_fog": 23.661538461538463,
                "nominalizations": 1, "nominalization_ratio": 0.07692307692307693,
                "mean_dependency_distance": null, "tree_depth": null,
                "subordinate_clauses": null, "center_embedding": null, "passives": null,
                "flags": []})
        );
    }

    /// Given a sentence parsed with no content dependency and no center-embedding
    /// When its JSON object is written
    /// Then its center-embedding is 0 and its mean dependency distance null, while its depth,
    /// clauses and passives are numbers (M8 c7)
    #[test]
    fn a_parsed_sentence_without_embedding_is_0() {
        let source = "The cat.";
        let file = crate::analysis::analyze_parsed(
            source,
            SourceFormat::Markdown,
            &THRESHOLDS,
            &mut ProjectedRoots,
        )
        .unwrap();
        let (summary, _) = measured(source, &THRESHOLDS);
        let rows = rows_of(source, &file, &THRESHOLDS);
        let object = &sentence_document(&summary, Some(&rows))["files"][0]["sentences"][0];
        assert_eq!(object["center_embedding"], 0);
        assert_eq!(object["mean_dependency_distance"], Value::Null);
        for key in ["tree_depth", "subordinate_clauses", "passives"] {
            assert!(object[key].is_u64(), "{key}: {object}");
        }
    }

    /// Given `passages.md` summarized under `P90`, and under `Worst`
    /// When each JSON document is written with its aggregate
    /// Then the first names `p90` and its sentence length is `{"p90": 11, "line": 3,
    /// "column": 82, "whole_file": 127/15}`; the second names `worst` with M6's objects (W5)
    #[test]
    fn the_passages_fixtures_p90_document() {
        let source = include_str!("../tests/fixtures/passages.md");
        let file = analyze(source, SourceFormat::Markdown, &THRESHOLDS);
        let value = |a| {
            let summary = summarize(source, SourceFormat::Markdown, &file, a).unwrap();
            let report = FileReport {
                path: "passages.md".to_owned(),
                summary: &summary,
                diagnostics: &[],
                sentences: None,
            };
            parsed_as(a, &[report])
        };
        let p90 = value(Aggregate::P90);
        assert_eq!(p90["aggregate"], "p90");
        assert_eq!(
            p90["files"][0]["metrics"]["sentence_length"],
            json!({"p90": 11, "line": 3, "column": 82, "whole_file": 127.0 / 15.0})
        );
        let worst = value(Aggregate::Worst);
        assert_eq!(worst["aggregate"], "worst");
        assert_eq!(
            worst["files"][0]["metrics"]["sentence_length"],
            json!({"worst": 30, "line": 9, "column": 1, "whole_file": 127.0 / 15.0})
        );
    }

    /// Given an empty file
    /// When its JSON document is written
    /// Then every key of `metrics` is there, each count 0, `passives` and
    /// `sentences_with_passive` null, and each metric object's every key null (P23)
    #[test]
    fn the_empty_files_keys_are_all_there() {
        let (summary, _) = measured("", &THRESHOLDS);
        let passage = json!({"worst": null, "line": null, "column": null, "end_line": null, "end_column": null, "whole_file": null});
        let sentence = json!({"worst": null, "line": null, "column": null, "whole_file": null});
        let parse_only = json!({"worst": null, "line": null, "column": null});
        assert_eq!(
            document_of(&summary)["files"][0]["metrics"],
            json!({
                "prose_spans": 0, "words": 0, "sentences": 0, "syllables": 0, "complex_words": 0,
                "flesch_reading_ease": passage, "flesch_kincaid_grade": passage, "gunning_fog": passage,
                "sentence_length": sentence, "mean_dependency_distance": sentence,
                "tree_depth": parse_only, "subordinate_clauses": parse_only, "center_embedding": parse_only,
                "nominalization_ratio": passage, "nominalizations": 0,
                "passives": null, "sentences_with_passive": null, "parsed_sentences": 0,
            })
        );
    }

    /// The `metrics` of `source` analyzed with `parser`.
    // why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
    #[allow(clippy::unwrap_used)]
    fn parsed_metrics<P: crate::dependency::Parser>(source: &str, parser: &mut P) -> Value {
        let file =
            crate::analysis::analyze_parsed(source, SourceFormat::Markdown, &THRESHOLDS, parser)
                .unwrap();
        let summary = summarize(source, SourceFormat::Markdown, &file, Aggregate::Worst).unwrap();
        document_of(&summary)["files"][0]["metrics"].clone()
    }

    /// Given `tests/fixtures/long.md` (37 words, one passage from 3:1 to 5:22)
    /// When its JSON document is written
    /// Then its FKGL is the delta's illustration: worst and whole file 6.122702702702707, from
    /// 3:1 to 5:22, the number M2's score of the file's counts (W7)
    #[test]
    fn the_long_fixtures_fkgl_is_the_illustration() {
        let (summary, _) = measured(include_str!("../tests/fixtures/long.md"), &THRESHOLDS);
        let fkgl = summary.readability.unwrap().flesch_kincaid_grade;
        assert_eq!(fkgl, 6.122702702702707);
        assert_eq!(
            document_of(&summary)["files"][0]["metrics"]["flesch_kincaid_grade"],
            json!({"worst": fkgl, "line": 3, "column": 1, "end_line": 5, "end_column": 22, "whole_file": fkgl})
        );
    }

    /// Given `tests/fixtures/passages.md`
    /// When its JSON document is written
    /// Then its worst ratio is the coverage passage's 10/107 from 3:82 to 11:59, beside the
    /// whole file's 10/127, and its worst FKGL's passage ends at 11:20 (W7)
    #[test]
    fn the_passages_fixtures_worst_ratio_is_the_coverage_passages() {
        let (summary, _) = measured(include_str!("../tests/fixtures/passages.md"), &THRESHOLDS);
        let metrics = &document_of(&summary)["files"][0]["metrics"];
        assert_eq!(
            metrics["nominalization_ratio"],
            json!({"worst": 10.0 / 107.0, "line": 3, "column": 82, "end_line": 11, "end_column": 59, "whole_file": 10.0 / 127.0})
        );
        let fkgl = &metrics["flesch_kincaid_grade"];
        assert_eq!(
            (&fkgl["end_line"], &fkgl["end_column"]),
            (&json!(11), &json!(20))
        );
    }

    /// Given `Go.` parsed into a lone root
    /// When its JSON document is written
    /// Then center-embedding has no candidate, so `worst` 0 without a position, and tree depth
    /// is 0 at 1:1 (M6 criterion 7, W7)
    #[test]
    fn a_file_without_a_center_embedding_has_worst_0_and_no_position() {
        let metrics = parsed_metrics("Go.\n", &mut ProjectedRoots);
        assert_eq!(
            metrics["center_embedding"],
            json!({"worst": 0, "line": null, "column": null})
        );
        assert_eq!(
            metrics["tree_depth"],
            json!({"worst": 0, "line": 1, "column": 1})
        );
    }

    /// Given `EXAMPLE_TEXT` parsed from `EXAMPLE_CONLLU`
    /// When its JSON document is written
    /// Then tree depth 4, subordinate clauses 1 and center-embedding 8, and MDD 32/12 as worst
    /// and whole file, each at 1:1 (W7)
    #[test]
    fn the_example_sentences_syntax_is_at_1_1() {
        let mut parser = FixtureParser(vec![(
            EXAMPLE_TEXT.to_owned(),
            tokens_from_conllu(EXAMPLE_CONLLU),
        )]);
        let metrics = parsed_metrics(EXAMPLE_TEXT, &mut parser);
        for (key, worst) in [
            ("tree_depth", 4),
            ("subordinate_clauses", 1),
            ("center_embedding", 8),
        ] {
            assert_eq!(
                metrics[key],
                json!({"worst": worst, "line": 1, "column": 1}),
                "{key}"
            );
        }
        let mdd = 32.0 / 12.0;
        assert_eq!(
            metrics["mean_dependency_distance"],
            json!({"worst": mdd, "line": 1, "column": 1, "whole_file": mdd})
        );
    }

    /// Given `PASSIVE_TEXT` parsed from `PASSIVE_CONLLU` (two passives in one sentence)
    /// When its JSON document is written
    /// Then `passives` 2, `sentences_with_passive` 1 and `parsed_sentences` 1 (W7)
    #[test]
    fn passive_voice_counts_its_constructions_and_sentences() {
        let mut parser = FixtureParser(vec![(
            PASSIVE_TEXT.to_owned(),
            tokens_from_conllu(PASSIVE_CONLLU),
        )]);
        let metrics = parsed_metrics(PASSIVE_TEXT, &mut parser);
        assert_eq!(
            (
                &metrics["passives"],
                &metrics["sentences_with_passive"],
                &metrics["parsed_sentences"]
            ),
            (&json!(2), &json!(1), &json!(1))
        );
    }
}
