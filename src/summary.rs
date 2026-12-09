//! The per-file summary `vernier analyze` prints: prose spans and words (M1), then a table of the
//! file's metrics (M6), each with its worst value, that value's position and its whole-file value:
//! surface counts and scores (M2), the syntactic metrics (M3), the nominalization ratio and
//! passive voice (M4).

use std::ops::Range;
use std::path::Path;

use crate::analysis::{Absence, FileAnalysis, SentenceAnalysis, SentenceSyntax, Thresholds};
use crate::block::Block;
use crate::diagnostic::{FlagMessage, flag_messages};
use crate::nominalization::NominalizationCount;
use crate::passage::{Passage, passages};
use crate::position::{LineIndex, Position, PositionError};
use crate::prose::{SourceFormat, blocks};
use crate::readability::{Readability, SurfaceCounts, readability};
use crate::syntax::DependencyDistance;
use crate::words::count_words;
use crate::worst::{
    Aggregate, MetricWorst, PassageWorsts, SentenceWorsts, deepest_embedding, passage_aggregates,
    passage_worsts, sentence_aggregates, sentence_worsts,
};

/// How much prose one file (or a run of files) holds, and how readable it is; `L` locates a
/// worst (or p90) unit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Summary<L> {
    pub spans: usize,
    pub words: usize,
    pub counts: SurfaceCounts,
    pub readability: Option<Readability>,
    pub nominalizations: NominalizationCount,
    /// The file's mean dependency distance, or why it is absent.
    pub mean_dependency_distance: Result<f64, Absence>,
    /// The file's passive voice; `None` when no sentence was parsed.
    pub passive_voice: Option<PassiveVoice>,
    /// The sentences the parser gave a tree.
    pub parsed_sentences: usize,
    /// Which value of each passage and sentence metric the summary holds: its worst or its p90.
    pub aggregate: Aggregate,
    /// The worst (or p90) passage for each passage metric, located in the source.
    pub worst_passages: PassageWorsts<L>,
    /// The worst (or p90) sentence for each sentence metric, located in the source.
    pub worst_sentences: SentenceWorsts<L>,
}

/// One file's summary, its units located by line and column.
pub type FileSummary = Summary<Span>;

/// Where a run's worst (or p90) unit lies: the path of its file as given, and its span there.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunSpan<'a> {
    pub path: &'a str,
    pub span: Span,
}

/// The run of the reported files (delta 001 M7): how many, and their pooled summary.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RunSummary<'a> {
    pub files: usize,
    pub metrics: Summary<RunSpan<'a>>,
}

/// One reported file of a run: its path as given, its analysis, summary and located units.
#[derive(Debug, Clone, Copy)]
pub struct RunFile<'a> {
    pub path: &'a str,
    pub analysis: &'a FileAnalysis,
    pub summary: &'a FileSummary,
    pub units: &'a LocatedUnits,
}

/// The run over `files` (the reported files, in the order given), each metric's `aggregate` taken
/// over the files' pooled passages and sentences; `None` below two files.
pub fn summarize_run<'a>(files: &[RunFile<'a>], aggregate: Aggregate) -> Option<RunSummary<'a>> {
    if files.len() < 2 {
        return None;
    }
    let passages: Vec<(RunSpan<'a>, &Passage)> = files
        .iter()
        .flat_map(|f| {
            f.units.passages.iter().map(|(span, p)| {
                let at = RunSpan {
                    path: f.path,
                    span: *span,
                };
                (at, p)
            })
        })
        .collect();
    let sentences: Vec<(RunSpan<'a>, &SentenceAnalysis)> = files
        .iter()
        .flat_map(|f| {
            let spans = f.units.sentences.iter();
            spans.zip(&f.analysis.sentences).map(|(span, s)| {
                let at = RunSpan {
                    path: f.path,
                    span: *span,
                };
                (at, s)
            })
        })
        .collect();
    let counts: SurfaceCounts = files.iter().map(|f| f.summary.counts).sum();
    let parsed_sentences = files.iter().map(|f| f.summary.parsed_sentences).sum();
    Some(RunSummary {
        files: files.len(),
        metrics: Summary {
            spans: files.iter().map(|f| f.summary.spans).sum(),
            words: files.iter().map(|f| f.summary.words).sum(),
            counts,
            readability: readability(counts),
            nominalizations: files.iter().map(|f| f.summary.nominalizations).sum(),
            mean_dependency_distance: run_mean_dependency_distance(files, parsed_sentences),
            passive_voice: run_passive_voice(files),
            parsed_sentences,
            aggregate,
            worst_passages: passage_aggregates(&passages, aggregate),
            worst_sentences: sentence_aggregates(&sentences, aggregate),
        },
    })
}

/// The whole run's mean dependency distance: over every file's dependencies together.
fn run_mean_dependency_distance(
    files: &[RunFile<'_>],
    parsed_sentences: usize,
) -> Result<f64, Absence> {
    if parsed_sentences == 0 {
        return Err(Absence::NoParse);
    }
    files
        .iter()
        .filter_map(|f| f.analysis.dependency_distance)
        .sum::<DependencyDistance>()
        .mean()
        .ok_or(Absence::NoContentDependency)
}

/// The run's passive voice: summed over the files that have one, `None` when none has.
fn run_passive_voice(files: &[RunFile<'_>]) -> Option<PassiveVoice> {
    files
        .iter()
        .filter_map(|f| f.summary.passive_voice)
        .reduce(|a, b| PassiveVoice {
            passives: a.passives + b.passives,
            sentences_with_passive: a.sentences_with_passive + b.sentences_with_passive,
        })
}

/// Where a worst value's unit lies: its first character, and just past its last.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: Position,
    pub end: Position,
}

/// A file's passive constructions, and how many of its parsed sentences hold one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PassiveVoice {
    pub passives: usize,
    pub sentences_with_passive: usize,
}

/// The passive voice of `file`: its passives (absent as `file.passives` is), the parsed sentences
/// holding one, and the number of parsed sentences.
pub fn passive_voice(file: &FileAnalysis) -> (Option<PassiveVoice>, usize) {
    let parsed: Vec<&SentenceSyntax> = file
        .sentences
        .iter()
        .filter_map(|s| s.syntax.parsed())
        .collect();
    let voice = file.passives.map(|passives| PassiveVoice {
        passives,
        sentences_with_passive: parsed.iter().filter(|s| !s.passives.is_empty()).count(),
    });
    (voice, parsed.len())
}

/// Counts the words of `source`'s block prose (so inline markup inside a word splits no word),
/// and takes the prose spans, counts, scores, nominalizations, mean dependency distance
/// and passives from `file`, the analysis of `source` read as `format` (with or without a parse;
/// this adds no parse), with each metric's `aggregate` (its worst or p90 unit) located in
/// `source`.
pub fn summarize(
    source: &str,
    format: SourceFormat,
    file: &FileAnalysis,
    aggregate: Aggregate,
) -> Result<FileSummary, PositionError> {
    let (voice, parsed_sentences) = passive_voice(file);
    let index = LineIndex::new(source);
    Ok(FileSummary {
        spans: file.spans,
        words: blocks(source, format)
            .iter()
            .map(|spans| count_words(Block::from_spans(spans).text()))
            .sum(),
        counts: file.totals,
        readability: file.readability,
        nominalizations: file.nominalizations,
        mean_dependency_distance: file.mean_dependency_distance(),
        passive_voice: voice,
        parsed_sentences,
        aggregate,
        worst_passages: located_passages(passage_worsts(file, aggregate), &index)?,
        worst_sentences: located_sentences(sentence_worsts(file, aggregate), &index)?,
    })
}

fn located_passages(
    worsts: PassageWorsts<Range<usize>>,
    index: &LineIndex<'_>,
) -> Result<PassageWorsts<Span>, PositionError> {
    Ok(PassageWorsts {
        flesch_reading_ease: locate(worsts.flesch_reading_ease, index)?,
        flesch_kincaid_grade: locate(worsts.flesch_kincaid_grade, index)?,
        gunning_fog: locate(worsts.gunning_fog, index)?,
        nominalization_ratio: locate(worsts.nominalization_ratio, index)?,
    })
}

fn located_sentences(
    worsts: SentenceWorsts<Range<usize>>,
    index: &LineIndex<'_>,
) -> Result<SentenceWorsts<Span>, PositionError> {
    Ok(SentenceWorsts {
        sentence_length: locate(worsts.sentence_length, index)?,
        mean_dependency_distance: locate(worsts.mean_dependency_distance, index)?,
        tree_depth: locate(worsts.tree_depth, index)?,
        subordinate_clauses: locate(worsts.subordinate_clauses, index)?,
        center_embedding: locate(worsts.center_embedding, index)?,
    })
}

/// Where each sentence of a file lies (`sentences[i]` is the file's `i`-th sentence's) and each
/// of its passages, in passage order: the units a run pools (delta 001 M7).
#[derive(Debug, Clone, PartialEq)]
pub struct LocatedUnits {
    pub sentences: Vec<Span>,
    pub passages: Vec<(Span, Passage)>,
}

/// Every sentence and passage of `file`, the analysis of `source`, located in `source`.
pub fn locate_units(source: &str, file: &FileAnalysis) -> Result<LocatedUnits, PositionError> {
    let index = LineIndex::new(source);
    let sentences = file
        .sentences
        .iter()
        .map(|s| span(&index, &s.source_range))
        .collect::<Result<_, _>>()?;
    let passages = passages(&file.sentences)
        .into_iter()
        .map(|p| Ok((span(&index, &p.source_range)?, p)))
        .collect::<Result<_, _>>()?;
    Ok(LocatedUnits {
        sentences,
        passages,
    })
}

/// One sentence's own values (Definitions, *Sentence values*; delta 002 M8).
#[derive(Debug, Clone, PartialEq)]
pub struct SentenceRow {
    /// Its first character and the position just past its last.
    pub span: Span,
    /// M2's counts of the sentence.
    pub counts: SurfaceCounts,
    /// M2's scores over the sentence's counts; `NoWords` never happens for a split sentence.
    pub readability: Result<Readability, Absence>,
    pub nominalizations: NominalizationCount,
    /// The parse's values, or why the sentence has none.
    pub syntax: Result<RowSyntax, Absence>,
    /// The distinct names of its flags, in its diagnostic's order.
    pub flags: Vec<&'static str>,
}

/// A parsed sentence's syntactic values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RowSyntax {
    pub mean_dependency_distance: Result<f64, Absence>,
    pub tree_depth: usize,
    pub subordinate_clauses: usize,
    /// The deepest center-embedding's words between; `None` without one (`none`, JSON 0).
    pub center_embedding: Option<usize>,
    pub passives: usize,
}

/// A row per sentence of `file`; `located[i]` is where its `i`-th sentence lies
/// (`LocatedUnits.sentences`).
pub fn sentence_rows(
    file: &FileAnalysis,
    located: &[Span],
    thresholds: &Thresholds,
) -> Vec<SentenceRow> {
    file.sentences
        .iter()
        .zip(located)
        .map(|(sentence, span)| SentenceRow {
            span: *span,
            counts: sentence.counts,
            readability: sentence.readability.ok_or(Absence::NoWords),
            nominalizations: sentence.nominalizations,
            syntax: sentence.syntax.parsed_or_absence().map(row_syntax),
            flags: distinct_names(&flag_messages(sentence, thresholds)),
        })
        .collect()
}

fn row_syntax(syntax: &SentenceSyntax) -> RowSyntax {
    RowSyntax {
        mean_dependency_distance: syntax.mean_dependency_distance(),
        tree_depth: syntax.metrics.depth,
        subordinate_clauses: syntax.metrics.clauses,
        center_embedding: deepest_embedding(syntax),
        passives: syntax.passives.len(),
    }
}

fn distinct_names(flags: &[FlagMessage]) -> Vec<&'static str> {
    let mut names: Vec<&'static str> = Vec::new();
    for flag in flags {
        if !names.contains(&flag.name) {
            names.push(flag.name);
        }
    }
    names
}

/// Which columns a sentence table has: decided once per run from whether a parser was loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SentenceColumns {
    Surface,
    WithSyntax,
}

const SURFACE_HEADERS: [&str; 6] = ["sentence", "words", "FRE", "FKGL", "Fog", "nominalizations"];
const SYNTAX_HEADERS: [&str; 5] = ["MDD", "depth", "clauses", "center-embedding", "passives"];

/// The sentence table's headers (M8 criterion 2).
pub fn sentence_headers(columns: SentenceColumns) -> Vec<&'static str> {
    let syntax: &[&str] = match columns {
        SentenceColumns::Surface => &[],
        SentenceColumns::WithSyntax => &SYNTAX_HEADERS,
    };
    [&SURFACE_HEADERS[..], syntax, &["flags"]].concat()
}

/// The header and one row per sentence, laid out as the file table (M8 criteria 2, 3).
pub fn render_sentences(rows: &[SentenceRow], columns: SentenceColumns) -> String {
    let header: Vec<String> = sentence_headers(columns)
        .into_iter()
        .map(str::to_owned)
        .collect();
    let table: Vec<Vec<String>> = std::iter::once(header)
        .chain(rows.iter().map(|row| sentence_cells(row, columns)))
        .collect();
    layout(&table).join("\n")
}

fn sentence_cells(row: &SentenceRow, columns: SentenceColumns) -> Vec<String> {
    let syntax: Vec<String> = match columns {
        SentenceColumns::Surface => Vec::new(),
        SentenceColumns::WithSyntax => syntax_cells(&row.syntax).to_vec(),
    };
    surface_cells(row)
        .into_iter()
        .chain(syntax)
        .chain([flags_cell(&row.flags)])
        .collect()
}

fn surface_cells(row: &SentenceRow) -> [String; 6] {
    let score = |pick: fn(&Readability) -> f64| {
        row.readability
            .as_ref()
            .map_or_else(|a| absent(*a), |r| two_decimals(&pick(r)))
    };
    [
        line_column(&row.span),
        integer(&row.counts.words),
        score(|r| r.flesch_reading_ease),
        score(|r| r.flesch_kincaid_grade),
        score(|r| r.gunning_fog),
        integer(&row.nominalizations.nominalizations),
    ]
}

fn syntax_cells(syntax: &Result<RowSyntax, Absence>) -> [String; 5] {
    match syntax {
        Err(absence) => std::array::from_fn(|_| absent(*absence)),
        Ok(x) => [
            x.mean_dependency_distance
                .map_or_else(absent, |mdd| two_decimals(&mdd)),
            integer(&x.tree_depth),
            integer(&x.subordinate_clauses),
            x.center_embedding
                .map_or_else(|| "none".to_owned(), |n| integer(&n)),
            integer(&x.passives),
        ],
    }
}

fn flags_cell(flags: &[&str]) -> String {
    if flags.is_empty() {
        NOTHING.to_owned()
    } else {
        flags.join(", ")
    }
}

/// The positions of `range`'s ends.
fn span(index: &LineIndex<'_>, range: &Range<usize>) -> Result<Span, PositionError> {
    Ok(Span {
        start: index.position(range.start)?,
        end: index.position(range.end)?,
    })
}

/// A worst value with its source range turned into positions.
fn locate<T>(
    worst: MetricWorst<T, Range<usize>>,
    index: &LineIndex<'_>,
) -> Result<MetricWorst<T, Span>, PositionError> {
    Ok(match worst {
        MetricWorst::Absent(absence) => MetricWorst::Absent(absence),
        MetricWorst::NoCandidate => MetricWorst::NoCandidate,
        MetricWorst::Found { value, at } => MetricWorst::Found {
            value,
            at: at.map(|range| span(index, &range)).transpose()?,
        },
    })
}

/// The header of `analyze`'s table: the aggregate names the column of the worst (or p90) values,
/// `whole` the last column (`whole file`).
fn header(aggregate: Aggregate, whole: &str) -> [String; 4] {
    ["metric", aggregate.label(), "at", whole].map(str::to_owned)
}

/// The labels of `analyze`'s table rows, in order (Definitions, *File metrics*).
pub const METRICS: [&str; 13] = [
    "sentences",
    "syllables",
    "complex words",
    "Flesch Reading Ease",
    "Flesch-Kincaid Grade",
    "Gunning Fog",
    "sentence length",
    "mean dependency distance",
    "tree depth",
    "subordinate clauses",
    "center-embedding",
    "nominalization ratio",
    "passive voice",
];

/// The table's cells, one row per label of `METRICS`: the label, the worst value, its unit's
/// position and the whole-file value.
pub fn rows(summary: &FileSummary) -> [[String; 4]; 13] {
    labelled(cells(summary, line_column))
}

/// Each row's cells behind its label of `METRICS`.
fn labelled(cells: [[String; 3]; 13]) -> [[String; 4]; 13] {
    std::array::from_fn(|i| {
        let [worst, at, whole] = cells[i].clone();
        [METRICS[i].to_owned(), worst, at, whole]
    })
}

/// A file unit's position: `LINE:COL` of its start.
fn line_column(span: &Span) -> String {
    format!("{}:{}", span.start.line(), span.start.column())
}

/// A run unit's position: `PATH:LINE:COL` of its start.
fn path_line_column(at: &RunSpan<'_>) -> String {
    format!("{}:{}", at.path, line_column(&at.span))
}

/// The `worst`, `at` and `whole` cells of each row, in the order of `METRICS`; `at` writes a
/// unit's position.
fn cells<L>(summary: &Summary<L>, at: fn(&L) -> String) -> [[String; 3]; 13] {
    let (p, s, c) = (
        &summary.worst_passages,
        &summary.worst_sentences,
        summary.counts,
    );
    let score = |pick: fn(&Readability) -> f64| {
        summary
            .readability
            .as_ref()
            .map_or_else(|| absent(Absence::NoSentences), |r| two_decimals(&pick(r)))
    };
    let mdd = summary
        .mean_dependency_distance
        .map_or_else(absent, |m| two_decimals(&m));
    [
        count_cells(c.sentences.to_string()),
        count_cells(c.syllables.to_string()),
        count_cells(c.complex_words.to_string()),
        metric_cells(
            &p.flesch_reading_ease,
            two_decimals,
            score(|r| r.flesch_reading_ease),
            at,
        ),
        metric_cells(
            &p.flesch_kincaid_grade,
            two_decimals,
            score(|r| r.flesch_kincaid_grade),
            at,
        ),
        metric_cells(&p.gunning_fog, two_decimals, score(|r| r.gunning_fog), at),
        metric_cells(
            &s.sentence_length,
            integer,
            score(|r| r.average_sentence_length),
            at,
        ),
        metric_cells(&s.mean_dependency_distance, two_decimals, mdd, at),
        metric_cells(&s.tree_depth, integer, NOTHING.to_owned(), at),
        metric_cells(&s.subordinate_clauses, integer, NOTHING.to_owned(), at),
        metric_cells(&s.center_embedding, integer, NOTHING.to_owned(), at),
        metric_cells(
            &p.nominalization_ratio,
            worst_ratio,
            render_nominalizations(summary.nominalizations),
            at,
        ),
        count_cells(passive_voice_cell(summary)),
    ]
}

/// The cell with nothing to show: a count's worst value and position, a worst value without a
/// position, a metric without a whole-file value.
const NOTHING: &str = "-";

fn two_decimals(value: &f64) -> String {
    format!("{value:.2}")
}

fn integer(value: &usize) -> String {
    value.to_string()
}

fn absent(absence: Absence) -> String {
    format!("absent ({absence})")
}

fn count_cells(whole: String) -> [String; 3] {
    [NOTHING.to_owned(), NOTHING.to_owned(), whole]
}

/// A metric's worst value written by `format` (`none` without a candidate, `absent (…)`), its
/// unit's position written by `position` (`-` without one), and `whole`.
fn metric_cells<T, L>(
    worst: &MetricWorst<T, L>,
    format: fn(&T) -> String,
    whole: String,
    position: fn(&L) -> String,
) -> [String; 3] {
    let (value, at) = match worst {
        MetricWorst::Absent(absence) => (absent(*absence), None),
        MetricWorst::NoCandidate => ("none".to_owned(), None),
        MetricWorst::Found { value, at } => (format(value), at.as_ref()),
    };
    [
        value,
        at.map_or_else(|| NOTHING.to_owned(), position),
        whole,
    ]
}

/// A worst ratio: three decimals with its count; a ratio of 0, which names no passage, `0.000`
/// without a count.
fn worst_ratio(n: &NominalizationCount) -> String {
    if n.nominalizations == 0 {
        "0.000".to_owned()
    } else {
        render_nominalizations(*n)
    }
}

/// Passive voice's whole-file value: its count, with the parsed sentences holding one among all
/// parsed sentences.
fn passive_voice_cell<L>(summary: &Summary<L>) -> String {
    summary.passive_voice.map_or_else(
        || absent(Absence::NoParse),
        |v| {
            format!(
                "{} (in {} of {} sentences)",
                v.passives, v.sentences_with_passive, summary.parsed_sentences
            )
        },
    )
}

/// The lines of a table of `rows` (the header first, any number of columns): every column but
/// the last padded to its widest cell, two spaces between columns, each line indented by two
/// spaces.
pub fn layout<R: AsRef<[String]>>(rows: &[R]) -> Vec<String> {
    let columns = rows.iter().map(|row| row.as_ref().len()).max().unwrap_or(0);
    let widths: Vec<usize> = (0..columns)
        .map(|k| {
            rows.iter()
                .filter_map(|row| row.as_ref().get(k))
                .map(|cell| cell.chars().count())
                .max()
                .unwrap_or(0)
        })
        .collect();
    rows.iter()
        .map(|row| laid_out(row.as_ref(), &widths))
        .collect()
}

fn laid_out(cells: &[String], widths: &[usize]) -> String {
    let last = cells.len().saturating_sub(1);
    let padded: Vec<String> = cells
        .iter()
        .zip(widths)
        .enumerate()
        .map(|(k, (cell, &width))| {
            if k == last {
                cell.clone()
            } else {
                format!("{cell:<width$}")
            }
        })
        .collect();
    format!("  {}", padded.join("  "))
}

/// The summary of one file: M1's line (`notes.md: 3 prose spans, 42 words`), then the table of
/// its metrics: the header (`metric`, the summary's aggregate, `at`, `whole file`) and one row per
/// label of `METRICS`, in order.
pub fn render(path: &Path, summary: &FileSummary) -> String {
    let head = format!(
        "{}: {} prose spans, {} words",
        path.display(),
        summary.spans,
        summary.words
    );
    let table: Vec<[String; 4]> = std::iter::once(header(summary.aggregate, "whole file"))
        .chain(rows(summary))
        .collect();
    std::iter::once(head)
        .chain(layout(&table))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The cells of the run block's table, one row per label of `METRICS`: as `rows`, each unit's
/// position written `PATH:LINE:COL`.
pub fn run_rows(run: &RunSummary<'_>) -> [[String; 4]; 13] {
    labelled(cells(&run.metrics, path_line_column))
}

/// The run block `analyze` prints after the last file's table (delta 001 M7): the line
/// `run: N files, P prose spans, W words`, then the run's table: the header (`metric`, the
/// aggregate, `at`, `whole run`) and `run_rows`.
pub fn render_run(run: &RunSummary<'_>) -> String {
    let head = format!(
        "run: {} files, {} prose spans, {} words",
        run.files, run.metrics.spans, run.metrics.words
    );
    let table: Vec<[String; 4]> = std::iter::once(header(run.metrics.aggregate, "whole run"))
        .chain(run_rows(run))
        .collect();
    std::iter::once(head)
        .chain(layout(&table))
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_nominalizations(n: NominalizationCount) -> String {
    n.ratio().map_or_else(
        || absent(Absence::NoWords),
        |ratio| format!("{ratio:.3} ({} of {} words)", n.nominalizations, n.words),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{analyze, surface_counts};
    use crate::prose::prose;
    use crate::readability::readability;
    use proptest::prelude::*;

    /// The summary of a Markdown `source` analyzed without a parser.
    // why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
    #[allow(clippy::unwrap_used)]
    fn unparsed(source: &str) -> FileSummary {
        summarize(
            source,
            SourceFormat::Markdown,
            &analyze(source, SourceFormat::Markdown, &THRESHOLDS),
            Aggregate::Worst,
        )
        .unwrap()
    }

    /// Every passage metric's worst value absent, as in a file without sentences.
    const NO_WORST_PASSAGES: PassageWorsts<Span> = PassageWorsts {
        flesch_reading_ease: MetricWorst::Absent(Absence::NoSentences),
        flesch_kincaid_grade: MetricWorst::Absent(Absence::NoSentences),
        gunning_fog: MetricWorst::Absent(Absence::NoSentences),
        nominalization_ratio: MetricWorst::Absent(Absence::NoWords),
    };

    /// Every sentence metric's worst value absent, as in an unparsed file without sentences.
    const NO_WORST_SENTENCES: SentenceWorsts<Span> = SentenceWorsts {
        sentence_length: MetricWorst::Absent(Absence::NoSentences),
        mean_dependency_distance: MetricWorst::Absent(Absence::NoParse),
        tree_depth: MetricWorst::Absent(Absence::NoParse),
        subordinate_clauses: MetricWorst::Absent(Absence::NoParse),
        center_embedding: MetricWorst::Absent(Absence::NoParse),
    };

    fn nominal_paragraphs() -> impl Strategy<Value = String> {
        let word = prop::sample::select(vec![
            "the",
            "**decisions**",
            "implementation's",
            "cities",
            "rations",
            "we",
            "*Movement*.",
        ]);
        let para = prop::collection::vec(word, 1..10).prop_map(|w| format!("{}.", w.join(" ")));
        prop::collection::vec(para, 0..4).prop_map(|p| p.join("\n\n"))
    }

    fn paragraphs() -> impl Strategy<Value = String> {
        let word = prop::sample::select(vec!["alpha", "beta", "café", "x2"]);
        let para = prop::collection::vec(word, 1..8).prop_map(|w| w.join(" "));
        prop::collection::vec(para, 0..5).prop_map(|p| p.join("\n\n"))
    }

    proptest! {
        /// Given Markdown paragraphs
        /// When the file is summarized
        /// Then it counts the extracted spans and the words in them
        #[test]
        fn counts_the_extracted_spans_and_their_words(md in paragraphs()) {
            let spans = prose(&md, SourceFormat::Markdown);
            let (expected_spans, expected_words) = (
                spans.len(),
                spans.iter().map(|s| count_words(s.text())).sum::<usize>(),
            );
            let summary = unparsed(&md);
            prop_assert_eq!((summary.spans, summary.words), (expected_spans, expected_words));
            prop_assert_eq!(expected_words, count_words(&md));
        }

        /// Given Markdown paragraphs
        /// When the file is summarized
        /// Then its counts are its sentences' summed counts, their words are the file's words,
        /// and its scores are computed from those counts
        #[test]
        fn scores_the_summed_sentence_counts(md in paragraphs()) {
            let summary = unparsed(&md);
            prop_assert_eq!(summary.counts, surface_counts(&md, SourceFormat::Markdown));
            prop_assert_eq!(summary.counts.words, summary.words);
            prop_assert_eq!(summary.readability, readability(summary.counts));
        }

        /// Given Markdown paragraphs with nominalizations, markup and possessives
        /// When the file is summarized
        /// Then its nominalization count is the file's count from `analyze`, over the file's words
        #[test]
        fn nominalizations_are_the_analyzed_files(md in nominal_paragraphs()) {
            let summary = unparsed(&md);
            let thresholds = crate::analysis::Thresholds { max_sentence_len: 25, max_mdd: 3.0, max_tree_depth: 5, max_clauses: 2 };
            let file = crate::analysis::analyze(&md, SourceFormat::Markdown, &thresholds);
            prop_assert_eq!(summary.nominalizations, file.nominalizations);
            prop_assert_eq!(summary.nominalizations.words, summary.counts.words);
        }

        /// Given Markdown paragraphs
        /// When a code block and a heading are added
        /// Then the word count does not change
        #[test]
        fn code_and_headings_add_no_words(md in paragraphs()) {
            let more = format!("# Title words\n\n{md}\n\n```\nlet code = words;\n```\n");
            prop_assert_eq!(
                unparsed(&more).words,
                unparsed(&md).words
            );
        }

        /// Given Markdown paragraphs
        /// When every word is wrapped in emphasis
        /// Then the word count does not change
        #[test]
        fn emphasis_hides_no_words(md in paragraphs()) {
            let emphasize = |para: &str| para.split(' ').map(|w| format!("*{w}*")).collect::<Vec<_>>().join(" ");
            let emphasized = md.split("\n\n").map(emphasize).collect::<Vec<_>>().join("\n\n");
            prop_assert_eq!(
                unparsed(&emphasized).words,
                unparsed(&md).words
            );
        }
    }

    /// A paragraph of words, each drawn as two halves and wrapped in emphasis, strong or a link
    /// as a whole or around one half (intraword markup), optionally followed by a comma or full
    /// stop; paired with the same paragraph without markup.
    fn marked_and_stripped() -> impl Strategy<Value = (String, String)> {
        let shape = prop::sample::select(vec![
            "{a}{b}",
            "*{a}{b}*",
            "**{a}{b}**",
            "[{a}{b}](u)",
            "{a}*{b}*",
            "*{a}*{b}",
            "{a}**{b}**",
        ]);
        let word = (
            "[a-z]{1,6}",
            "[a-z]{1,6}",
            shape,
            prop::sample::select(vec!["", ",", "."]),
        )
            .prop_map(|(a, b, shape, p)| {
                let marked = shape.replace("{a}", &a).replace("{b}", &b);
                (format!("{marked}{p}"), format!("{a}{b}{p}"))
            });
        let para = prop::collection::vec(word, 1..10).prop_map(|words| {
            let (marked, stripped): (Vec<String>, Vec<String>) = words.into_iter().unzip();
            (marked.join(" "), stripped.join(" "))
        });
        prop::collection::vec(para, 1..4).prop_map(|paras| {
            let (marked, stripped): (Vec<String>, Vec<String>) = paras.into_iter().unzip();
            (marked.join("\n\n"), stripped.join("\n\n"))
        })
    }

    proptest! {
        /// Given paragraphs with inline markup around and inside words, and the same paragraphs
        /// stripped of it
        /// When both files are summarized
        /// Then they have the same word count, and it equals the sentences' summed words
        #[test]
        fn inline_markup_changes_no_word_count((marked, stripped) in marked_and_stripped()) {
            let (m, s) = (unparsed(&marked), unparsed(&stripped));
            prop_assert_eq!(m.words, s.words, "{:?}", marked);
            prop_assert_eq!(m.words, m.counts.words, "{:?}", marked);
        }
    }

    /// Given two paragraphs with bold, italic, link and intraword (`un*believ*able`) markup, and
    /// the same paragraphs without it
    /// When both are summarized
    /// Then both count 19 words
    #[test]
    fn markup_inside_a_word_keeps_one_word() {
        let marked = "The **proposal**, which the *executive* committee rejected after \
                      [extensive](https://x.y) deliberation, caused un*believ*able delays.\n\n\
                      A second **paragraph** with _emphasis_ here.\n";
        let stripped = "The proposal, which the executive committee rejected after extensive \
                        deliberation, caused unbelievable delays.\n\nA second paragraph with \
                        emphasis here.\n";
        let words = |md: &str| unparsed(md).words;
        assert_eq!((words(marked), words(stripped)), (19, 19));
    }

    /// Given a summary of 3 spans and 42 words for `notes.md`
    /// When it is rendered
    /// Then the line reads `notes.md: 3 prose spans, 42 words`
    #[test]
    fn renders_one_line_per_file() {
        let summary = FileSummary {
            spans: 3,
            words: 42,
            counts: SurfaceCounts::default(),
            readability: None,
            nominalizations: NominalizationCount::default(),
            mean_dependency_distance: Err(Absence::NoParse),
            passive_voice: None,
            parsed_sentences: 0,
            aggregate: Aggregate::Worst,
            worst_passages: NO_WORST_PASSAGES,
            worst_sentences: NO_WORST_SENTENCES,
        };
        assert_eq!(
            render(Path::new("notes.md"), &summary).lines().next(),
            Some("notes.md: 3 prose spans, 42 words")
        );
    }

    /// The `worst`, `at` and `whole file` cells of the table row of `name`, if the row is there:
    /// a row's cells hold no two spaces in a row, so two spaces part them.
    fn cells<'a>(rendered: &'a str, name: &str) -> Option<[&'a str; 3]> {
        rendered.lines().skip(1).find_map(|line| {
            let mut parts = line
                .split("  ")
                .map(str::trim)
                .filter(|cell| !cell.is_empty());
            (parts.next() == Some(name)).then_some(())?;
            let found: Vec<&str> = parts.collect();
            found.try_into().ok()
        })
    }

    /// The `whole file` cell of the table row of `name`, if the row is there.
    fn whole_file<'a>(rendered: &'a str, name: &str) -> Option<&'a str> {
        cells(rendered, name).map(|[_, _, whole]| whole)
    }

    /// The span of `range` in `source`.
    // why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
    #[allow(clippy::unwrap_used)]
    fn span_of(source: &str, range: Range<usize>) -> Span {
        let index = LineIndex::new(source);
        Span {
            start: index.position(range.start).unwrap(),
            end: index.position(range.end).unwrap(),
        }
    }

    /// Given a summary of 100 words, 4 sentences, 150 syllables and 10 complex words in one
    /// passage at 1:1, with its longest sentence of 40 words at 3:1
    /// When it is rendered
    /// Then a table follows M1's line: the header `metric`, `worst`, `at`, `whole file`, then one
    /// row per metric with the counts, the four scores to 2 decimals, the worst values at their
    /// positions, and the absent syntactic metrics, each column but the last padded to its widest
    /// cell (M6 criterion 8)
    #[test]
    fn renders_counts_and_scores() {
        let counts = SurfaceCounts {
            words: 100,
            sentences: 4,
            syllables: 150,
            complex_words: 10,
        };
        let r = readability(counts).unwrap();
        let source = "a\n\nb\n";
        let (first, third) = (Some(span_of(source, 0..1)), Some(span_of(source, 3..4)));
        let nominalizations = NominalizationCount {
            nominalizations: 5,
            words: 100,
        };
        let found = |value| MetricWorst::Found { value, at: first };
        let summary = FileSummary {
            spans: 4,
            words: 100,
            counts,
            readability: Some(r),
            nominalizations,
            mean_dependency_distance: Err(Absence::NoParse),
            passive_voice: None,
            parsed_sentences: 0,
            aggregate: Aggregate::Worst,
            worst_passages: PassageWorsts {
                flesch_reading_ease: found(r.flesch_reading_ease),
                flesch_kincaid_grade: found(r.flesch_kincaid_grade),
                gunning_fog: found(r.gunning_fog),
                nominalization_ratio: MetricWorst::Found {
                    value: nominalizations,
                    at: first,
                },
            },
            worst_sentences: SentenceWorsts {
                sentence_length: MetricWorst::Found {
                    value: 40,
                    at: third,
                },
                ..NO_WORST_SENTENCES
            },
        };
        assert_eq!(
            render(Path::new("notes.md"), &summary),
            "notes.md: 4 prose spans, 100 words\n\
             \x20 metric                    worst                   at   whole file\n\
             \x20 sentences                 -                       -    4\n\
             \x20 syllables                 -                       -    150\n\
             \x20 complex words             -                       -    10\n\
             \x20 Flesch Reading Ease       54.56                   1:1  54.56\n\
             \x20 Flesch-Kincaid Grade      11.86                   1:1  11.86\n\
             \x20 Gunning Fog               14.00                   1:1  14.00\n\
             \x20 sentence length           40                      3:1  25.00\n\
             \x20 mean dependency distance  absent (no parse)       -    absent (no parse)\n\
             \x20 tree depth                absent (no parse)       -    -\n\
             \x20 subordinate clauses       absent (no parse)       -    -\n\
             \x20 center-embedding          absent (no parse)       -    -\n\
             \x20 nominalization ratio      0.050 (5 of 100 words)  1:1  0.050 (5 of 100 words)\n\
             \x20 passive voice             -                       -    absent (no parse)"
        );
    }

    /// Given a file without sentences
    /// When its summary is rendered
    /// Then the counts are 0 and each score row says the scores are absent, in `whole file`
    #[test]
    fn renders_absent_metrics() {
        let rendered = render(Path::new("h.md"), &unparsed("# Only a heading\n"));
        assert_eq!(
            rendered.lines().next(),
            Some("h.md: 0 prose spans, 0 words")
        );
        for name in ["sentences", "syllables", "complex words"] {
            assert_eq!(whole_file(&rendered, name), Some("0"), "{rendered}");
        }
        for name in [
            "Flesch Reading Ease",
            "Flesch-Kincaid Grade",
            "Gunning Fog",
            "sentence length",
        ] {
            assert_eq!(
                whole_file(&rendered, name),
                Some("absent (no sentences)"),
                "{rendered}"
            );
        }
        assert_eq!(
            whole_file(&rendered, "nominalization ratio"),
            Some("absent (no words)"),
            "{rendered}"
        );
        assert_eq!(
            whole_file(&rendered, "passive voice"),
            Some("absent (no parse)"),
            "{rendered}"
        );
    }

    /// Given an empty file and a file of only a heading
    /// When it is summarized and rendered
    /// Then it has no nominalization ratio, and its row says so
    #[test]
    fn empty_file_has_no_nominalization_ratio() {
        for source in ["", "# Only a heading\n"] {
            let summary = unparsed(source);
            assert_eq!(summary.nominalizations.ratio(), None, "{source:?}");
            let rendered = render(Path::new("e.md"), &summary);
            assert_eq!(
                whole_file(&rendered, "nominalization ratio"),
                Some("absent (no words)"),
                "{source:?}"
            );
        }
    }

    /// Parses the NOMZ sentence into UDPipe's tokens and every other sentence into a chain of
    /// its words (each headed by the next), tagged `NOUN` with lemma `_`.
    struct NounParser;

    impl crate::dependency::Parser for NounParser {
        type Error = std::convert::Infallible;

        fn parse(&mut self, sentence: &str) -> Result<crate::dependency::Parse, Self::Error> {
            if sentence == crate::testing::NOMZ_TEXT {
                let tokens = crate::testing::tokens_from_conllu(crate::testing::NOMZ_CONLLU);
                return Ok(crate::dependency::Parse::Tokens(tokens));
            }
            let forms: Vec<&str> = sentence.split_whitespace().collect();
            let tokens = (1..=forms.len())
                .map(|id| crate::dependency::Token {
                    id,
                    form: forms[id - 1].to_owned(),
                    lemma: "_".to_owned(),
                    upostag: "NOUN".to_owned(),
                    head: if id == forms.len() { 0 } else { id + 1 },
                    deprel: if id == forms.len() { "root" } else { "dep" }.to_owned(),
                })
                .collect();
            Ok(crate::dependency::Parse::Tokens(tokens))
        }
    }

    const THRESHOLDS: crate::analysis::Thresholds = crate::analysis::Thresholds {
        max_sentence_len: 25,
        max_mdd: 3.0,
        max_tree_depth: 5,
        max_clauses: 2,
    };

    // why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
    #[allow(clippy::unwrap_used)]
    fn parsed(source: &str) -> FileAnalysis {
        crate::analysis::analyze_parsed(
            source,
            SourceFormat::Markdown,
            &THRESHOLDS,
            &mut NounParser,
        )
        .unwrap()
    }

    proptest! {
        /// Given paragraphs with nominalizations, markup and possessives, and their analysis
        /// with a parser
        /// When it is summarized with that analysis
        /// Then it keeps every surface field of the unparsed summary and takes the parse's mean
        /// dependency distance, passive voice, parsed sentences, nominalizations and worst
        /// values, located in the source (M5 P14; M6 T6, T7)
        #[test]
        fn summarize_takes_the_parse_metrics(md in nominal_paragraphs()) {
            let surface = unparsed(&md);
            let file = parsed(&md);
            let summary = summarize(&md, SourceFormat::Markdown, &file, Aggregate::Worst).unwrap();
            let (voice, parsed_sentences) = passive_voice(&file);
            let index = LineIndex::new(&md);
            prop_assert_eq!(summary, FileSummary {
                spans: surface.spans,
                words: surface.words,
                counts: surface.counts,
                readability: surface.readability,
                nominalizations: file.nominalizations,
                mean_dependency_distance: file.mean_dependency_distance(),
                passive_voice: voice,
                parsed_sentences,
                aggregate: Aggregate::Worst,
                worst_passages: located_passages(passage_worsts(&file, Aggregate::Worst), &index).unwrap(),
                worst_sentences: located_sentences(sentence_worsts(&file, Aggregate::Worst), &index).unwrap(),
            });
        }
    }

    /// Given the NOMZ sentence, whose `NOUN` tokens hold 3 nominalizations and whose surface
    /// words hold 4 (`commission` is a verb there)
    /// When its summary takes the parse
    /// Then the summary counts 3, and the parse's distance and passives are present
    #[test]
    fn summarize_counts_the_parsed_nominalizations() {
        let surface = unparsed(crate::testing::NOMZ_TEXT);
        let summary = summarize(
            crate::testing::NOMZ_TEXT,
            SourceFormat::Markdown,
            &parsed(crate::testing::NOMZ_TEXT),
            Aggregate::Worst,
        )
        .unwrap();
        assert_eq!(surface.nominalizations.nominalizations, 4);
        assert_eq!(summary.nominalizations.nominalizations, 3);
        assert!(summary.mean_dependency_distance.is_ok());
        assert_eq!(
            summary.passive_voice,
            Some(PassiveVoice {
                passives: 0,
                sentences_with_passive: 0
            })
        );
    }

    /// Given the PASSIVE sentence and a parser that finds every sentence too long for the model
    /// When its summary takes that parse and is rendered
    /// Then no sentence was parsed, so passive voice is absent, not zero, and its row says
    /// `absent (no parse)` (M4)
    #[test]
    fn passive_voice_is_absent_when_every_sentence_is_too_long() {
        let source = crate::testing::PASSIVE_TEXT;
        let file = crate::analysis::analyze_parsed(
            source,
            SourceFormat::Markdown,
            &THRESHOLDS,
            &mut crate::testing::EveryTooLong,
        )
        .unwrap();
        let summary = summarize(source, SourceFormat::Markdown, &file, Aggregate::Worst).unwrap();
        assert_eq!(summary.passive_voice, None);
        let rendered = render(Path::new("p.md"), &summary);
        assert_eq!(
            whole_file(&rendered, "passive voice"),
            Some("absent (no parse)"),
            "{rendered}"
        );
    }

    /// Given `Go.` and `Stop!`, and `Yes no.` (two content tokens), each parsed without a
    /// content dependency
    /// When the summary takes that parse and is rendered
    /// Then the file was parsed, so its mean dependency distance reads `absent (no content
    /// dependency)`, not `absent (no parse)` (File metrics, M3a)
    #[test]
    fn a_parsed_file_without_content_dependency_names_that_reason() {
        for source in ["Go.\n\nStop!\n", "Yes no.\n"] {
            let file = crate::analysis::analyze_parsed(
                source,
                SourceFormat::Markdown,
                &THRESHOLDS,
                &mut crate::testing::ProjectedRoots,
            )
            .unwrap();
            let summary =
                summarize(source, SourceFormat::Markdown, &file, Aggregate::Worst).unwrap();
            let rendered = render(Path::new("go.md"), &summary);
            assert_eq!(
                whole_file(&rendered, "mean dependency distance"),
                Some("absent (no content dependency)"),
                "{rendered}"
            );
        }
    }

    /// Given the NOMZ sentence
    /// When it is summarized and rendered
    /// Then the nominalization row gives the ratio 4/14 to 3 decimals and its counts
    #[test]
    fn renders_the_nominalization_ratio() {
        let summary = unparsed(crate::testing::NOMZ_TEXT);
        let rendered = render(Path::new("n.md"), &summary);
        assert_eq!(
            whole_file(&rendered, "nominalization ratio"),
            Some("0.286 (4 of 14 words)")
        );
    }

    proptest! {
        /// Given generated paragraphs, with nominalizations and markup
        /// When their summary is rendered
        /// Then M1's line is followed by the header and exactly one row per metric, in order,
        /// each holding the summary's value or its absence under `whole file`
        #[test]
        fn the_table_has_one_row_per_metric(md in nominal_paragraphs()) {
            let summary = unparsed(&md);
            let rendered = render(Path::new("f.md"), &summary);
            let lines: Vec<&str> = rendered.lines().collect();
            prop_assert_eq!(lines.len(), 2 + METRICS.len(), "{}", rendered);
            prop_assert!(lines[1].trim_start().starts_with("metric"));
            for (line, name) in lines[2..].iter().zip(METRICS) {
                prop_assert!(line.trim_start().starts_with(name), "{} vs {}", line, name);
            }
            let c = summary.counts;
            for (name, count) in [("sentences", c.sentences), ("syllables", c.syllables), ("complex words", c.complex_words)] {
                let expected = count.to_string();
                prop_assert_eq!(whole_file(&rendered, name), Some(expected.as_str()));
            }
            let fre = summary.readability.map_or("absent (no sentences)".to_owned(), |r| format!("{:.2}", r.flesch_reading_ease));
            prop_assert_eq!(whole_file(&rendered, "Flesch Reading Ease"), Some(fre.as_str()));
            let fog = summary.readability.map_or("absent (no sentences)".to_owned(), |r| format!("{:.2}", r.gunning_fog));
            prop_assert_eq!(whole_file(&rendered, "Gunning Fog"), Some(fog.as_str()));
            prop_assert_eq!(whole_file(&rendered, "mean dependency distance"), Some("absent (no parse)"));
            prop_assert_eq!(whole_file(&rendered, "passive voice"), Some("absent (no parse)"));
            let n = summary.nominalizations;
            let ratio = n.ratio().map_or("absent (no words)".to_owned(), |r| format!("{r:.3} ({} of {} words)", n.nominalizations, n.words));
            prop_assert_eq!(whole_file(&rendered, "nominalization ratio"), Some(ratio.as_str()));
        }
    }

    mod passive_voice_counts {
        use super::THRESHOLDS;
        use crate::analysis::{analyze, analyze_parsed};
        use crate::prose::SourceFormat;
        use crate::summary::{PassiveVoice, passive_voice};
        use crate::testing::{
            EveryTooLong, FixtureParser, PASSIVE_CONLLU, PASSIVE_TEXT, any_file_analysis,
            tokens_from_conllu,
        };
        use proptest::prelude::*;

        proptest! {
            /// Given any analysis (no parser, every sentence too long, mixed, every sentence
            /// parsed; 0..=2 constructions per parsed sentence)
            /// When its passive voice is counted
            /// Then it is present exactly when a sentence was parsed, counts the file's passives
            /// and at most that many sentences with one, none exactly when there is no passive,
            /// and the parsed sentences are those with a tree (P18)
            #[test]
            fn passive_voice_counts_constructions_and_their_sentences(file in any_file_analysis()) {
                let (voice, parsed) = passive_voice(&file);
                let with_tree = file.sentences.iter().filter(|s| s.syntax.parsed().is_some()).count();
                prop_assert_eq!(parsed, with_tree);
                prop_assert_eq!(voice.is_some(), parsed > 0);
                prop_assert_eq!(voice.map(|v| v.passives), file.passives);
                if let Some(v) = voice {
                    prop_assert!(v.sentences_with_passive <= parsed.min(v.passives), "{:?} of {}", v, parsed);
                    prop_assert_eq!(v.sentences_with_passive == 0, v.passives == 0, "{:?}", v);
                }
            }
        }

        /// Given `PASSIVE_TEXT` (two passive constructions in one sentence) parsed from
        /// `PASSIVE_CONLLU`, found too long for the model, and not parsed
        /// When its passive voice is counted
        /// Then the parse gives 2 passives in 1 of 1 parsed sentences; the other two give none
        /// and 0 parsed sentences (W5)
        #[test]
        fn passive_voice_counts_the_sentences_holding_one() {
            let format = SourceFormat::Markdown;
            let mut parser = FixtureParser(vec![(
                PASSIVE_TEXT.to_owned(),
                tokens_from_conllu(PASSIVE_CONLLU),
            )]);
            let parsed = analyze_parsed(PASSIVE_TEXT, format, &THRESHOLDS, &mut parser).unwrap();
            assert_eq!(
                passive_voice(&parsed),
                (
                    Some(PassiveVoice {
                        passives: 2,
                        sentences_with_passive: 1
                    }),
                    1
                )
            );
            let too_long =
                analyze_parsed(PASSIVE_TEXT, format, &THRESHOLDS, &mut EveryTooLong).unwrap();
            assert_eq!(passive_voice(&too_long), (None, 0));
            let unparsed = analyze(PASSIVE_TEXT, format, &THRESHOLDS);
            assert_eq!(passive_voice(&unparsed), (None, 0));
        }
    }

    mod located {
        use super::THRESHOLDS;
        use crate::analysis::{FileAnalysis, Thresholds, analyze};
        use crate::diagnostic::{Diagnostic, diagnostics};
        use crate::passage::{passage_bounds, passages};
        use crate::position::LineIndex;
        use crate::position::Position;
        use crate::prose::SourceFormat;
        use crate::summary::{FileSummary, Span, located_passages, located_sentences, summarize};
        use crate::testing::markdown_document;
        use crate::worst::{Aggregate, MetricWorst, passage_worsts, sentence_worsts};
        use proptest::prelude::*;
        use proptest::test_runner::TestCaseError;
        use std::ops::Range;

        /// Every sentence flagged (no sentence has fewer than 1 word), so the i-th diagnostic is
        /// the i-th sentence's.
        const EVERY_SENTENCE: Thresholds = Thresholds {
            max_sentence_len: 0,
            ..THRESHOLDS
        };

        /// The location of a found worst value.
        fn at<T, L: Clone>(worst: &MetricWorst<T, L>) -> Option<L> {
            match worst {
                MetricWorst::Found { at, .. } => at.clone(),
                MetricWorst::Absent(_) | MetricWorst::NoCandidate => None,
            }
        }

        /// The source character at a 1-based line and column (columns in scalar values).
        fn char_at(source: &str, p: Position) -> Option<char> {
            source
                .split('\n')
                .nth(p.line() - 1)?
                .chars()
                .nth(p.column() - 1)
        }

        fn first_char(source: &str, range: &Range<usize>) -> Option<char> {
            source[range.clone()].chars().next()
        }

        /// A document's analysis with every sentence flagged, its diagnostics and its summary.
        fn measured(
            d: &str,
        ) -> Result<(FileAnalysis, Vec<Diagnostic>, FileSummary), TestCaseError> {
            let fail = |e: crate::position::PositionError| TestCaseError::fail(e.to_string());
            let file = analyze(d, SourceFormat::Markdown, &EVERY_SENTENCE);
            let found = diagnostics(d, &file, &EVERY_SENTENCE).map_err(fail)?;
            let summary =
                summarize(d, SourceFormat::Markdown, &file, Aggregate::Worst).map_err(fail)?;
            prop_assert_eq!(found.len(), file.sentences.len());
            Ok((file, found, summary))
        }

        /// P19 for sentence length: located at the diagnostic of the core's worst sentence.
        fn sentence_law(d: &str) -> Result<(), TestCaseError> {
            let (file, found, summary) = measured(d)?;
            let located = at(&summary.worst_sentences.sentence_length);
            let Some(range) = at(&sentence_worsts(&file, Aggregate::Worst).sentence_length) else {
                prop_assert_eq!(located, None);
                return Ok(());
            };
            let i = file.sentences.iter().position(|s| s.source_range == range);
            let i = i.ok_or_else(|| TestCaseError::fail("the worst sentence is no sentence"))?;
            let expected = Span {
                start: found[i].start,
                end: found[i].end,
            };
            prop_assert_eq!(located, Some(expected));
            prop_assert_eq!(char_at(d, expected.start), first_char(d, &range));
            Ok(())
        }

        /// P19 for the passage metrics: each located from its first sentence's diagnostic start
        /// to its last sentence's diagnostic end.
        fn passage_law(d: &str) -> Result<(), TestCaseError> {
            let (file, found, summary) = measured(d)?;
            let words: Vec<usize> = file.sentences.iter().map(|s| s.counts.words).collect();
            let bounds = passage_bounds(&words);
            let all = passages(&file.sentences);
            let (core, got) = (
                passage_worsts(&file, Aggregate::Worst),
                summary.worst_passages,
            );
            for (name, range, located) in [
                (
                    "FRE",
                    at(&core.flesch_reading_ease),
                    at(&got.flesch_reading_ease),
                ),
                (
                    "FKGL",
                    at(&core.flesch_kincaid_grade),
                    at(&got.flesch_kincaid_grade),
                ),
                ("Fog", at(&core.gunning_fog), at(&got.gunning_fog)),
                (
                    "ratio",
                    at(&core.nominalization_ratio),
                    at(&got.nominalization_ratio),
                ),
            ] {
                let Some(range) = range else {
                    prop_assert_eq!(located, None, "{}", name);
                    continue;
                };
                let k = all.iter().position(|p| p.source_range == range);
                let r = bounds[k.ok_or_else(|| TestCaseError::fail("no passage"))?].clone();
                let expected = Span {
                    start: found[r.start].start,
                    end: found[r.end - 1].end,
                };
                prop_assert_eq!(located, Some(expected), "{}", name);
                let first = first_char(d, &file.sentences[r.start].source_range);
                prop_assert_eq!(char_at(d, expected.start), first, "{}", name);
            }
            Ok(())
        }

        proptest! {
            /// Given a Markdown document with every sentence flagged
            /// When it is summarized
            /// Then the worst sentence length is located where that sentence's diagnostic is,
            /// and each worst passage from its first sentence's start to its last sentence's
            /// end; the source character at the start is that sentence's first (P19)
            #[test]
            fn worst_values_are_located_where_their_sentences_diagnostics_are(d in markdown_document()) {
                sentence_law(&d)?;
                passage_law(&d)?;
            }
        }

        fn line_column(p: Position) -> (usize, usize) {
            (p.line(), p.column())
        }

        proptest! {
            /// Given a Markdown document
            /// When it is summarized under each aggregate
            /// Then its passage and sentence values are the core's under that aggregate, each
            /// range located in the source (P8)
            #[test]
            fn the_summary_holds_the_aggregate_it_was_given(d in markdown_document()) {
                let fail = |e: crate::position::PositionError| TestCaseError::fail(e.to_string());
                let file = analyze(&d, SourceFormat::Markdown, &THRESHOLDS);
                let index = LineIndex::new(&d);
                for a in [Aggregate::Worst, Aggregate::P90] {
                    let s = summarize(&d, SourceFormat::Markdown, &file, a).map_err(fail)?;
                    let passages = located_passages(passage_worsts(&file, a), &index).map_err(fail)?;
                    let sentences = located_sentences(sentence_worsts(&file, a), &index).map_err(fail)?;
                    prop_assert_eq!(s.worst_passages, passages, "{:?}", a);
                    prop_assert_eq!(s.worst_sentences, sentences, "{:?}", a);
                }
            }
        }

        /// Given `passages.md` (15 sentences, 5 passages)
        /// When it is summarized under `P90`
        /// Then sentence length is 11 starting at 3:82, and FKGL 7.66 from 3:82 to 11:20, as
        /// under `Worst` (W3)
        #[test]
        fn the_passages_fixtures_p90_values_are_located() {
            let source = include_str!("../tests/fixtures/passages.md");
            let file = analyze(source, SourceFormat::Markdown, &THRESHOLDS);
            let summary = summarize(source, SourceFormat::Markdown, &file, Aggregate::P90).unwrap();
            let length = summary.worst_sentences.sentence_length;
            let MetricWorst::Found {
                value: 11,
                at: Some(span),
            } = length
            else {
                panic!("{length:?}");
            };
            assert_eq!(line_column(span.start), (3, 82));
            let fkgl = summary.worst_passages.flesch_kincaid_grade;
            let MetricWorst::Found {
                value,
                at: Some(span),
            } = fkgl
            else {
                panic!("{fkgl:?}");
            };
            assert_eq!(format!("{value:.2}"), "7.66");
            assert_eq!(
                (line_column(span.start), line_column(span.end)),
                ((3, 82), (11, 20))
            );
        }

        /// Given `long.md` (one passage: its three sentences from 3:1 to 5:22)
        /// When it is summarized
        /// Then FRE, FKGL and Fog are located from 3:1 to 5:22, sentence length starts at 3:20,
        /// and the ratio of 0 has no location (W3)
        #[test]
        fn the_long_fixtures_worst_values_are_located() {
            let source = include_str!("../tests/fixtures/long.md");
            let file = analyze(source, SourceFormat::Markdown, &THRESHOLDS);
            let summary =
                summarize(source, SourceFormat::Markdown, &file, Aggregate::Worst).unwrap();
            let w = summary.worst_passages;
            for located in [
                at(&w.flesch_reading_ease),
                at(&w.flesch_kincaid_grade),
                at(&w.gunning_fog),
            ] {
                let span = located.map(|s| (line_column(s.start), line_column(s.end)));
                assert_eq!(span, Some(((3, 1), (5, 22))));
            }
            assert_eq!(at(&w.nominalization_ratio), None);
            let length = at(&summary.worst_sentences.sentence_length);
            assert_eq!(length.map(|s| line_column(s.start)), Some((3, 20)));
        }
    }

    mod units {
        use super::THRESHOLDS;
        use crate::analysis::{FileAnalysis, analyze};
        use crate::passage::passages;
        use crate::position::{LineIndex, Position, PositionError};
        use crate::prose::SourceFormat;
        use crate::summary::{Span, locate_units};
        use crate::testing::{any_file_analysis, markdown_document, source_for};
        use proptest::prelude::*;
        use proptest::test_runner::TestCaseError;
        use std::ops::Range;

        /// P15: every sentence of `file` located at its source range's positions, in order, and
        /// every passage of its sentences in passage order with its range's positions.
        fn units_law(source: &str, file: &FileAnalysis) -> Result<(), TestCaseError> {
            let fail = |e: PositionError| TestCaseError::fail(e.to_string());
            let index = LineIndex::new(source);
            let span = |r: &Range<usize>| -> Result<Span, TestCaseError> {
                Ok(Span {
                    start: index.position(r.start).map_err(fail)?,
                    end: index.position(r.end).map_err(fail)?,
                })
            };
            let units = locate_units(source, file).map_err(fail)?;
            let sentences = file
                .sentences
                .iter()
                .map(|s| span(&s.source_range))
                .collect::<Result<Vec<Span>, TestCaseError>>()?;
            prop_assert_eq!(units.sentences, sentences);
            let all = passages(&file.sentences)
                .into_iter()
                .map(|p| Ok((span(&p.source_range)?, p)))
                .collect::<Result<Vec<_>, TestCaseError>>()?;
            prop_assert_eq!(units.passages, all);
            Ok(())
        }

        proptest! {
            /// Given a Markdown document's analysis and a synthetic analysis with its source
            /// When their units are located
            /// Then each sentence and each passage is at its source range's positions, in order;
            /// a source one byte short of the last sentence's end is out of bounds (P15)
            #[test]
            fn every_unit_is_located_at_its_source_range(
                d in markdown_document(),
                file in any_file_analysis(),
            ) {
                units_law(&d, &analyze(&d, SourceFormat::Markdown, &THRESHOLDS))?;
                let source = source_for(&file);
                units_law(&source, &file)?;
                if let Some(last) = file.sentences.last() {
                    let short = &source[..source.len() - 1];
                    prop_assert_eq!(
                        locate_units(short, &file),
                        Err(PositionError::OutOfBounds { offset: last.source_range.end, len: short.len() })
                    );
                }
            }
        }

        fn line_column(p: Position) -> (usize, usize) {
            (p.line(), p.column())
        }

        /// Given `passages.md` (15 sentences on lines 3, 5, 7, 9 and 11)
        /// When its units are located
        /// Then its sentences start where the fixture's lines put them; its 5 passages start at
        /// 3:1, 3:25, 3:44, 3:82 and 3:82, the sliding one from 3:82 ending at 11:20 and the
        /// coverage passage at 11:59 (W7)
        #[test]
        fn the_passages_fixtures_units_are_located() {
            let source = include_str!("../tests/fixtures/passages.md");
            let file = analyze(source, SourceFormat::Markdown, &THRESHOLDS);
            let units = locate_units(source, &file).unwrap();
            let starts: Vec<(usize, usize)> = units
                .sentences
                .iter()
                .map(|s| line_column(s.start))
                .collect();
            assert_eq!(
                starts,
                [
                    (3, 1),
                    (3, 25),
                    (3, 44),
                    (3, 82),
                    (3, 123),
                    (5, 1),
                    (5, 107),
                    (5, 198),
                    (7, 1),
                    (7, 38),
                    (7, 69),
                    (7, 98),
                    (9, 1),
                    (11, 1),
                    (11, 21)
                ]
            );
            let passages: Vec<((usize, usize), (usize, usize))> = units
                .passages
                .iter()
                .map(|(s, _)| (line_column(s.start), line_column(s.end)))
                .collect();
            assert_eq!(
                passages.iter().map(|p| p.0).collect::<Vec<_>>(),
                [(3, 1), (3, 25), (3, 44), (3, 82), (3, 82)]
            );
            assert_eq!(passages[3].1, (11, 20));
            assert_eq!(passages[4].1, (11, 59));
        }
    }

    mod run {
        use super::THRESHOLDS;
        use super::cells::{expected, line_column};
        use crate::analysis::{Absence, analyze};
        use crate::nominalization::NominalizationCount;
        use crate::position::Position;
        use crate::prose::SourceFormat;
        use crate::readability::{SurfaceCounts, readability};
        use crate::summary::{
            FileSummary, PassiveVoice, RunFile, RunSpan, RunSummary, layout, render_run, rows,
            run_rows, summarize_run,
        };
        use crate::syntax::DependencyDistance;
        use crate::testing::{
            METRIC_NAMES, Run, any_run, found, harder_of, measured_run as measured, nine, run_files,
        };
        use crate::worst::{Aggregate, MetricWorst, Worst, worse};
        use proptest::prelude::*;
        use proptest::test_runner::TestCaseError;

        fn aggregate() -> impl Strategy<Value = Aggregate> {
            prop_oneof![Just(Aggregate::Worst), Just(Aggregate::P90)]
        }

        /// P17: the run's counts are the sums of its files'.
        fn sums_law(run: &RunSummary<'_>, files: &[RunFile<'_>]) -> Result<(), TestCaseError> {
            let sum =
                |f: fn(&FileSummary) -> usize| files.iter().map(|x| f(x.summary)).sum::<usize>();
            let m = &run.metrics;
            prop_assert_eq!(run.files, files.len());
            prop_assert_eq!(m.spans, sum(|s| s.spans));
            prop_assert_eq!(m.words, sum(|s| s.words));
            prop_assert_eq!(m.counts.words, sum(|s| s.counts.words));
            prop_assert_eq!(m.counts.sentences, sum(|s| s.counts.sentences));
            prop_assert_eq!(m.counts.syllables, sum(|s| s.counts.syllables));
            prop_assert_eq!(m.counts.complex_words, sum(|s| s.counts.complex_words));
            prop_assert_eq!(
                m.nominalizations.nominalizations,
                sum(|s| s.nominalizations.nominalizations)
            );
            prop_assert_eq!(m.nominalizations.words, sum(|s| s.nominalizations.words));
            prop_assert_eq!(m.parsed_sentences, sum(|s| s.parsed_sentences));
            Ok(())
        }

        /// P18 and P19: passives summed over the files that have them; the whole run's scores
        /// and mean dependency distance from its summed counts and dependencies.
        fn whole_run_law(run: &RunSummary<'_>, files: &[RunFile<'_>]) -> Result<(), TestCaseError> {
            let m = &run.metrics;
            let present: Vec<PassiveVoice> = files
                .iter()
                .filter_map(|f| f.summary.passive_voice)
                .collect();
            let passives = (!present.is_empty()).then(|| PassiveVoice {
                passives: present.iter().map(|p| p.passives).sum(),
                sentences_with_passive: present.iter().map(|p| p.sentences_with_passive).sum(),
            });
            prop_assert_eq!(m.passive_voice, passives);
            let counts: SurfaceCounts = files.iter().map(|f| f.summary.counts).sum();
            prop_assert_eq!(m.readability, readability(counts));
            let parsed: usize = files.iter().map(|f| f.summary.parsed_sentences).sum();
            let mdd = if parsed == 0 {
                Err(Absence::NoParse)
            } else {
                files
                    .iter()
                    .filter_map(|f| f.analysis.dependency_distance)
                    .sum::<DependencyDistance>()
                    .mean()
                    .ok_or(Absence::NoContentDependency)
            };
            prop_assert_eq!(m.mean_dependency_distance, mdd);
            Ok(())
        }

        /// P20 under `Worst`: each run value is the fold of the files' values, located with the
        /// path of its file (the earlier file on a tie).
        fn fold_law(run: &RunSummary<'_>, files: &[RunFile<'_>]) -> Result<(), TestCaseError> {
            let got = nine(&run.metrics.worst_passages, &run.metrics.worst_sentences);
            for (m, got) in got.iter().enumerate() {
                let folded = files.iter().fold(None, |acc, f| {
                    let w = nine(&f.summary.worst_passages, &f.summary.worst_sentences);
                    let tagged = found(&w[m]).map(|(v, at)| Worst {
                        value: v.rank,
                        unit: (v, at.map(|span| RunSpan { path: f.path, span })),
                    });
                    worse(harder_of(m), acc, tagged)
                });
                prop_assert_eq!(found(got), folded.map(|w| w.unit), "{}", METRIC_NAMES[m]);
            }
            Ok(())
        }

        /// P20 under both aggregates: a located passage value lies at a passage of its file, a
        /// sentence value at a sentence of its file.
        fn unit_law(run: &RunSummary<'_>, files: &[RunFile<'_>]) -> Result<(), TestCaseError> {
            let got = nine(&run.metrics.worst_passages, &run.metrics.worst_sentences);
            for (m, got) in got.iter().enumerate() {
                let Some((_, Some(at))) = found(got) else {
                    continue;
                };
                let file = files.iter().find(|f| f.path == at.path);
                let holds = file.is_some_and(|f| {
                    if m < 4 {
                        f.units.passages.iter().any(|(s, _)| *s == at.span)
                    } else {
                        f.units.sentences.contains(&at.span)
                    }
                });
                prop_assert!(
                    holds,
                    "{}: {:?} is no unit of its file",
                    METRIC_NAMES[m],
                    at
                );
            }
            Ok(())
        }

        proptest! {
            /// Given a run of 0..=4 files and an aggregate
            /// When the run is summarized
            /// Then there is a run summary exactly from two files on; it holds the file count, the
            /// files' summed counts, passives and whole-run values from the sums, and its
            /// aggregate (P16-P19)
            #[test]
            fn a_run_sums_its_files(run in any_run(), a in aggregate()) {
                let measured = measured(&run, a)?;
                let files = run_files(&run, &measured);
                let got = summarize_run(&files, a);
                prop_assert_eq!(got.is_none(), run.len() < 2);
                if let Some(r) = got {
                    prop_assert_eq!(r.metrics.aggregate, a);
                    sums_law(&r, &files)?;
                    whole_run_law(&r, &files)?;
                }
            }

            /// Given a run of 0..=4 files and an aggregate
            /// When the run is summarized
            /// Then under `Worst` each value is the fold of the files' values with its file's
            /// path, and under both aggregates each located value lies at a unit of its file (P20)
            #[test]
            fn a_runs_values_are_located_with_their_files_path(run in any_run(), a in aggregate()) {
                let measured = measured(&run, a)?;
                let files = run_files(&run, &measured);
                if let Some(r) = summarize_run(&files, a) {
                    if a == Aggregate::Worst {
                        fold_law(&r, &files)?;
                    }
                    unit_law(&r, &files)?;
                }
            }
        }

        /// P21: the run block is the run line, then the layout of the header and `run_rows`;
        /// the rows are M6 P20's with `PATH:LINE:COL`; under `Worst` each located row reads as
        /// its file's row, its position behind its file's path.
        fn run_block_law(r: &RunSummary<'_>, files: &[RunFile<'_>]) -> Result<(), TestCaseError> {
            let m = &r.metrics;
            let head = format!(
                "run: {} files, {} prose spans, {} words",
                r.files, m.spans, m.words
            );
            let header = ["metric", m.aggregate.label(), "at", "whole run"].map(str::to_owned);
            let table: Vec<[String; 4]> = std::iter::once(header).chain(run_rows(r)).collect();
            let block: Vec<String> = std::iter::once(head).chain(layout(&table)).collect();
            prop_assert_eq!(render_run(r), block.join("\n"));
            let position = |at: &RunSpan<'_>| format!("{}:{}", at.path, line_column(&at.span));
            prop_assert_eq!(run_rows(r).to_vec(), expected(m, position));
            if m.aggregate == Aggregate::Worst {
                for row in run_rows(r).iter().filter(|row| row[2] != "-") {
                    let agrees = files.iter().any(|f| {
                        rows(f.summary).iter().any(|own| {
                            own[0] == row[0]
                                && own[1] == row[1]
                                && format!("{}:{}", f.path, own[2]) == row[2]
                        })
                    });
                    prop_assert!(agrees, "{:?} is no file's row", row);
                }
            }
            Ok(())
        }

        proptest! {
            /// Given a run of 0..=4 files and an aggregate
            /// When its run block is rendered
            /// Then it is the run line and the table of the header `metric`, the aggregate, `at`,
            /// `whole run` and M6's 13 rows, each position `PATH:LINE:COL`; under `Worst` a
            /// located row is its file's row with the path (P21)
            #[test]
            fn the_run_block_is_its_line_and_its_table(run in any_run(), a in aggregate()) {
                let measured = measured(&run, a)?;
                let files = run_files(&run, &measured);
                if let Some(r) = summarize_run(&files, a) {
                    run_block_law(&r, &files)?;
                }
            }
        }

        fn position_of(p: Position) -> (usize, usize) {
            (p.line(), p.column())
        }

        fn fixture_run() -> Run {
            [
                ("long.md", include_str!("../tests/fixtures/long.md")),
                ("passages.md", include_str!("../tests/fixtures/passages.md")),
            ]
            .map(|(path, source)| {
                (
                    path.to_owned(),
                    source.to_owned(),
                    analyze(source, SourceFormat::Markdown, &THRESHOLDS),
                )
            })
            .to_vec()
        }

        /// Given `long.md` and `passages.md` as one run
        /// When it is summarized under `Worst`
        /// Then it has 2 files, 7 spans, 164 words, 18 sentences, 250 syllables, 20 complex words,
        /// the scores of those counts, 10 nominalizations of 164 words, no parse; FKGL lies at
        /// passages.md 3:82-11:20 and sentence length 30 at long.md 3:20 (W8)
        #[test]
        fn the_run_of_two_fixtures_sums_and_locates() {
            let run = fixture_run();
            let measured = measured(&run, Aggregate::Worst).unwrap();
            let r = summarize_run(&run_files(&run, &measured), Aggregate::Worst).unwrap();
            let m = r.metrics;
            assert_eq!((r.files, m.spans, m.words), (2, 7, 164));
            let c = m.counts;
            assert_eq!(
                (c.words, c.sentences, c.syllables, c.complex_words),
                (164, 18, 250, 20)
            );
            let scores = m.readability.map(|x| {
                [
                    x.flesch_reading_ease,
                    x.flesch_kincaid_grade,
                    x.gunning_fog,
                    x.average_sentence_length,
                ]
                .map(|v| format!("{v:.2}"))
            });
            assert_eq!(
                scores,
                Some(["68.62", "5.95", "8.52", "9.11"].map(str::to_owned))
            );
            assert_eq!(
                m.nominalizations,
                NominalizationCount {
                    nominalizations: 10,
                    words: 164
                }
            );
            assert_eq!(m.mean_dependency_distance, Err(Absence::NoParse));
            assert_eq!((m.passive_voice, m.parsed_sentences), (None, 0));
            let MetricWorst::Found { at: Some(fkgl), .. } = m.worst_passages.flesch_kincaid_grade
            else {
                panic!("{:?}", m.worst_passages.flesch_kincaid_grade);
            };
            assert_eq!(
                (
                    fkgl.path,
                    position_of(fkgl.span.start),
                    position_of(fkgl.span.end)
                ),
                ("passages.md", (3, 82), (11, 20))
            );
            let MetricWorst::Found {
                value: 30,
                at: Some(length),
            } = m.worst_sentences.sentence_length
            else {
                panic!("{:?}", m.worst_sentences.sentence_length);
            };
            assert_eq!(
                (length.path, position_of(length.span.start)),
                ("long.md", (3, 20))
            );
        }

        /// A paragraph of one sentence per length, sentence `k` the first `k` words of "We ran to
        /// the old red barn and then sat down there".
        fn sentences_of_lengths(lengths: std::ops::RangeInclusive<usize>) -> String {
            let words: Vec<&str> = "We ran to the old red barn and then sat down there"
                .split(' ')
                .collect();
            let sentences: Vec<String> = lengths
                .map(|k| format!("{}.", words[..k].join(" ")))
                .collect();
            sentences.join(" ") + "\n"
        }

        /// Given two files of sentence lengths 1..=6 and 7..=12
        /// When the run is summarized under `P90`
        /// Then its sentence length is 11 (rank 11 of the 12 pooled lengths) at the second file's
        /// 11-word sentence (1:139); the worse of the two files' own p90s would be 12 (W8b,
        /// audit 030)
        #[test]
        fn a_runs_p90_pools_its_files_units() {
            let run: Run = [("a.md", 1..=6), ("b.md", 7..=12)]
                .map(|(path, lengths)| {
                    let source = sentences_of_lengths(lengths);
                    let f = analyze(&source, SourceFormat::Markdown, &THRESHOLDS);
                    (path.to_owned(), source, f)
                })
                .to_vec();
            let lengths: Vec<Vec<usize>> = run
                .iter()
                .map(|(_, _, f)| f.sentences.iter().map(|s| s.counts.words).collect())
                .collect();
            assert_eq!(lengths, [vec![1, 2, 3, 4, 5, 6], vec![7, 8, 9, 10, 11, 12]]);
            let measured = measured(&run, Aggregate::P90).unwrap();
            let r = summarize_run(&run_files(&run, &measured), Aggregate::P90).unwrap();
            let MetricWorst::Found {
                value,
                at: Some(at),
            } = r.metrics.worst_sentences.sentence_length
            else {
                panic!("{:?}", r.metrics.worst_sentences.sentence_length);
            };
            assert_eq!(
                (value, at.path, position_of(at.span.start)),
                (11, "b.md", (1, 139))
            );
            let b = measured[1].0.worst_sentences.sentence_length;
            assert!(matches!(b, MetricWorst::Found { value: 12, .. }), "{b:?}");
        }
    }

    mod cells {
        use super::{THRESHOLDS, unparsed};
        use crate::analysis::{analyze, analyze_parsed};
        use crate::dependency::Parser;
        use crate::nominalization::NominalizationCount;
        use crate::prose::SourceFormat;
        use crate::readability::Readability;
        use crate::summary::{FileSummary, Span, Summary, layout, render, rows, summarize};
        use crate::testing::{
            EXAMPLE_CONLLU, EXAMPLE_TEXT, FixtureParser, PASSIVE_CONLLU, PASSIVE_TEXT,
            ProjectedRoots, any_file_summary, markdown_document, tokens_from_conllu,
        };
        use crate::worst::{Aggregate, MetricWorst};
        use proptest::prelude::*;
        use std::path::Path;

        type Rows = [[String; 4]; 13];

        /// A file unit's position: `LINE:COL` of its start.
        pub(in crate::summary) fn line_column(span: &Span) -> String {
            format!("{}:{}", span.start.line(), span.start.column())
        }

        /// The `worst` and `at` cells of a worst value, a found value written by `format`, its
        /// position by `position` (`-` without one).
        fn worst_cells<T, L>(
            worst: &MetricWorst<T, L>,
            format: impl Fn(&T) -> String,
            position: &impl Fn(&L) -> String,
        ) -> [String; 2] {
            match worst {
                MetricWorst::Absent(reason) => [format!("absent ({reason})"), "-".to_owned()],
                MetricWorst::NoCandidate => ["none".to_owned(), "-".to_owned()],
                MetricWorst::Found { value, at } => [
                    format(value),
                    at.as_ref().map_or_else(|| "-".to_owned(), position),
                ],
            }
        }

        fn row(label: &str, [worst, at]: [String; 2], whole: String) -> [String; 4] {
            [label.to_owned(), worst, at, whole]
        }

        fn count_row(label: &str, whole: String) -> [String; 4] {
            [label.to_owned(), "-".to_owned(), "-".to_owned(), whole]
        }

        /// A ratio to three decimals with its count, or why it is absent.
        fn counted(n: NominalizationCount) -> String {
            n.ratio().map_or_else(
                || "absent (no words)".to_owned(),
                |r| format!("{r:.3} ({} of {} words)", n.nominalizations, n.words),
            )
        }

        /// Each row as the delta states it: the labels of *File metrics* in order, a count's
        /// `-`, `-` and value, a metric's worst value in its kind's format (`none`, `absent
        /// (…)`), its unit's position written by `position` (`LINE:COL` in a file) or `-`, and
        /// its whole-file value or `-`.
        pub(in crate::summary) fn expected<L>(
            s: &Summary<L>,
            position: impl Fn(&L) -> String,
        ) -> Vec<[String; 4]> {
            let (p, w, c) = (&s.worst_passages, &s.worst_sentences, s.counts);
            let at = &position;
            let two = |v: &f64| format!("{v:.2}");
            let int = |v: &usize| v.to_string();
            let ratio = |n: &NominalizationCount| {
                if n.nominalizations == 0 {
                    "0.000".to_owned()
                } else {
                    counted(*n)
                }
            };
            let score = |pick: fn(&Readability) -> f64| {
                s.readability.map_or_else(
                    || "absent (no sentences)".to_owned(),
                    |r| format!("{:.2}", pick(&r)),
                )
            };
            let mdd = s
                .mean_dependency_distance
                .map_or_else(|a| format!("absent ({a})"), |m| format!("{m:.2}"));
            let passive = s.passive_voice.map_or_else(
                || "absent (no parse)".to_owned(),
                |v| {
                    let (p, k, m) = (v.passives, v.sentences_with_passive, s.parsed_sentences);
                    format!("{p} (in {k} of {m} sentences)")
                },
            );
            vec![
                count_row("sentences", c.sentences.to_string()),
                count_row("syllables", c.syllables.to_string()),
                count_row("complex words", c.complex_words.to_string()),
                row(
                    "Flesch Reading Ease",
                    worst_cells(&p.flesch_reading_ease, two, at),
                    score(|r| r.flesch_reading_ease),
                ),
                row(
                    "Flesch-Kincaid Grade",
                    worst_cells(&p.flesch_kincaid_grade, two, at),
                    score(|r| r.flesch_kincaid_grade),
                ),
                row(
                    "Gunning Fog",
                    worst_cells(&p.gunning_fog, two, at),
                    score(|r| r.gunning_fog),
                ),
                row(
                    "sentence length",
                    worst_cells(&w.sentence_length, int, at),
                    score(|r| r.average_sentence_length),
                ),
                row(
                    "mean dependency distance",
                    worst_cells(&w.mean_dependency_distance, two, at),
                    mdd,
                ),
                row(
                    "tree depth",
                    worst_cells(&w.tree_depth, int, at),
                    "-".to_owned(),
                ),
                row(
                    "subordinate clauses",
                    worst_cells(&w.subordinate_clauses, int, at),
                    "-".to_owned(),
                ),
                row(
                    "center-embedding",
                    worst_cells(&w.center_embedding, int, at),
                    "-".to_owned(),
                ),
                row(
                    "nominalization ratio",
                    worst_cells(&p.nominalization_ratio, ratio, at),
                    counted(s.nominalizations),
                ),
                count_row("passive voice", passive),
            ]
        }

        proptest! {
            /// Given any summary (either aggregate)
            /// When it is rendered
            /// Then its table's header names the summary's aggregate in the second column:
            /// `metric`, `worst` or `p90`, `at`, `whole file` (P9)
            #[test]
            fn the_header_names_the_summarys_aggregate(s in any_file_summary()) {
                let header = ["metric", s.aggregate.label(), "at", "whole file"].map(str::to_owned);
                let table: Vec<[String; 4]> = std::iter::once(header).chain(rows(&s)).collect();
                let rendered = render(Path::new("f.md"), &s);
                let laid = layout(&table);
                prop_assert_eq!(rendered.lines().nth(1), laid.first().map(String::as_str));
            }

            /// Given a Markdown document
            /// When it is summarized under each aggregate
            /// Then the summary records that aggregate (P9)
            #[test]
            fn a_summary_records_its_aggregate(d in markdown_document()) {
                let file = analyze(&d, SourceFormat::Markdown, &THRESHOLDS);
                for a in [Aggregate::Worst, Aggregate::P90] {
                    let s = summarize(&d, SourceFormat::Markdown, &file, a);
                    prop_assert_eq!(s.map(|s| s.aggregate), Ok(a));
                }
            }
        }

        /// Given `passages.md` summarized under `P90` and under `Worst`
        /// When each is rendered
        /// Then the header reads `p90`, respectively `worst`, in the column of the worst values
        /// (W4)
        #[test]
        fn the_passages_fixtures_header_names_its_aggregate() {
            let source = include_str!("../tests/fixtures/passages.md");
            let file = analyze(source, SourceFormat::Markdown, &THRESHOLDS);
            let header = |a| {
                let s = summarize(source, SourceFormat::Markdown, &file, a).unwrap();
                render(Path::new("passages.md"), &s)
                    .lines()
                    .nth(1)
                    .map(str::to_owned)
            };
            assert_eq!(
                header(Aggregate::P90).as_deref(),
                Some("  metric                    p90                      at    whole file")
            );
            assert_eq!(
                header(Aggregate::Worst).as_deref(),
                Some("  metric                    worst                    at    whole file")
            );
        }

        proptest! {
            /// Given any summary (every worst variant, located or not; whole-file values present
            /// or absent)
            /// When its table cells are made
            /// Then there are 13 rows labelled as *File metrics*, in order, each cell in its
            /// kind's format (P20)
            #[test]
            fn every_cell_reads_in_its_kinds_format(s in any_file_summary()) {
                prop_assert_eq!(rows(&s).to_vec(), expected(&s, line_column));
            }

            /// Given a Markdown document summarized from its analysis
            /// When its table cells are made
            /// Then each cell reads in its kind's format (P20)
            #[test]
            fn a_documents_cells_read_in_their_kinds_format(d in markdown_document()) {
                let file = analyze(&d, SourceFormat::Markdown, &THRESHOLDS);
                let s = summarize(&d, SourceFormat::Markdown, &file, Aggregate::Worst).unwrap();
                prop_assert_eq!(rows(&s).to_vec(), expected(&s, line_column));
            }
        }

        /// The cells after the label of the row labelled `label`.
        fn cells<'a>(rows: &'a Rows, label: &str) -> Option<[&'a str; 3]> {
            let row = rows.iter().find(|r| r[0] == label)?;
            Some([row[1].as_str(), row[2].as_str(), row[3].as_str()])
        }

        // why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
        #[allow(clippy::unwrap_used)]
        fn parsed_rows<P: Parser>(source: &str, parser: &mut P) -> Rows {
            let format = SourceFormat::Markdown;
            let file = analyze_parsed(source, format, &THRESHOLDS, parser).unwrap();
            rows(&summarize(source, format, &file, Aggregate::Worst).unwrap())
        }

        /// Given a whole-file nominalization count of 1 in 16 words (0.0625 exactly)
        /// When its cells are made
        /// Then the ratio reads `0.062 (1 of 16 words)`: half to even on the f64 (W6)
        #[test]
        fn a_ratio_rounds_half_to_even() {
            let summary = FileSummary {
                nominalizations: NominalizationCount {
                    nominalizations: 1,
                    words: 16,
                },
                ..unparsed("")
            };
            assert_eq!(
                cells(&rows(&summary), "nominalization ratio").map(|c| c[2]),
                Some("0.062 (1 of 16 words)")
            );
        }

        /// Given `long.md` without a model
        /// When its cells are made
        /// Then they are criterion 9's table, cell by cell (W6)
        #[test]
        fn the_long_fixtures_cells_are_criterion_9s() {
            let rows = rows(&unparsed(include_str!("../tests/fixtures/long.md")));
            let no_parse = "absent (no parse)";
            let expected: [(&str, [&str; 3]); 13] = [
                ("sentences", ["-", "-", "3"]),
                ("syllables", ["-", "-", "53"]),
                ("complex words", ["-", "-", "2"]),
                ("Flesch Reading Ease", ["73.13", "3:1", "73.13"]),
                ("Flesch-Kincaid Grade", ["6.12", "3:1", "6.12"]),
                ("Gunning Fog", ["7.10", "3:1", "7.10"]),
                ("sentence length", ["30", "3:20", "12.33"]),
                ("mean dependency distance", [no_parse, "-", no_parse]),
                ("tree depth", [no_parse, "-", "-"]),
                ("subordinate clauses", [no_parse, "-", "-"]),
                ("center-embedding", [no_parse, "-", "-"]),
                (
                    "nominalization ratio",
                    ["0.000", "-", "0.000 (0 of 37 words)"],
                ),
                ("passive voice", ["-", "-", no_parse]),
            ];
            for (label, want) in expected {
                assert_eq!(cells(&rows, label), Some(want), "{label}");
            }
        }

        /// Given `PASSIVE_TEXT` parsed from `PASSIVE_CONLLU`
        /// When its cells are made
        /// Then passive voice reads `2 (in 1 of 1 sentences)` (W6)
        #[test]
        fn passive_voice_reads_its_sentences() {
            let mut parser = FixtureParser(vec![(
                PASSIVE_TEXT.to_owned(),
                tokens_from_conllu(PASSIVE_CONLLU),
            )]);
            let rows = parsed_rows(PASSIVE_TEXT, &mut parser);
            assert_eq!(
                cells(&rows, "passive voice"),
                Some(["-", "-", "2 (in 1 of 1 sentences)"])
            );
        }

        /// Given `Go.` and `Stop!`, parsed as projected roots
        /// When their cells are made
        /// Then tree depth reads 0 at 1:1, subordinate clauses 0 at `-`, center-embedding
        /// `none`, and MDD `absent (no content dependency)` in both columns (W6)
        #[test]
        fn a_file_without_dependencies_reads_its_zeros() {
            let rows = parsed_rows("Go.\n\nStop!\n", &mut ProjectedRoots);
            let none = "absent (no content dependency)";
            assert_eq!(cells(&rows, "tree depth"), Some(["0", "1:1", "-"]));
            assert_eq!(cells(&rows, "subordinate clauses"), Some(["0", "-", "-"]));
            assert_eq!(cells(&rows, "center-embedding"), Some(["none", "-", "-"]));
            assert_eq!(
                cells(&rows, "mean dependency distance"),
                Some([none, "-", none])
            );
        }

        /// Given `EXAMPLE_TEXT` parsed from `EXAMPLE_CONLLU`
        /// When its cells are made
        /// Then MDD reads 2.67 (32/12) at 1:1 in both columns, tree depth 4, subordinate
        /// clauses 1 and center-embedding 8, each at 1:1 (W6)
        #[test]
        fn the_example_sentences_syntax_cells() {
            let mut parser = FixtureParser(vec![(
                EXAMPLE_TEXT.to_owned(),
                tokens_from_conllu(EXAMPLE_CONLLU),
            )]);
            let rows = parsed_rows(EXAMPLE_TEXT, &mut parser);
            assert_eq!(
                cells(&rows, "mean dependency distance"),
                Some(["2.67", "1:1", "2.67"])
            );
            assert_eq!(cells(&rows, "tree depth"), Some(["4", "1:1", "-"]));
            assert_eq!(cells(&rows, "subordinate clauses"), Some(["1", "1:1", "-"]));
            assert_eq!(cells(&rows, "center-embedding"), Some(["8", "1:1", "-"]));
        }
    }

    mod table_layout {
        use crate::summary::layout;
        use proptest::prelude::*;

        /// A cell: one to three words of letters, digits and `:().-é`, one space apart, so it
        /// holds no two spaces and starts and ends with no space.
        fn cell() -> impl Strategy<Value = String> {
            prop::collection::vec("[a-zA-Z0-9:().é-]{1,12}", 1..=3).prop_map(|w| w.join(" "))
        }

        fn grid() -> impl Strategy<Value = Vec<[String; 4]>> {
            prop::collection::vec(prop::array::uniform4(cell()), 1..=14)
        }

        /// 1 to 12 columns, then 1 to 14 rows of exactly that many cells.
        fn any_grid() -> impl Strategy<Value = Vec<Vec<String>>> {
            (1..=12usize).prop_flat_map(|columns| {
                prop::collection::vec(prop::collection::vec(cell(), columns), 1..=14)
            })
        }

        fn width(cell: &str) -> usize {
            cell.chars().count()
        }

        /// Where each column starts: two spaces in, then two spaces past the widest cell of
        /// the column before it.
        fn column_starts<R: AsRef<[String]>>(grid: &[R]) -> Vec<usize> {
            let columns = grid.first().map_or(0, |row| row.as_ref().len());
            let mut start = 2;
            (0..columns)
                .map(|k| {
                    let this = start;
                    let widest = grid.iter().map(|row| width(&row.as_ref()[k])).max();
                    start += widest.unwrap_or(0) + 2;
                    this
                })
                .collect()
        }

        /// `line` cut at `starts` (in characters), the last piece running to the line's end;
        /// `None` when the line is too short for a cut.
        fn cut(line: &str, starts: &[usize]) -> Option<Vec<String>> {
            let chars: Vec<char> = line.chars().collect();
            let ends = starts.iter().skip(1).copied().chain([chars.len()]);
            starts
                .iter()
                .zip(ends)
                .map(|(&start, end)| chars.get(start..end).map(|c| c.iter().collect()))
                .collect()
        }

        fn layout_law<R: AsRef<[String]>>(grid: &[R]) -> Result<(), TestCaseError> {
            let lines = layout(grid);
            prop_assert_eq!(lines.len(), grid.len());
            let starts = column_starts(grid);
            for (line, row) in lines.iter().zip(grid) {
                let row = row.as_ref();
                prop_assert!(line.starts_with("  "), "{:?}", line);
                prop_assert!(!line.ends_with(' '), "{:?}", line);
                let pieces = cut(line, &starts).unwrap_or_default();
                let cells: Vec<&str> = pieces.iter().map(|p| p.trim_end_matches(' ')).collect();
                prop_assert_eq!(
                    &cells,
                    &row.iter().map(String::as_str).collect::<Vec<_>>(),
                    "{:?}",
                    line
                );
                prop_assert_eq!(
                    pieces.last(),
                    row.last(),
                    "the last column is padded: {:?}",
                    line
                );
            }
            Ok(())
        }

        proptest! {
            /// Given a grid of 1 to 14 rows of four non-empty cells without two spaces in a row
            /// and without a leading or trailing space
            /// When it is laid out
            /// Then every line starts with two spaces and ends without one, column k starts two
            /// spaces past the widest cell of column k - 1 (the first two spaces in), cutting a
            /// line there gives back its cells, and the last column is not padded (M6 c8, P21)
            #[test]
            fn columns_start_past_the_widest_cell_before_them(grid in grid()) {
                layout_law(&grid)?;
            }
        }

        proptest! {
            /// Given a grid of 1 to 14 rows of 1 to 12 non-empty cells each, without two
            /// spaces in a row and without a leading or trailing space
            /// When it is laid out
            /// Then every line starts with two spaces and ends without one, column k starts two
            /// spaces past the widest cell of column k - 1, cutting a line there gives back its
            /// cells, and the last column is not padded (delta 002 M8 c2, P1)
            #[test]
            fn any_number_of_columns_start_past_the_widest_cell_before_them(grid in any_grid()) {
                layout_law(&grid)?;
            }
        }
    }

    mod sentence_row_laws {
        use super::*;
        use crate::analysis::{
            Absence, FileAnalysis, Syntax, Thresholds, analyze_parsed, syntactic_flags,
        };
        use crate::dependency::Parser;
        use crate::diagnostic::diagnostics;
        use crate::position::LineIndex;
        use crate::syntax::CenterEmbedding;
        use crate::testing::{
            EXAMPLE_CONLLU, EXAMPLE_TEXT, EveryTooLong, FixtureParser, PASSIVE_CONLLU,
            PASSIVE_TEXT, ProjectedRoots, any_file_analysis, any_thresholds, markdown_document,
            source_for, tokens_from_conllu, with_flags,
        };
        use proptest::test_runner::TestCaseError;
        use std::fmt::Debug;

        const DEFAULTS: Thresholds = Thresholds {
            max_sentence_len: 25,
            max_mdd: 3.0,
            max_tree_depth: 5,
            max_clauses: 2,
        };

        /// One sentence: an opener, then 0 to 29 words (some with nominalizations), and a stop.
        fn one_sentence() -> impl Strategy<Value = String> {
            let opener = prop::sample::select(vec!["The", "We", "Café", "A"]);
            let word = prop::sample::select(vec![
                "the",
                "cat",
                "implementation",
                "deliberation",
                "quickly",
                "x2",
            ]);
            (opener, prop::collection::vec(word, 0..=29))
                .prop_map(|(opener, rest)| format!("{}.", [vec![opener], rest].concat().join(" ")))
        }

        // why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
        #[allow(clippy::unwrap_used)]
        fn rows_of(source: &str, file: &FileAnalysis, t: &Thresholds) -> Vec<SentenceRow> {
            let units = locate_units(source, file).unwrap();
            sentence_rows(file, &units.sentences, t)
        }

        // why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
        #[allow(clippy::unwrap_used)]
        fn summary_of(source: &str, file: &FileAnalysis, aggregate: Aggregate) -> FileSummary {
            summarize(source, SourceFormat::Markdown, file, aggregate).unwrap()
        }

        // why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
        #[allow(clippy::unwrap_used)]
        fn parsed_with<P: Parser>(text: &str, parser: &mut P) -> FileAnalysis
        where
            P::Error: Debug,
        {
            analyze_parsed(text, SourceFormat::Markdown, &DEFAULTS, parser).unwrap()
        }

        fn example_parser() -> FixtureParser {
            FixtureParser(vec![(
                EXAMPLE_TEXT.to_owned(),
                tokens_from_conllu(EXAMPLE_CONLLU),
            )])
        }

        fn distinct<'a>(names: impl Iterator<Item = &'a str>) -> Vec<&'a str> {
            let mut seen: Vec<&str> = Vec::new();
            for name in names {
                if !seen.contains(&name) {
                    seen.push(name);
                }
            }
            seen
        }

        /// The flag law: the rows with flags are the diagnostics, in order, and each row's names
        /// are its diagnostic's distinct names.
        // why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
        #[allow(clippy::unwrap_used)]
        fn flags_are_the_diagnostics(
            source: &str,
            file: &FileAnalysis,
            t: &Thresholds,
            rows: &[SentenceRow],
        ) -> Result<(), TestCaseError> {
            let found = diagnostics(source, file, t).unwrap();
            let flagged: Vec<&SentenceRow> = rows.iter().filter(|r| !r.flags.is_empty()).collect();
            prop_assert_eq!(flagged.len(), found.len());
            let index = LineIndex::new(source);
            for (row, d) in flagged.iter().zip(&found) {
                prop_assert_eq!(row.span.start, d.start);
                prop_assert_eq!(row.span.end, index.position(d.source_range.end).unwrap());
                let names = distinct(d.flags.iter().map(|f| f.name));
                prop_assert_eq!(&row.flags, &names);
            }
            Ok(())
        }

        proptest! {
            /// Given any Markdown document and any thresholds, analyzed without a parser
            /// When its sentences are made into rows
            /// Then there is a row per sentence, at its position, whose counts, scores and
            /// nominalizations are the sentence's own and add up to the file's, whose syntax is
            /// absent (no parse), and whose flags are its diagnostic's distinct names (M8 c5)
            #[test]
            fn rows_are_the_documents_sentences(d in markdown_document(), t in any_thresholds()) {
                let f = crate::analysis::analyze(&d, SourceFormat::Markdown, &t);
                let rows = rows_of(&d, &f, &t);
                let s = summary_of(&d, &f, Aggregate::Worst);
                let index = LineIndex::new(&d);
                prop_assert_eq!(rows.len(), s.counts.sentences);
                for (row, sentence) in rows.iter().zip(&f.sentences) {
                    prop_assert_eq!(Ok(row.span.start), index.position(sentence.source_range.start));
                    prop_assert_eq!(row.counts.sentences, 1);
                    prop_assert_eq!(row.readability, readability(row.counts).ok_or(Absence::NoWords));
                    prop_assert!(row.readability.is_ok());
                    prop_assert_eq!(row.syntax, Err(Absence::NoParse));
                }
                if rows.is_empty() {
                    prop_assert_eq!(s.readability, None);
                } else {
                    let words: usize = rows.iter().map(|r| r.counts.words).sum();
                    let mean = words as f64 / rows.len() as f64;
                    let whole = s.readability.map(|r| r.average_sentence_length);
                    prop_assert!(whole.is_some_and(|w| (w - mean).abs() <= 1e-12));
                }
                let sum: SurfaceCounts = rows.iter().map(|r| r.counts).sum();
                prop_assert_eq!(
                    (sum.words, sum.syllables, sum.complex_words),
                    (s.counts.words, s.counts.syllables, s.counts.complex_words)
                );
                let nominalizations = rows
                    .iter()
                    .fold(NominalizationCount::default(), |acc, r| acc + r.nominalizations);
                prop_assert_eq!(nominalizations, s.nominalizations);
                flags_are_the_diagnostics(&d, &f, &t, &rows)?;
            }

            /// Given a synthetic analysis (any parse mode) under any thresholds
            /// When its sentences are made into rows
            /// Then there is a row per sentence, its flags are its diagnostic's distinct names,
            /// and its syntax is the sentence's parse values or the reason it has none (M8 c5)
            #[test]
            fn rows_flag_what_check_reports(f0 in any_file_analysis(), t in any_thresholds()) {
                let f = with_flags(f0, &t);
                let src = source_for(&f);
                let rows = rows_of(&src, &f, &t);
                prop_assert_eq!(rows.len(), f.sentences.len());
                flags_are_the_diagnostics(&src, &f, &t, &rows)?;
                for (row, sentence) in rows.iter().zip(&f.sentences) {
                    match (&row.syntax, sentence.syntax.parsed_or_absence()) {
                        (Err(a), Err(b)) => prop_assert_eq!(a, &b),
                        (Ok(x), Ok(y)) => {
                            prop_assert_eq!(x.tree_depth, y.metrics.depth);
                            prop_assert_eq!(x.subordinate_clauses, y.metrics.clauses);
                            prop_assert_eq!(x.passives, y.passives.len());
                        }
                        (got, expected) => {
                            prop_assert!(false, "{:?} against {:?}", got, expected);
                        }
                    }
                }
            }

            /// Given a synthetic analysis under default thresholds
            /// When its sentences are made into rows
            /// Then each sentence's `CenterEmbedding` flag is in its row exactly when its row
            /// has a center-embedding value (also 0 words between), and a row reading none
            /// never has it (M8 c5, N3)
            #[test]
            fn a_center_embedding_value_and_its_flag_go_together(f0 in any_file_analysis()) {
                let f = with_flags(f0, &DEFAULTS);
                let src = source_for(&f);
                let rows = rows_of(&src, &f, &DEFAULTS);
                for row in &rows {
                    let flagged = row.flags.contains(&"CenterEmbedding");
                    let valued = row.syntax.is_ok_and(|x| x.center_embedding.is_some());
                    prop_assert_eq!(flagged, valued, "{:?}", row);
                }
            }
        }

        /// The values `values` of the rows against the file's worst for the metric: the highest
        /// value, located at the first row holding it; the absence `none_is` when no row has one.
        fn worst_law<T: PartialOrd + PartialEq + Copy + Debug>(
            values: &[Option<T>],
            rows: &[SentenceRow],
            worst: MetricWorst<T, Span>,
            none_is: MetricWorst<T, Span>,
        ) -> Result<(), TestCaseError> {
            let present: Vec<(usize, T)> = values
                .iter()
                .enumerate()
                .filter_map(|(i, v)| Some((i, (*v)?)))
                .collect();
            let Some(&(_, first)) = present.first() else {
                prop_assert_eq!(worst, none_is);
                return Ok(());
            };
            let highest = present
                .iter()
                .fold(first, |m, &(_, v)| if v > m { v } else { m });
            let first_at = present
                .iter()
                .find(|&&(_, v)| v == highest)
                .map(|&(i, _)| i);
            let MetricWorst::Found { value, at } = worst else {
                return Err(TestCaseError::fail(format!("{worst:?} for {values:?}")));
            };
            prop_assert_eq!(value, highest);
            if let (Some(at), Some(i)) = (at, first_at) {
                prop_assert_eq!(at, rows[i].span);
            }
            Ok(())
        }

        proptest! {
            /// Given a synthetic analysis under default thresholds, aggregated as the worst
            /// When its rows' sentence values are compared with the file's worst sentences
            /// Then each worst value is the highest row value, at the first row holding it, and
            /// where no row has a value the worst is absent for the reason the parse gives
            /// (M8 c6)
            #[test]
            fn the_hardest_row_is_the_files_worst(f0 in any_file_analysis()) {
                let f = with_flags(f0, &DEFAULTS);
                let src = source_for(&f);
                let rows = rows_of(&src, &f, &DEFAULTS);
                let w = summary_of(&src, &f, Aggregate::Worst).worst_sentences;
                let any_parsed = rows.iter().any(|r| r.syntax.is_ok());
                let parsed = |pick: fn(&RowSyntax) -> Option<usize>| -> Vec<Option<usize>> {
                    rows.iter().map(|r| r.syntax.ok().and_then(|x| pick(&x))).collect()
                };
                let lengths: Vec<Option<usize>> =
                    rows.iter().map(|r| Some(r.counts.words)).collect();
                let mdds: Vec<Option<f64>> = rows
                    .iter()
                    .map(|r| r.syntax.ok().and_then(|x| x.mean_dependency_distance.ok()))
                    .collect();
                let no_mdd = if any_parsed {
                    MetricWorst::Absent(Absence::NoContentDependency)
                } else {
                    MetricWorst::Absent(Absence::NoParse)
                };
                let no_parse = MetricWorst::Absent(Absence::NoParse);
                let no_embedding = if any_parsed { MetricWorst::NoCandidate } else { no_parse };
                worst_law(&lengths, &rows, w.sentence_length, MetricWorst::Absent(Absence::NoSentences))?;
                worst_law(&mdds, &rows, w.mean_dependency_distance, no_mdd)?;
                worst_law(&parsed(|x| Some(x.tree_depth)), &rows, w.tree_depth, no_parse)?;
                worst_law(&parsed(|x| Some(x.subordinate_clauses)), &rows, w.subordinate_clauses, no_parse)?;
                worst_law(&parsed(|x| x.center_embedding), &rows, w.center_embedding, no_embedding)?;
            }

            /// Given a document of one sentence
            /// When it is analyzed and its row is made
            /// Then there is one row, and its scores and nominalization ratio are the file's, and
            /// the worst passage's (M8 c6)
            #[test]
            fn one_sentence_is_its_files_scores(d in one_sentence()) {
                let f = crate::analysis::analyze(&d, SourceFormat::Markdown, &DEFAULTS);
                let rows = rows_of(&d, &f, &DEFAULTS);
                let s = summary_of(&d, &f, Aggregate::Worst);
                prop_assert_eq!(rows.len(), 1);
                let row = &rows[0];
                prop_assert_eq!(s.readability.ok_or(Absence::NoWords), row.readability);
                let shown = |w: MetricWorst<f64, Span>| match w {
                    MetricWorst::Found { value, .. } => Some(value),
                    MetricWorst::Absent(_) | MetricWorst::NoCandidate => None,
                };
                let r = row.readability.ok();
                prop_assert_eq!(shown(s.worst_passages.flesch_reading_ease), r.map(|r| r.flesch_reading_ease));
                prop_assert_eq!(shown(s.worst_passages.flesch_kincaid_grade), r.map(|r| r.flesch_kincaid_grade));
                prop_assert_eq!(shown(s.worst_passages.gunning_fog), r.map(|r| r.gunning_fog));
                prop_assert_eq!(row.nominalizations.ratio(), s.nominalizations.ratio());
                let worst_ratio = match s.worst_passages.nominalization_ratio {
                    MetricWorst::Found { value, .. } => value.ratio(),
                    MetricWorst::Absent(_) | MetricWorst::NoCandidate => None,
                };
                prop_assert_eq!(row.nominalizations.ratio(), worst_ratio);
            }
        }

        /// Given the example sentence parsed (13 words, center-embedding 8, depth 4, 1 clause)
        /// When its row is made
        /// Then the row holds the parse's values and flags `CenterEmbedding` (M8 c5, c9)
        #[test]
        fn the_examples_row_holds_its_parse_values() {
            let f = parsed_with(EXAMPLE_TEXT, &mut example_parser());
            let rows = rows_of(EXAMPLE_TEXT, &f, &DEFAULTS);
            assert_eq!(rows.len(), 1);
            let row = &rows[0];
            assert_eq!(row.counts.words, 13);
            let mdd = f.sentences[0]
                .syntax
                .parsed()
                .map(|x| x.mean_dependency_distance());
            let syntax = row.syntax.expect("parsed");
            assert_eq!(Some(syntax.mean_dependency_distance), mdd);
            assert_eq!(
                syntax.mean_dependency_distance.map(|x| format!("{x:.2}")),
                Ok("2.67".to_owned())
            );
            assert_eq!(
                (
                    syntax.tree_depth,
                    syntax.subordinate_clauses,
                    syntax.center_embedding,
                    syntax.passives
                ),
                (4, 1, Some(8), 0)
            );
            assert_eq!(row.flags, vec!["CenterEmbedding"]);
        }

        /// Given a sentence with two center-embeddings, of 8 and then 9 words between
        /// When its row is made
        /// Then its center-embedding is 9 and its flag is named once (M8 c5, c6)
        #[test]
        fn the_deepest_of_two_embeddings_counts_and_the_flag_is_named_once() {
            let mut f = parsed_with(EXAMPLE_TEXT, &mut example_parser());
            if let Syntax::Parsed(x) = &mut f.sentences[0].syntax {
                x.metrics.center_embeddings.push(CenterEmbedding {
                    subject: "a".to_owned(),
                    verb: "b".to_owned(),
                    words_between: 9,
                });
                x.flags = syntactic_flags(&x.metrics, &DEFAULTS);
            }
            let rows = rows_of(EXAMPLE_TEXT, &f, &DEFAULTS);
            assert_eq!(
                rows[0].syntax.ok().map(|x| x.center_embedding),
                Some(Some(9))
            );
            assert_eq!(rows[0].flags, vec!["CenterEmbedding"]);
        }

        /// Given two sentences
        /// When they are parsed by no parser, one that finds every sentence too long, and one
        /// whose trees have no content dependency
        /// Then each row's syntax says so: no parse, too long for the model, or a parse without
        /// content dependency or center-embedding (M8 c5)
        #[test]
        fn a_rows_syntax_says_why_it_has_no_values() {
            let text = "The cat. A dog ran.";
            let none = crate::analysis::analyze(text, SourceFormat::Markdown, &DEFAULTS);
            let long = parsed_with(text, &mut EveryTooLong);
            let flat = parsed_with(text, &mut ProjectedRoots);
            let syntaxes = |f: &FileAnalysis| -> Vec<Result<RowSyntax, Absence>> {
                rows_of(text, f, &DEFAULTS)
                    .into_iter()
                    .map(|r| r.syntax)
                    .collect()
            };
            assert_eq!(syntaxes(&none), vec![Err(Absence::NoParse); 2]);
            assert_eq!(syntaxes(&long), vec![Err(Absence::TooLongForTheModel); 2]);
            let flat = syntaxes(&flat);
            assert_eq!(flat.len(), 2);
            for syntax in flat {
                let x = syntax.expect("parsed");
                assert_eq!(
                    x.mean_dependency_distance,
                    Err(Absence::NoContentDependency)
                );
                assert_eq!(x.center_embedding, None);
            }
        }

        /// The cells `row` must have, written out from the criterion's formats (M8 c3).
        fn expected_cells(row: &SentenceRow, columns: SentenceColumns) -> Vec<String> {
            let absent = |a: &Absence| format!("absent ({a})");
            let score = |pick: fn(&Readability) -> f64| match &row.readability {
                Ok(r) => format!("{:.2}", pick(r)),
                Err(a) => absent(a),
            };
            let syntax: Vec<String> = match (columns, &row.syntax) {
                (SentenceColumns::Surface, _) => Vec::new(),
                (SentenceColumns::WithSyntax, Err(a)) => vec![absent(a); 5],
                (SentenceColumns::WithSyntax, Ok(x)) => vec![
                    x.mean_dependency_distance
                        .map_or_else(|a| absent(&a), |m| format!("{m:.2}")),
                    x.tree_depth.to_string(),
                    x.subordinate_clauses.to_string(),
                    x.center_embedding
                        .map_or("none".to_owned(), |n| n.to_string()),
                    x.passives.to_string(),
                ],
            };
            let flags = if row.flags.is_empty() {
                "-".to_owned()
            } else {
                row.flags.join(", ")
            };
            let mut cells = vec![
                format!("{}:{}", row.span.start.line(), row.span.start.column()),
                row.counts.words.to_string(),
                score(|r| r.flesch_reading_ease),
                score(|r| r.flesch_kincaid_grade),
                score(|r| r.gunning_fog),
                row.nominalizations.nominalizations.to_string(),
            ];
            cells.extend(syntax);
            cells.push(flags);
            cells
        }

        const BOTH: [SentenceColumns; 2] = [SentenceColumns::Surface, SentenceColumns::WithSyntax];

        /// Given a run without a model, and one with
        /// When the sentence table's headers are asked for
        /// Then they are the criterion's, the syntactic ones between `nominalizations` and
        /// `flags` exactly with a model (M8 c2)
        #[test]
        fn the_sentence_headers_are_the_criterions() {
            assert_eq!(
                sentence_headers(SentenceColumns::Surface),
                [
                    "sentence",
                    "words",
                    "FRE",
                    "FKGL",
                    "Fog",
                    "nominalizations",
                    "flags"
                ]
            );
            assert_eq!(
                sentence_headers(SentenceColumns::WithSyntax),
                [
                    "sentence",
                    "words",
                    "FRE",
                    "FKGL",
                    "Fog",
                    "nominalizations",
                    "MDD",
                    "depth",
                    "clauses",
                    "center-embedding",
                    "passives",
                    "flags"
                ]
            );
        }

        proptest! {
            /// Given any rows of a synthetic analysis under any thresholds, and either column set
            /// When the sentence table is rendered
            /// Then it is the headers and the rows' cells in the formats of the criterion,
            /// laid out like the file table, and the header alone for no row (M8 c2, c3)
            #[test]
            fn every_sentence_cell_reads_in_its_kinds_format(
                f0 in any_file_analysis(),
                t in any_thresholds(),
            ) {
                let f = with_flags(f0, &t);
                let rows = rows_of(&source_for(&f), &f, &t);
                for columns in BOTH {
                    let headers = sentence_headers(columns);
                    let mut grid: Vec<Vec<String>> =
                        vec![headers.iter().map(|h| (*h).to_owned()).collect()];
                    for row in &rows {
                        let cells = sentence_cells(row, columns);
                        prop_assert_eq!(cells.len(), headers.len());
                        prop_assert_eq!(&cells, &expected_cells(row, columns));
                        grid.push(cells);
                    }
                    prop_assert_eq!(render_sentences(&rows, columns), layout(&grid).join("\n"));
                }
                let header_alone = layout(&[sentence_headers(SentenceColumns::Surface)
                    .iter()
                    .map(|h| (*h).to_owned())
                    .collect::<Vec<_>>()])
                .join("\n");
                prop_assert_eq!(render_sentences(&[], SentenceColumns::Surface), header_alone);
            }
        }

        /// Given the example sentence parsed
        /// When its sentence table is rendered with the syntactic columns
        /// Then it reads exactly the two lines of criterion 9 (M8 c9)
        #[test]
        fn the_examples_row_is_criterion_9s() {
            let f = parsed_with(EXAMPLE_TEXT, &mut example_parser());
            let rows = rows_of(EXAMPLE_TEXT, &f, &DEFAULTS);
            assert_eq!(
                render_sentences(&rows, SentenceColumns::WithSyntax),
                "  sentence  words  FRE     FKGL   Fog    nominalizations  MDD   depth  clauses  center-embedding  passives  flags\n  1:1       13     -21.11  19.43  23.66  1                2.67  4      1        8                 0         CenterEmbedding"
            );
        }

        /// Given the example sentence under a tree depth limit of 3
        /// When its row is rendered
        /// Then its flags cell joins the two names with a comma and a space (M8 c3)
        #[test]
        fn two_flags_are_joined_with_a_comma() {
            let t = Thresholds {
                max_tree_depth: 3,
                ..DEFAULTS
            };
            let f = analyze_parsed(
                EXAMPLE_TEXT,
                SourceFormat::Markdown,
                &t,
                &mut example_parser(),
            )
            .unwrap();
            let rows = rows_of(EXAMPLE_TEXT, &f, &t);
            let line = render_sentences(&rows, SentenceColumns::WithSyntax);
            assert!(line.ends_with("DeepTree, CenterEmbedding"), "{line}");
        }

        /// Given a sentence whose parse holds a passive construction
        /// When its row is made
        /// Then the row counts the sentence's passives (M8 c5)
        #[test]
        fn a_row_counts_its_sentences_passives() {
            let mut parser = FixtureParser(vec![(
                PASSIVE_TEXT.to_owned(),
                tokens_from_conllu(PASSIVE_CONLLU),
            )]);
            let f = parsed_with(PASSIVE_TEXT, &mut parser);
            let expected = f.sentences[0].syntax.parsed().map(|x| x.passives.len());
            let rows = rows_of(PASSIVE_TEXT, &f, &DEFAULTS);
            assert!(expected.is_some_and(|n| n > 0));
            assert_eq!(rows[0].syntax.ok().map(|x| x.passives), expected);
        }
    }
}
