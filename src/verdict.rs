//! `check`'s verdict lines (delta 001 M7): the rules a file breaks, and one line per flagged file
//! naming each broken rule's worst value, its position and the rule's maximum.

use crate::analysis::{FileAnalysis, Flag, SyntacticFlag, Thresholds};
use crate::summary::{FileSummary, RunSummary, rows, run_rows};

/// A rule `check` flags sentences for, in the order its lines name them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    /// More words than `Thresholds::max_sentence_len` (`LongSentence`).
    LongSentence,
    /// A mean dependency distance above `Thresholds::max_mdd` (`HighMdd`).
    HighMdd,
    /// A tree deeper than `Thresholds::max_tree_depth` edges (`DeepTree`).
    DeepTree,
    /// More clausal dependents than `Thresholds::max_clauses` (`ClauseOverload`).
    ClauseOverload,
    /// A clausal subtree between a subject and its verb (`CenterEmbedding`).
    CenterEmbedding,
}

impl Rule {
    /// Every rule, in the order a line names them (M7 criterion 6).
    pub const ALL: [Rule; 5] = [
        Rule::LongSentence,
        Rule::HighMdd,
        Rule::DeepTree,
        Rule::ClauseOverload,
        Rule::CenterEmbedding,
    ];

    /// The rule's metric's row of the table (`summary::METRICS`).
    fn row(self, rows: &[[String; 4]; 13]) -> &[String; 4] {
        match self {
            Rule::LongSentence => &rows[6],
            Rule::HighMdd => &rows[7],
            Rule::DeepTree => &rows[8],
            Rule::ClauseOverload => &rows[9],
            Rule::CenterEmbedding => &rows[10],
        }
    }

    /// The rule's maximum as its diagnostic writes it; center-embedding has none.
    fn maximum(self, t: &Thresholds) -> Option<String> {
        match self {
            Rule::LongSentence => Some(t.max_sentence_len.to_string()),
            Rule::HighMdd => Some(format!("{:.2}", t.max_mdd)),
            Rule::DeepTree => Some(t.max_tree_depth.to_string()),
            Rule::ClauseOverload => Some(t.max_clauses.to_string()),
            Rule::CenterEmbedding => None,
        }
    }

    /// The rule of a sentence's flag.
    fn of_flag(flag: Flag) -> Self {
        match flag {
            Flag::LongSentence => Rule::LongSentence,
        }
    }

    /// The rule of a parsed sentence's flag.
    fn of_syntactic(flag: &SyntacticFlag) -> Self {
        match flag {
            SyntacticFlag::HighMdd { .. } => Rule::HighMdd,
            SyntacticFlag::DeepTree { .. } => Rule::DeepTree,
            SyntacticFlag::ClauseOverload { .. } => Rule::ClauseOverload,
            SyntacticFlag::CenterEmbedding(_) => Rule::CenterEmbedding,
        }
    }
}

/// The rules some sentence of `file` carries the flag of, in `Rule::ALL`'s order.
pub fn broken_rules(file: &FileAnalysis) -> Vec<Rule> {
    let flagged: Vec<Rule> = file
        .sentences
        .iter()
        .flat_map(|s| {
            let syntactic = s.syntax.parsed().map_or(&[][..], |x| &x.flags);
            s.flags
                .iter()
                .map(|&f| Rule::of_flag(f))
                .chain(syntactic.iter().map(Rule::of_syntactic))
        })
        .collect();
    Rule::ALL
        .into_iter()
        .filter(|r| flagged.contains(r))
        .collect()
}

/// The line `check` prints after a file's last diagnostic: `PATH: ` and one part per broken
/// rule, or none when it breaks no rule.
pub fn file_line(
    path: &str,
    summary: &FileSummary,
    broken: &[Rule],
    t: &Thresholds,
) -> Option<String> {
    parts(&rows(summary), broken, t).map(|parts| format!("{path}: {parts}"))
}

/// The line `check` prints last for a run of two or more files: `run: ` and one part per rule
/// some file of `files` breaks, read from the run's table; none when no file breaks a rule.
pub fn run_line(run: &RunSummary<'_>, files: &[&FileAnalysis], t: &Thresholds) -> Option<String> {
    let broken: Vec<Vec<Rule>> = files.iter().map(|f| broken_rules(f)).collect();
    let union: Vec<Rule> = Rule::ALL
        .into_iter()
        .filter(|r| broken.iter().any(|b| b.contains(r)))
        .collect();
    parts(&run_rows(run), &union, t).map(|parts| format!("run: {parts}"))
}

/// One part per rule of `broken`, joined with `; `, each read from its metric's row of `rows`;
/// none when `broken` is empty.
fn parts(rows: &[[String; 4]; 13], broken: &[Rule], t: &Thresholds) -> Option<String> {
    if broken.is_empty() {
        return None;
    }
    let parts: Vec<String> = broken
        .iter()
        .map(|&r| part(r.row(rows), r.maximum(t)))
        .collect();
    Some(parts.join("; "))
}

/// `worst <label> <value> at <at>`, and ` (max <maximum>)` when the rule has one.
fn part([label, value, at, _]: &[String; 4], maximum: Option<String>) -> String {
    let maximum = maximum.map_or_else(String::new, |m| format!(" (max {m})"));
    format!("worst {label} {value} at {at}{maximum}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{Syntax, analyze, analyze_parsed, syntactic_flags};
    use crate::prose::SourceFormat;
    use crate::summary::{Span, summarize, summarize_run};
    use crate::testing::{
        EXAMPLE_CONLLU, EXAMPLE_TEXT, FixtureParser, Run, any_file_analysis, any_run, measured_run,
        run_files, source_for, tokens_from_conllu,
    };
    use crate::worst::{Aggregate, MetricWorst, sentence_worsts};
    use proptest::prelude::*;
    use proptest::test_runner::TestCaseError;

    /// Thresholds that cut through the generated files' values.
    fn any_thresholds() -> impl Strategy<Value = Thresholds> {
        (
            0usize..=40,
            prop::sample::select(vec![0.5, 1.25, 2.5, 3.0, 6.0]),
            0usize..=6,
            0usize..=3,
        )
            .prop_map(|(max_sentence_len, max_mdd, max_tree_depth, max_clauses)| {
                Thresholds {
                    max_sentence_len,
                    max_mdd,
                    max_tree_depth,
                    max_clauses,
                }
            })
    }

    /// `f` with every sentence's flags and its parse's flags recomputed from `t`.
    fn with_flags(mut f: FileAnalysis, t: &Thresholds) -> FileAnalysis {
        for s in &mut f.sentences {
            s.flags = if s.counts.words > t.max_sentence_len {
                vec![Flag::LongSentence]
            } else {
                Vec::new()
            };
            if let Syntax::Parsed(x) = &mut s.syntax {
                x.flags = syntactic_flags(&x.metrics, t);
            }
        }
        f
    }

    /// Whether some sentence of `f` carries `rule`'s flag.
    fn some_sentence_flags(f: &FileAnalysis, rule: Rule) -> bool {
        f.sentences.iter().any(|s| {
            let long = rule == Rule::LongSentence && s.flags.contains(&Flag::LongSentence);
            let syntactic = s.syntax.parsed().is_some_and(|x| {
                x.flags.iter().any(|g| {
                    matches!(
                        (rule, g),
                        (Rule::HighMdd, SyntacticFlag::HighMdd { .. })
                            | (Rule::DeepTree, SyntacticFlag::DeepTree { .. })
                            | (Rule::ClauseOverload, SyntacticFlag::ClauseOverload { .. })
                            | (Rule::CenterEmbedding, SyntacticFlag::CenterEmbedding(_))
                    )
                })
            });
            long || syntactic
        })
    }

    /// Whether `rule`'s metric's worst over `f` is found with a value above its maximum (for
    /// center-embedding, which has none: found).
    fn worst_above_maximum(f: &FileAnalysis, rule: Rule, t: &Thresholds) -> bool {
        let w = sentence_worsts(f, Aggregate::Worst);
        let above = |m: &MetricWorst<usize, _>, max: usize| matches!(m, MetricWorst::Found { value, .. } if *value > max);
        match rule {
            Rule::LongSentence => above(&w.sentence_length, t.max_sentence_len),
            Rule::HighMdd => matches!(
                w.mean_dependency_distance,
                MetricWorst::Found { value, .. } if value > t.max_mdd
            ),
            Rule::DeepTree => above(&w.tree_depth, t.max_tree_depth),
            Rule::ClauseOverload => above(&w.subordinate_clauses, t.max_clauses),
            Rule::CenterEmbedding => matches!(w.center_embedding, MetricWorst::Found { .. }),
        }
    }

    /// The table label of `rule`'s metric (M6 criterion 8).
    fn label(rule: Rule) -> &'static str {
        match rule {
            Rule::LongSentence => "sentence length",
            Rule::HighMdd => "mean dependency distance",
            Rule::DeepTree => "tree depth",
            Rule::ClauseOverload => "subordinate clauses",
            Rule::CenterEmbedding => "center-embedding",
        }
    }

    /// `rule`'s maximum in parentheses as the diagnostic writes it, nothing for center-embedding.
    fn maximum(rule: Rule, t: &Thresholds) -> String {
        match rule {
            Rule::LongSentence => format!(" (max {})", t.max_sentence_len),
            Rule::HighMdd => format!(" (max {:.2})", t.max_mdd),
            Rule::DeepTree => format!(" (max {})", t.max_tree_depth),
            Rule::ClauseOverload => format!(" (max {})", t.max_clauses),
            Rule::CenterEmbedding => String::new(),
        }
    }

    /// P24's line: none without a broken rule, else `head: ` and, for each broken rule in
    /// `Rule::ALL`'s order, `worst {label} {value} at {at}` from the row `table` holds under the
    /// rule's label, and its maximum.
    fn expected_line(
        head: &str,
        table: &[[String; 4]; 13],
        broken: &[Rule],
        t: &Thresholds,
    ) -> Option<String> {
        let parts: Vec<String> = Rule::ALL
            .into_iter()
            .filter(|r| broken.contains(r))
            .filter_map(|r| {
                let row = table.iter().find(|row| row[0] == label(r))?;
                Some(format!(
                    "worst {} {} at {}{}",
                    row[0],
                    row[1],
                    row[2],
                    maximum(r, t)
                ))
            })
            .collect();
        (!broken.is_empty()).then(|| format!("{head}: {}", parts.join("; ")))
    }

    /// The worst value of `rule`'s metric in the summary `s`, when it has one.
    fn worst_value(s: &FileSummary, rule: Rule) -> Option<f64> {
        let w = &s.worst_sentences;
        let found = |m: &MetricWorst<usize, Span>| match m {
            MetricWorst::Found { value, .. } => Some(*value as f64),
            MetricWorst::Absent(_) | MetricWorst::NoCandidate => None,
        };
        match rule {
            Rule::LongSentence => found(&w.sentence_length),
            Rule::HighMdd => match w.mean_dependency_distance {
                MetricWorst::Found { value, .. } => Some(value),
                MetricWorst::Absent(_) | MetricWorst::NoCandidate => None,
            },
            Rule::DeepTree => found(&w.tree_depth),
            Rule::ClauseOverload => found(&w.subordinate_clauses),
            Rule::CenterEmbedding => found(&w.center_embedding),
        }
    }

    /// The fold of the files' worst values of `rule`'s metric: the earliest file holding the
    /// highest one.
    fn file_holding_the_worst(summaries: &[&FileSummary], rule: Rule) -> Option<usize> {
        let mut held: Option<(usize, f64)> = None;
        for (i, s) in summaries.iter().enumerate() {
            if let Some(v) = worst_value(s, rule)
                && held.is_none_or(|(_, w)| v > w)
            {
                held = Some((i, v));
            }
        }
        held.map(|(i, _)| i)
    }

    /// The row of `table` under `rule`'s label.
    fn row_of(table: &[[String; 4]; 13], rule: Rule) -> Result<[String; 4], TestCaseError> {
        table
            .iter()
            .find(|row| row[0] == label(rule))
            .cloned()
            .ok_or_else(|| TestCaseError::fail(format!("no row {}", label(rule))))
    }

    proptest! {
        /// Given runs of two or more files flagged under any thresholds
        /// When their run line is written
        /// Then there is none exactly when no file breaks a rule; else `run: ` and one part per
        /// rule some file breaks, in `Rule::ALL`'s order, read from the run's table, each value
        /// and position those of the earliest file holding the run's worst, with its path (P25)
        #[test]
        fn a_runs_line_names_each_rule_its_files_break(run in any_run(), t in any_thresholds()) {
            let run: Run = run.into_iter().map(|(p, s, f)| (p, s, with_flags(f, &t))).collect();
            let measured = measured_run(&run, Aggregate::Worst)?;
            let Some(summary) = summarize_run(&run_files(&run, &measured), Aggregate::Worst) else {
                return Ok(());
            };
            let analyses: Vec<&FileAnalysis> = run.iter().map(|(_, _, f)| f).collect();
            let union: Vec<Rule> = Rule::ALL
                .into_iter()
                .filter(|r| analyses.iter().any(|f| broken_rules(f).contains(r)))
                .collect();
            let table = run_rows(&summary);
            prop_assert_eq!(
                run_line(&summary, &analyses, &t),
                expected_line("run", &table, &union, &t)
            );
            let summaries: Vec<&FileSummary> = measured.iter().map(|(s, _)| s).collect();
            for r in union {
                let i = file_holding_the_worst(&summaries, r)
                    .ok_or_else(|| TestCaseError::fail("a broken rule without a worst"))?;
                let [_, value, at, _] = row_of(&rows(summaries[i]), r)?;
                let [_, run_value, run_at, _] = row_of(&table, r)?;
                prop_assert_eq!(run_value, value);
                prop_assert_eq!(run_at, format!("{}:{at}", run[i].0));
            }
        }

        /// Given files flagged under any thresholds and their summaries
        /// When their file line is written
        /// Then there is none exactly when the file breaks no rule, else the path, `: ` and one
        /// part per broken rule in `Rule::ALL`'s order, each the worst value and position of
        /// analyze's table and the rule's maximum as the diagnostic writes it (P24)
        #[test]
        fn a_files_line_names_each_broken_rules_worst(
            f in any_file_analysis(),
            t in any_thresholds(),
        ) {
            let f = with_flags(f, &t);
            let summary = summarize(&source_for(&f), SourceFormat::Markdown, &f, Aggregate::Worst)
                .map_err(|e| TestCaseError::fail(e.to_string()))?;
            let broken = broken_rules(&f);
            prop_assert_eq!(
                file_line("f.md", &summary, &broken, &t),
                expected_line("f.md", &rows(&summary), &broken, &t)
            );
        }

        /// Given files with every kind of sentence and parse, flagged under any thresholds
        /// When their broken rules are taken
        /// Then they are the rules some sentence carries the flag of, in `Rule::ALL`'s order,
        /// and a rule is broken exactly when its metric's worst is above its maximum
        /// (center-embedding: when it has a worst) (P23)
        #[test]
        fn a_file_breaks_the_rules_its_sentences_flag(
            f in any_file_analysis(),
            t in any_thresholds(),
        ) {
            let f = with_flags(f, &t);
            let broken = broken_rules(&f);
            let flagged: Vec<Rule> =
                Rule::ALL.into_iter().filter(|&r| some_sentence_flags(&f, r)).collect();
            prop_assert_eq!(&broken, &flagged);
            for r in Rule::ALL {
                prop_assert_eq!(broken.contains(&r), worst_above_maximum(&f, r, &t), "{:?}", r);
            }
        }
    }

    /// `check`'s default thresholds.
    const DEFAULT: Thresholds = Thresholds {
        max_sentence_len: 25,
        max_mdd: 3.0,
        max_tree_depth: 5,
        max_clauses: 2,
    };

    /// The file line of `file`, analyzed from `source`, under `t`.
    // why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
    #[allow(clippy::unwrap_used)]
    fn line_of(path: &str, source: &str, file: &FileAnalysis, t: &Thresholds) -> Option<String> {
        let summary = summarize(source, SourceFormat::Markdown, file, Aggregate::Worst).unwrap();
        file_line(path, &summary, &broken_rules(file), t)
    }

    /// `EXAMPLE_TEXT` parsed from `EXAMPLE_CONLLU` under `t`, and its file line.
    // why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
    #[allow(clippy::unwrap_used)]
    fn example_line(t: &Thresholds) -> Option<String> {
        let mut parser = FixtureParser(vec![(
            EXAMPLE_TEXT.to_owned(),
            tokens_from_conllu(EXAMPLE_CONLLU),
        )]);
        let file = analyze_parsed(EXAMPLE_TEXT, SourceFormat::Markdown, t, &mut parser).unwrap();
        line_of("f.md", EXAMPLE_TEXT, &file, t)
    }

    /// Given `tests/fixtures/long.md` (one sentence of 30 words at 3:20) and the sample
    /// When their file lines are written under the default thresholds
    /// Then long.md's names its worst sentence length with the maximum 25; the sample, which
    /// breaks no rule, has none (W11)
    #[test]
    fn the_long_fixtures_line_names_its_long_sentence() {
        let line = |source: &str| {
            line_of(
                "long.md",
                source,
                &analyze(source, SourceFormat::Markdown, &DEFAULT),
                &DEFAULT,
            )
        };
        assert_eq!(
            line(include_str!("../tests/fixtures/long.md")).as_deref(),
            Some("long.md: worst sentence length 30 at 3:20 (max 25)")
        );
        assert_eq!(line(include_str!("../tests/fixtures/sample.md")), None);
    }

    /// Given `EXAMPLE_TEXT` parsed (13 words, MDD 32/12, depth 4, 1 clause, an embedding of 8)
    /// When its file line is written under the default thresholds, and under 10, 2.0, 3 and 0
    /// Then the first names only its center-embedding, without a maximum; the second all five
    /// rules in order, the MDD and its maximum with two decimals (W11)
    #[test]
    fn the_example_sentences_line_names_each_broken_rule_in_order() {
        assert_eq!(
            example_line(&DEFAULT).as_deref(),
            Some("f.md: worst center-embedding 8 at 1:1")
        );
        let tight = Thresholds {
            max_sentence_len: 10,
            max_mdd: 2.0,
            max_tree_depth: 3,
            max_clauses: 0,
        };
        assert_eq!(
            example_line(&tight).as_deref(),
            Some(
                "f.md: worst sentence length 13 at 1:1 (max 10); \
                 worst mean dependency distance 2.67 at 1:1 (max 2.00); \
                 worst tree depth 4 at 1:1 (max 3); \
                 worst subordinate clauses 1 at 1:1 (max 0); \
                 worst center-embedding 8 at 1:1"
            )
        );
    }
}
