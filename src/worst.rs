//! Worst values (delta 001 M6): the hardest-to-read candidate of a metric, the first on a tie.
//! The fold is a monoid over `Option<Worst>`, `None` its identity, so a file's worst is the fold
//! of its units and a run's worst the fold of its files' worsts.

use std::ops::Range;

use crate::analysis::{Absence, FileAnalysis};
use crate::nominalization::NominalizationCount;
use crate::passage::{Passage, passages};
use crate::readability::{Readability, readability};

/// Which direction of a metric is harder to read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Harder {
    /// A higher value is harder (every metric but Flesch Reading Ease).
    Higher,
    /// A lower value is harder (Flesch Reading Ease).
    Lower,
}

impl Harder {
    /// Whether `x` is strictly harder to read than `y`.
    pub fn is_strictly_harder<T: PartialOrd>(self, x: &T, y: &T) -> bool {
        match self {
            Self::Higher => x > y,
            Self::Lower => x < y,
        }
    }
}

/// A candidate's value and its unit (a passage, a sentence, or an id in tests).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Worst<T, U> {
    pub value: T,
    pub unit: U,
}

/// The worse of two, the first on a tie; `None` is the identity.
pub fn worse<T: PartialOrd, U>(
    harder: Harder,
    first: Option<Worst<T, U>>,
    second: Option<Worst<T, U>>,
) -> Option<Worst<T, U>> {
    match (first, second) {
        (Some(a), Some(b)) => Some(if harder.is_strictly_harder(&b.value, &a.value) {
            b
        } else {
            a
        }),
        (first, None) => first,
        (None, second) => second,
    }
}

/// The worst of `candidates`, the first on a tie; `None` without a candidate.
pub fn worst<T: PartialOrd, U>(
    harder: Harder,
    candidates: impl IntoIterator<Item = Worst<T, U>>,
) -> Option<Worst<T, U>> {
    candidates.into_iter().fold(None, |found, candidate| {
        worse(harder, found, Some(candidate))
    })
}

/// A metric's worst value in one file: absent with its reason, no candidate (center-embedding's
/// `none`), or found with its unit's location `at` (`None` for a worst 0 of subordinate clauses
/// or of the nominalization ratio, which names no unit).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MetricWorst<T, L> {
    Absent(Absence),
    NoCandidate,
    Found { value: T, at: Option<L> },
}

/// The worst values of the passage metrics; the ratio's value is its passage's count.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PassageWorsts<L> {
    pub flesch_reading_ease: MetricWorst<f64, L>,
    pub flesch_kincaid_grade: MetricWorst<f64, L>,
    pub gunning_fog: MetricWorst<f64, L>,
    pub nominalization_ratio: MetricWorst<NominalizationCount, L>,
}

/// The worst passage of `file` for each passage metric, located by its source range.
pub fn passage_worsts(file: &FileAnalysis) -> PassageWorsts<Range<usize>> {
    let all = passages(&file.sentences);
    PassageWorsts {
        flesch_reading_ease: score_worst(&all, |r| r.flesch_reading_ease, Harder::Lower),
        flesch_kincaid_grade: score_worst(&all, |r| r.flesch_kincaid_grade, Harder::Higher),
        gunning_fog: score_worst(&all, |r| r.gunning_fog, Harder::Higher),
        nominalization_ratio: ratio_worst(&all),
    }
}

/// The worst passage by the score `pick` reads, absent without a sentence.
fn score_worst(
    all: &[Passage],
    pick: fn(&Readability) -> f64,
    harder: Harder,
) -> MetricWorst<f64, Range<usize>> {
    let candidates = all.iter().filter_map(|p| {
        Some(Worst {
            value: pick(&readability(p.counts)?),
            unit: p,
        })
    });
    worst(harder, candidates).map_or(MetricWorst::Absent(Absence::NoSentences), |w| {
        MetricWorst::Found {
            value: w.value,
            at: Some(w.unit.source_range.clone()),
        }
    })
}

/// The passage with the highest nominalization ratio, with its count; located only when it
/// holds a nominalization; absent without a word.
fn ratio_worst(all: &[Passage]) -> MetricWorst<NominalizationCount, Range<usize>> {
    let candidates = all.iter().filter_map(|p| {
        Some(Worst {
            value: p.nominalizations.ratio()?,
            unit: p,
        })
    });
    worst(Harder::Higher, candidates).map_or(MetricWorst::Absent(Absence::NoWords), |w| {
        let count = w.unit.nominalizations;
        MetricWorst::Found {
            value: count,
            at: (count.nominalizations > 0).then(|| w.unit.source_range.clone()),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use proptest::test_runner::TestCaseError;
    use std::fmt::Debug;

    type Candidate<T> = Worst<T, usize>;

    fn harder() -> impl Strategy<Value = Harder> {
        prop_oneof![Just(Harder::Higher), Just(Harder::Lower)]
    }

    /// Lists of candidates whose values come from a small set, so ties occur; their units are
    /// ids from `first_id` on, in list order.
    fn candidates<T: Clone + Debug + 'static>(
        values: Vec<T>,
        first_id: usize,
    ) -> impl Strategy<Value = Vec<Candidate<T>>> {
        prop::collection::vec(prop::sample::select(values), 0..8).prop_map(move |values| {
            values
                .into_iter()
                .enumerate()
                .map(|(i, value)| Worst {
                    value,
                    unit: first_id + i,
                })
                .collect()
        })
    }

    fn counts() -> Vec<usize> {
        vec![0, 1, 2, 3]
    }

    fn ratios() -> Vec<f64> {
        vec![0.0, 0.5, 1.0]
    }

    /// The definition of "strictly harder" a fold must follow, stated apart from the code.
    fn harder_than<T: PartialOrd>(harder: Harder, x: &T, y: &T) -> bool {
        match harder {
            Harder::Higher => x > y,
            Harder::Lower => x < y,
        }
    }

    fn monoid_laws<T: PartialOrd + Clone + Debug>(
        h: Harder,
        a: &[Candidate<T>],
        b: &[Candidate<T>],
        c: &[Candidate<T>],
    ) -> Result<(), TestCaseError> {
        let fold = |list: &[Candidate<T>]| worst(h, list.iter().cloned());
        let joined: Vec<Candidate<T>> = a.iter().chain(b).cloned().collect();
        prop_assert_eq!(fold(&joined), worse(h, fold(a), fold(b)));
        for x in [fold(a), a.first().cloned()] {
            prop_assert_eq!(worse(h, x.clone(), None), x.clone());
            prop_assert_eq!(worse(h, None, x.clone()), x);
        }
        prop_assert_eq!(
            worse(h, worse(h, fold(a), fold(b)), fold(c)),
            worse(h, fold(a), worse(h, fold(b), fold(c)))
        );
        Ok(())
    }

    fn worst_laws<T: PartialOrd + Clone + Debug>(
        h: Harder,
        a: &[Candidate<T>],
    ) -> Result<(), TestCaseError> {
        let Some(found) = worst(h, a.iter().cloned()) else {
            prop_assert!(a.is_empty());
            return Ok(());
        };
        prop_assert!(
            a.iter().all(|c| !harder_than(h, &c.value, &found.value)),
            "{:?}",
            a
        );
        let first = a.iter().find(|c| c.value == found.value);
        prop_assert_eq!(first, Some(&found), "{:?}", a);
        Ok(())
    }

    fn tie_law<T: PartialOrd + Clone + Debug>(
        h: Harder,
        value: T,
        units: (usize, usize),
    ) -> Result<(), TestCaseError> {
        let (x, y) = (
            Worst {
                value: value.clone(),
                unit: units.0,
            },
            Worst {
                value,
                unit: units.1,
            },
        );
        prop_assert_eq!(worse(h, Some(x.clone()), Some(y)), Some(x));
        Ok(())
    }

    proptest! {
        /// Given three candidate lists of counts and a direction
        /// When each is folded to its worst
        /// Then the worst of two concatenated lists is the worse of their worsts, none is the
        /// identity, and `worse` is associative (P7)
        #[test]
        fn the_worst_is_a_monoid_over_counts(
            h in harder(),
            a in candidates(counts(), 0),
            b in candidates(counts(), 100),
            c in candidates(counts(), 200),
        ) {
            monoid_laws(h, &a, &b, &c)?;
        }

        /// Given three candidate lists of ratios and a direction
        /// When each is folded to its worst
        /// Then the same monoid laws hold for float values (P7)
        #[test]
        fn the_worst_is_a_monoid_over_ratios(
            h in harder(),
            a in candidates(ratios(), 0),
            b in candidates(ratios(), 100),
            c in candidates(ratios(), 200),
        ) {
            monoid_laws(h, &a, &b, &c)?;
        }

        /// Given a candidate list and a direction
        /// When it is folded
        /// Then it has no worst exactly when it is empty; otherwise no candidate is strictly
        /// harder than the worst, which is the first candidate with its value (P8)
        #[test]
        fn the_worst_is_the_first_hardest_candidate(
            h in harder(),
            counts in candidates(counts(), 0),
            ratios in candidates(ratios(), 0),
        ) {
            worst_laws(h, &counts)?;
            worst_laws(h, &ratios)?;
        }

        /// Given two candidates of equal value and a direction
        /// When the worse of the two is taken
        /// Then it is the first (P9)
        #[test]
        fn a_tie_keeps_the_first(h in harder(), count in 0usize..4, ratio in prop::sample::select(ratios())) {
            tie_law(h, count, (1, 2))?;
            tie_law(h, ratio, (1, 2))?;
        }
    }

    mod passage_metrics {
        use super::harder_than;
        use crate::analysis::{Absence, FileAnalysis, Thresholds, analyze};
        use crate::nominalization::NominalizationCount;
        use crate::passage::{PASSAGE_WORDS, Passage, passages};
        use crate::prose::SourceFormat;
        use crate::readability::{Readability, readability};
        use crate::testing::markdown_document;
        use crate::worst::{Harder, MetricWorst, passage_worsts};
        use proptest::prelude::*;
        use proptest::test_runner::TestCaseError;
        use std::ops::Range;

        const THRESHOLDS: Thresholds = Thresholds {
            max_sentence_len: 25,
            max_mdd: 3.0,
            max_tree_depth: 5,
            max_clauses: 2,
        };

        fn analyzed(source: &str) -> FileAnalysis {
            analyze(source, SourceFormat::Markdown, &THRESHOLDS)
        }

        type Pick = fn(&Readability) -> f64;

        /// A score's name, how it is read, its direction and its worst value.
        type Score = (&'static str, Pick, Harder, MetricWorst<f64, Range<usize>>);

        /// Each score's name, how it is read from a passage's scores, its direction, and its
        /// worst value from `passage_worsts`.
        fn scores(file: &FileAnalysis) -> [Score; 3] {
            let w = passage_worsts(file);
            [
                (
                    "FRE",
                    |r| r.flesch_reading_ease,
                    Harder::Lower,
                    w.flesch_reading_ease,
                ),
                (
                    "FKGL",
                    |r| r.flesch_kincaid_grade,
                    Harder::Higher,
                    w.flesch_kincaid_grade,
                ),
                ("Fog", |r| r.gunning_fog, Harder::Higher, w.gunning_fog),
            ]
        }

        /// P10 for one score: found at a passage exactly when the file has a sentence, with
        /// that passage's score, no passage strictly harder and none before it as hard.
        fn score_law(
            file: &FileAnalysis,
            (name, pick, h, got): Score,
        ) -> Result<(), TestCaseError> {
            let all = passages(&file.sentences);
            let score = |p: &Passage| readability(p.counts).map(|r| pick(&r));
            let MetricWorst::Found {
                value,
                at: Some(at),
            } = got
            else {
                prop_assert!(file.sentences.is_empty(), "{}: {:?}", name, got);
                return Ok(());
            };
            let k = all.iter().position(|p| p.source_range == at);
            prop_assert!(k.is_some(), "{}: {:?} is no passage", name, at);
            let k = k.unwrap_or_default();
            prop_assert_eq!(score(&all[k]), Some(value), "{}", name);
            for (i, p) in all.iter().enumerate() {
                let other = score(p).unwrap_or(value);
                prop_assert!(
                    !harder_than(h, &other, &value),
                    "{}: passage {} is harder",
                    name,
                    i
                );
                prop_assert!(
                    i >= k || other != value,
                    "{}: passage {} is as hard and earlier",
                    name,
                    i
                );
            }
            Ok(())
        }

        /// P10 and P13 for the ratio: the first passage with the highest ratio, its count as the
        /// value, located only when it holds a nominalization.
        fn ratio_law(file: &FileAnalysis) -> Result<(), TestCaseError> {
            let all = passages(&file.sentences);
            let got = passage_worsts(file).nominalization_ratio;
            let MetricWorst::Found { value, at } = got else {
                prop_assert!(file.sentences.is_empty(), "{:?}", got);
                return Ok(());
            };
            let ratio = |n: NominalizationCount| n.ratio().unwrap_or_default();
            let k = all
                .iter()
                .position(|p| ratio(p.nominalizations) == ratio(value));
            prop_assert!(k.is_some(), "{:?} is no passage's ratio", value);
            let first = &all[k.unwrap_or_default()];
            prop_assert_eq!(first.nominalizations, value);
            prop_assert!(all.iter().all(|p| ratio(p.nominalizations) <= ratio(value)));
            let expected_at = (value.nominalizations > 0).then(|| first.source_range.clone());
            prop_assert_eq!(at, expected_at);
            Ok(())
        }

        /// Markdown documents of fewer than 100 words with a sentence; about four in five
        /// documents are filtered out, which counts against proptest's local limit (65536), not
        /// against `prop_assume!`'s global one (1024), which they exceeded (audit 026).
        fn short_documents() -> impl Strategy<Value = String> {
            markdown_document().prop_filter("fewer than 100 words, a sentence", |d| {
                let file = analyzed(d);
                file.totals.words < PASSAGE_WORDS && !file.sentences.is_empty()
            })
        }

        proptest! {
            /// Given a Markdown document and its analysis
            /// When its worst passage scores and ratio are taken
            /// Then each is found exactly when the file has a sentence, is the score (ratio) of
            /// one of its passages, located there, with no passage harder and none earlier as
            /// hard; a worst ratio of 0 has no location (P10, P12, P13)
            #[test]
            fn the_worst_passage_is_the_first_hardest(d in markdown_document()) {
                let file = analyzed(&d);
                for score in scores(&file) {
                    score_law(&file, score)?;
                }
                ratio_law(&file)?;
            }

            /// Given a Markdown document of fewer than 100 words with a sentence
            /// When its worst passage scores and ratio are taken
            /// Then they are the whole file's, at its sentences' source range (P11)
            #[test]
            fn a_file_under_100_words_is_its_own_worst_passage(d in short_documents()) {
                let file = analyzed(&d);
                let whole = file.sentences[0].source_range.start..file.sentences[file.sentences.len() - 1].source_range.end;
                for (name, pick, _, got) in scores(&file) {
                    let expected = file.readability.map(|r| pick(&r));
                    prop_assert_eq!(got, MetricWorst::Found { value: expected.unwrap_or(f64::NAN), at: Some(whole.clone()) }, "{}", name);
                }
                let at = (file.nominalizations.nominalizations > 0).then_some(whole);
                prop_assert_eq!(passage_worsts(&file).nominalization_ratio, MetricWorst::Found { value: file.nominalizations, at });
            }
        }

        /// Given an empty file and a file of only a heading
        /// When their worst passage scores and ratio are taken
        /// Then the scores are absent with `no sentences` and the ratio with `no words` (P12)
        #[test]
        fn a_file_without_sentences_has_absent_passage_worsts() {
            for source in ["", "# Only a heading\n"] {
                let w = passage_worsts(&analyzed(source));
                let no_sentences = MetricWorst::Absent(Absence::NoSentences);
                assert_eq!(w.flesch_reading_ease, no_sentences, "{source:?}");
                assert_eq!(w.flesch_kincaid_grade, no_sentences, "{source:?}");
                assert_eq!(w.gunning_fog, no_sentences, "{source:?}");
                assert_eq!(
                    w.nominalization_ratio,
                    MetricWorst::Absent(Absence::NoWords),
                    "{source:?}"
                );
            }
        }

        /// The source text of a found worst value's location.
        fn text_at<T: std::fmt::Debug>(
            source: &str,
            worst: &MetricWorst<T, Range<usize>>,
        ) -> String {
            match worst {
                MetricWorst::Found { at: Some(at), .. } => source[at.clone()].to_owned(),
                other => format!("not located: {other:?}"),
            }
        }

        fn value<T: Copy + std::fmt::Debug>(worst: &MetricWorst<T, Range<usize>>) -> T {
            match worst {
                MetricWorst::Found { value, .. } => *value,
                other => panic!("not found: {other:?}"),
            }
        }

        /// Given `passages.md` (the delta's witness, 127 words)
        /// When its worst passage scores and ratio are taken
        /// Then FRE, FKGL and Fog are the 100-word passage from `The dog ran` to `Some days are
        /// long.`, reading 56.33, 7.66 and 10.44; the ratio is the coverage passage's, 10 of 107
        /// words, ending `quiet celebration.` (W2)
        #[test]
        fn the_passages_fixture_has_its_worst_passages() {
            let source = include_str!("../tests/fixtures/passages.md");
            let w = passage_worsts(&analyzed(source));
            for (worst, expected) in [
                (&w.flesch_reading_ease, "56.33"),
                (&w.flesch_kincaid_grade, "7.66"),
                (&w.gunning_fog, "10.44"),
            ] {
                let text = text_at(source, worst);
                assert!(
                    text.starts_with("The dog ran") && text.ends_with("Some days are long."),
                    "{text}"
                );
                assert_eq!(format!("{:.2}", value(worst)), expected);
            }
            let ratio = &w.nominalization_ratio;
            assert_eq!(
                value(ratio),
                NominalizationCount {
                    nominalizations: 10,
                    words: 107
                }
            );
            let text = text_at(source, ratio);
            assert!(
                text.starts_with("The dog ran") && text.ends_with("quiet celebration."),
                "{text}"
            );
        }

        /// Given `long.md` (37 words, so one passage, no nominalization)
        /// When its worst passage scores and ratio are taken
        /// Then the scores are the whole file's at its sentences' range, and the ratio is 0 of
        /// 37 words with no location (W3)
        #[test]
        fn the_long_fixture_is_its_own_worst_passage() {
            let source = include_str!("../tests/fixtures/long.md");
            let file = analyzed(source);
            for (name, pick, _, got) in scores(&file) {
                assert_eq!(
                    Some(value(&got)),
                    file.readability.map(|r| pick(&r)),
                    "{name}"
                );
                let text = text_at(source, &got);
                assert!(
                    text.starts_with("Short opener") && text.ends_with("A short closing line."),
                    "{text}"
                );
            }
            assert_eq!(
                passage_worsts(&file).nominalization_ratio,
                MetricWorst::Found {
                    value: NominalizationCount {
                        nominalizations: 0,
                        words: 37
                    },
                    at: None
                }
            );
        }
    }
}
