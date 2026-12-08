//! Worst values (delta 001 M6): the hardest-to-read candidate of a metric, the first on a tie.
//! The fold is a monoid over `Option<Worst>`, `None` its identity, so a file's worst is the fold
//! of its units and a run's worst the fold of its files' worsts.
//! The 90th percentile (delta 001 M7) is the other aggregate a report can show.

use std::cmp::Ordering;
use std::ops::Range;

use crate::analysis::{Absence, FileAnalysis, SentenceAnalysis, SentenceSyntax};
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

/// A total order on metric values: equal values sort together, a NaN never panics.
pub trait Ranked: Copy + PartialOrd {
    fn rank_cmp(&self, other: &Self) -> Ordering;
}

impl Ranked for f64 {
    fn rank_cmp(&self, other: &Self) -> Ordering {
        self.total_cmp(other)
    }
}

impl Ranked for usize {
    fn rank_cmp(&self, other: &Self) -> Ordering {
        self.cmp(other)
    }
}

/// The 90th percentile: the value at rank ⌈9n/10⌉ of the values sorted ascending (`Lower`,
/// Flesch Reading Ease: ⌈n/10⌉, the same tail on the hard side), with the first candidate
/// holding it; `None` without a candidate.
pub fn p90<T: Ranked, U>(
    harder: Harder,
    candidates: impl IntoIterator<Item = Worst<T, U>>,
) -> Option<Worst<T, U>> {
    let all: Vec<Worst<T, U>> = candidates.into_iter().collect();
    let mut values: Vec<T> = all.iter().map(|c| c.value).collect();
    values.sort_by(T::rank_cmp);
    let value = *values.get(p90_rank(harder, values.len()).checked_sub(1)?)?;
    all.into_iter().find(|c| c.value.rank_cmp(&value).is_eq())
}

/// The 1-based rank of the 90th percentile among `n` values sorted ascending.
fn p90_rank(harder: Harder, n: usize) -> usize {
    match harder {
        Harder::Higher => (9 * n).div_ceil(10),
        Harder::Lower => n.div_ceil(10),
    }
}

/// Which value of a metric's candidates a report shows (delta 001 M7): its worst (the default)
/// or its 90th percentile. Its values name `analyze --aggregate`'s (a derive; no I/O).
#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum Aggregate {
    /// The hardest-to-read passage or sentence.
    Worst,
    /// The 90th percentile: the value at the hard-side 90 % rank.
    P90,
}

impl Aggregate {
    /// Its name in the table's header, in the JSON key of a metric's value and as the value of
    /// `--aggregate`.
    pub fn label(self) -> &'static str {
        match self {
            Self::Worst => "worst",
            Self::P90 => "p90",
        }
    }

    /// This aggregate of `candidates`; `None` without a candidate.
    pub fn of<T: Ranked, U>(
        self,
        harder: Harder,
        candidates: impl IntoIterator<Item = Worst<T, U>>,
    ) -> Option<Worst<T, U>> {
        match self {
            Self::Worst => worst(harder, candidates),
            Self::P90 => p90(harder, candidates),
        }
    }
}

/// A metric's worst (or p90) value in one file: absent with its reason, no candidate
/// (center-embedding's `none`), or found with its unit's location `at` (`None` for a value 0 of
/// subordinate clauses or of the nominalization ratio, which names no unit).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MetricWorst<T, L> {
    Absent(Absence),
    NoCandidate,
    Found { value: T, at: Option<L> },
}

/// The worst values of the passage metrics (their p90 under `Aggregate::P90`; the name stays);
/// the ratio's value is its passage's count.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PassageWorsts<L> {
    pub flesch_reading_ease: MetricWorst<f64, L>,
    pub flesch_kincaid_grade: MetricWorst<f64, L>,
    pub gunning_fog: MetricWorst<f64, L>,
    pub nominalization_ratio: MetricWorst<NominalizationCount, L>,
}

/// The worst passage of `file` for each passage metric (its p90 passage under `Aggregate::P90`),
/// located by its source range.
pub fn passage_worsts(file: &FileAnalysis, aggregate: Aggregate) -> PassageWorsts<Range<usize>> {
    let all = passages(&file.sentences);
    let units: Vec<(Range<usize>, &Passage)> =
        all.iter().map(|p| (p.source_range.clone(), p)).collect();
    passage_aggregates(&units, aggregate)
}

/// The aggregate passage of `units` (each located by its `L`) for each passage metric; a run
/// pools its files' passages here.
pub fn passage_aggregates<L: Clone>(
    units: &[(L, &Passage)],
    aggregate: Aggregate,
) -> PassageWorsts<L> {
    let score = |pick, harder| score_worst(units, pick, harder, aggregate);
    PassageWorsts {
        flesch_reading_ease: score(|r| r.flesch_reading_ease, Harder::Lower),
        flesch_kincaid_grade: score(|r| r.flesch_kincaid_grade, Harder::Higher),
        gunning_fog: score(|r| r.gunning_fog, Harder::Higher),
        nominalization_ratio: ratio_worst(units, aggregate),
    }
}

/// The aggregate passage by the score `pick` reads, absent without a sentence.
fn score_worst<L: Clone>(
    units: &[(L, &Passage)],
    pick: fn(&Readability) -> f64,
    harder: Harder,
    aggregate: Aggregate,
) -> MetricWorst<f64, L> {
    let candidates = units.iter().filter_map(|(at, p)| {
        Some(Worst {
            value: pick(&readability(p.counts)?),
            unit: at,
        })
    });
    aggregate
        .of(harder, candidates)
        .map_or(MetricWorst::Absent(Absence::NoSentences), |w| {
            MetricWorst::Found {
                value: w.value,
                at: Some(w.unit.clone()),
            }
        })
}

/// The aggregate passage by nominalization ratio (the highest for `Worst`), with its count;
/// located only when it holds a nominalization; absent without a word.
fn ratio_worst<L: Clone>(
    units: &[(L, &Passage)],
    aggregate: Aggregate,
) -> MetricWorst<NominalizationCount, L> {
    let candidates = units.iter().filter_map(|(at, p)| {
        Some(Worst {
            value: p.nominalizations.ratio()?,
            unit: (at, p),
        })
    });
    aggregate
        .of(Harder::Higher, candidates)
        .map_or(MetricWorst::Absent(Absence::NoWords), |w| {
            let (at, p) = w.unit;
            let count = p.nominalizations;
            MetricWorst::Found {
                value: count,
                at: (count.nominalizations > 0).then(|| at.clone()),
            }
        })
}

/// The worst values of the sentence metrics (their p90 under `Aggregate::P90`; the name stays);
/// the syntactic ones come from parsed sentences only.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SentenceWorsts<L> {
    pub sentence_length: MetricWorst<usize, L>,
    pub mean_dependency_distance: MetricWorst<f64, L>,
    pub tree_depth: MetricWorst<usize, L>,
    pub subordinate_clauses: MetricWorst<usize, L>,
    pub center_embedding: MetricWorst<usize, L>,
}

/// The worst sentence of `file` for each sentence metric (its p90 sentence under
/// `Aggregate::P90`), located by its source range.
pub fn sentence_worsts(file: &FileAnalysis, aggregate: Aggregate) -> SentenceWorsts<Range<usize>> {
    let units: Vec<(Range<usize>, &SentenceAnalysis)> = file
        .sentences
        .iter()
        .map(|s| (s.source_range.clone(), s))
        .collect();
    sentence_aggregates(&units, aggregate)
}

/// The aggregate sentence of `units` (each located by its `L`) for each sentence metric; a run
/// pools its files' sentences here. Absences follow from the units given: any sentence, any
/// parsed sentence.
pub fn sentence_aggregates<L: Clone>(
    units: &[(L, &SentenceAnalysis)],
    aggregate: Aggregate,
) -> SentenceWorsts<L> {
    let parsed: Vec<(&SentenceSyntax, &L)> = units
        .iter()
        .filter_map(|(at, s)| Some((s.syntax.parsed()?, at)))
        .collect();
    let any_parsed = !parsed.is_empty();
    SentenceWorsts {
        sentence_length: highest(
            aggregate,
            units.iter().map(|(at, s)| (s.counts.words, at)),
            MetricWorst::Absent(Absence::NoSentences),
            |_| true,
        ),
        mean_dependency_distance: highest(
            aggregate,
            parsed
                .iter()
                .filter_map(|&(x, r)| Some((x.metrics.mdd()?, r))),
            unless_parsed(
                any_parsed,
                MetricWorst::Absent(Absence::NoContentDependency),
            ),
            |_| true,
        ),
        tree_depth: highest(
            aggregate,
            parsed.iter().map(|&(x, r)| (x.metrics.depth, r)),
            MetricWorst::Absent(Absence::NoParse),
            |_| true,
        ),
        subordinate_clauses: highest(
            aggregate,
            parsed.iter().map(|&(x, r)| (x.metrics.clauses, r)),
            MetricWorst::Absent(Absence::NoParse),
            |&clauses| clauses > 0,
        ),
        center_embedding: highest(
            aggregate,
            parsed
                .iter()
                .filter_map(|&(x, r)| Some((deepest_embedding(x)?, r))),
            unless_parsed(any_parsed, MetricWorst::NoCandidate),
            |_| true,
        ),
    }
}

/// The most words between any of a parsed sentence's center-embedded subjects and verbs.
fn deepest_embedding(syntax: &SentenceSyntax) -> Option<usize> {
    syntax
        .metrics
        .center_embeddings
        .iter()
        .map(|c| c.words_between)
        .max()
}

/// `without_candidate` when some sentence was parsed, else absent with `no parse`.
fn unless_parsed<T, L>(
    any_parsed: bool,
    without_candidate: MetricWorst<T, L>,
) -> MetricWorst<T, L> {
    if any_parsed {
        without_candidate
    } else {
        MetricWorst::Absent(Absence::NoParse)
    }
}

/// The aggregate candidate (the first highest for `Worst`), located at its range when `located`
/// holds for its value; `without_candidate` when there is none.
fn highest<'a, T: Ranked, L: Clone + 'a>(
    aggregate: Aggregate,
    candidates: impl IntoIterator<Item = (T, &'a L)>,
    without_candidate: MetricWorst<T, L>,
    located: fn(&T) -> bool,
) -> MetricWorst<T, L> {
    let candidates = candidates
        .into_iter()
        .map(|(value, unit)| Worst { value, unit });
    aggregate
        .of(Harder::Higher, candidates)
        .map_or(without_candidate, |w| MetricWorst::Found {
            at: located(&w.value).then(|| w.unit.clone()),
            value: w.value,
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

    type Located<T> = MetricWorst<T, Range<usize>>;

    /// P7 for one sentence metric (higher is harder): under `P90` the same variant as under
    /// `Worst`; when found, the p90 of `candidates` (values with their units' ranges), at the
    /// first candidate with that value unless `located` fails for the value (a 0 of subordinate
    /// clauses).
    fn p90_law<T: Ranked + Debug>(
        name: &str,
        (under_worst, under_p90): (&Located<T>, &Located<T>),
        candidates: &[(T, Range<usize>)],
        located: fn(&T) -> bool,
    ) -> Result<(), TestCaseError> {
        let expected = match under_worst {
            MetricWorst::Found { .. } => {
                let units = candidates.iter().map(|(value, unit)| Worst {
                    value: *value,
                    unit: unit.clone(),
                });
                let Some(w) = p90(Harder::Higher, units) else {
                    return Err(TestCaseError::fail(format!(
                        "{name}: found without a candidate"
                    )));
                };
                MetricWorst::Found {
                    at: located(&w.value).then_some(w.unit),
                    value: w.value,
                }
            }
            other => other.clone(),
        };
        prop_assert_eq!(under_p90, &expected, "{}", name);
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

    mod p90_of_candidates {
        use super::{Candidate, harder, harder_than, ratios};
        use crate::worst::{Aggregate, Harder, Ranked, Worst, p90, worst};
        use proptest::prelude::*;
        use proptest::test_runner::TestCaseError;
        use std::fmt::Debug;

        fn indexed<T>(values: Vec<T>) -> Vec<Candidate<T>> {
            values
                .into_iter()
                .enumerate()
                .map(|(unit, value)| Worst { value, unit })
                .collect()
        }

        /// Candidate lists of 0 to 40 values drawn from `values`, 11 or more in about 3 of 4
        /// lists; units are their indices.
        fn long_lists<T: Debug + Clone + 'static>(
            values: impl Strategy<Value = T> + Clone + 'static,
        ) -> impl Strategy<Value = Vec<Candidate<T>>> {
            prop_oneof![
                1 => prop::collection::vec(values.clone(), 0..=10),
                3 => prop::collection::vec(values, 11..=40),
            ]
            .prop_map(indexed)
        }

        /// Counts from a small set (ties) or a wide range (mostly distinct).
        fn long_counts() -> impl Strategy<Value = Vec<Candidate<usize>>> {
            prop_oneof![long_lists(0usize..4), long_lists(0usize..1000)]
        }

        /// Scores from a small set (ties) or a wide range (mostly distinct).
        fn long_scores() -> impl Strategy<Value = Vec<Candidate<f64>>> {
            prop_oneof![
                long_lists(prop::sample::select(ratios())),
                long_lists(-50.0f64..120.0)
            ]
        }

        /// The p90's rank among `n` values sorted ascending, stated by counting: the smallest
        /// `r` with `10·r ≥ 9·n` (`Higher`) or `10·r ≥ n` (`Lower`).
        fn rank(h: Harder, n: usize) -> usize {
            let share = match h {
                Harder::Higher => 9 * n,
                Harder::Lower => n,
            };
            (0..=n).find(|r| 10 * r >= share).unwrap_or(n)
        }

        /// P1–P5 for one candidate list.
        fn p90_laws<T: Ranked + Debug>(h: Harder, c: &[Candidate<T>]) -> Result<(), TestCaseError> {
            let got = p90(h, c.iter().copied());
            prop_assert_eq!(got.is_none(), c.is_empty(), "P1: {:?}", got);
            let Some(found) = got else {
                return Ok(());
            };
            let v = found.value;
            let first = c.iter().find(|x| x.value.rank_cmp(&v).is_eq());
            prop_assert_eq!(first, Some(&found), "P2: {:?}", c);
            let r = rank(h, c.len());
            let at_most = c.iter().filter(|x| x.value <= v).count();
            let below = c.iter().filter(|x| x.value < v).count();
            prop_assert!(
                at_most >= r && below < r,
                "P3: {:?} at rank {} of {:?}",
                v,
                r,
                c
            );
            if let Some(w) = worst(h, c.iter().copied()) {
                prop_assert!(!harder_than(h, &v, &w.value), "P4: {:?} beyond {:?}", v, w);
                let small = match h {
                    Harder::Higher => c.len() <= 9,
                    Harder::Lower => c.len() <= 10,
                };
                if small {
                    prop_assert_eq!(found, w, "P5");
                }
            }
            Ok(())
        }

        /// P6 for one candidate list.
        fn dispatch_law<T: Ranked + Debug>(
            h: Harder,
            c: &[Candidate<T>],
        ) -> Result<(), TestCaseError> {
            prop_assert_eq!(
                Aggregate::Worst.of(h, c.iter().copied()),
                worst(h, c.iter().copied())
            );
            prop_assert_eq!(
                Aggregate::P90.of(h, c.iter().copied()),
                p90(h, c.iter().copied())
            );
            Ok(())
        }

        proptest! {
            /// Given a list of up to 40 candidates and a direction
            /// When its 90th percentile is taken
            /// Then it exists exactly with a candidate (P1), is the first candidate with its value
            /// (P2), sits at rank ⌈9n/10⌉ (FRE ⌈n/10⌉) of the sorted values (P3), is no harder
            /// than the worst (P4), and is the worst for at most 9 (FRE 10) candidates (P5)
            #[test]
            fn the_p90_is_the_first_candidate_at_its_rank(
                h in harder(),
                counts in long_counts(),
                scores in long_scores(),
            ) {
                p90_laws(h, &counts)?;
                p90_laws(h, &scores)?;
            }

            /// Given a list of candidates and a direction
            /// When each aggregate is taken
            /// Then `Worst` is the worst and `P90` the 90th percentile (P6)
            #[test]
            fn an_aggregate_is_its_value_of_the_candidates(
                h in harder(),
                counts in long_counts(),
                scores in long_scores(),
            ) {
                dispatch_law(h, &counts)?;
                dispatch_law(h, &scores)?;
            }
        }

        /// Given passages.md's sentence lengths, the values 0 to 10, and small lists
        /// When their 90th percentile is taken
        /// Then passages.md's is 11 at sentence 3 (its worst is 30 at 12); 0..=10 gives 9 for
        /// `Higher` (rank 10) and 1 for `Lower` (rank 2); `Lower [3.0, 1.0]` gives 1.0; a tie
        /// gives the first; no candidate gives none; `Aggregate::P90` gives passages.md's 11 (W1)
        #[test]
        fn witnesses_of_the_p90() {
            let lengths = indexed(vec![6usize, 5, 9, 11, 6, 8, 8, 6, 9, 6, 6, 6, 30, 4, 7]);
            let found = |h, c: &[Candidate<usize>]| p90(h, c.iter().copied());
            assert_eq!(
                found(Harder::Higher, &lengths),
                Some(Worst { value: 11, unit: 3 })
            );
            assert_eq!(
                Aggregate::P90.of(Harder::Higher, lengths.iter().copied()),
                Some(Worst { value: 11, unit: 3 })
            );
            assert_eq!(
                worst(Harder::Higher, lengths.iter().copied()),
                Some(Worst {
                    value: 30,
                    unit: 12
                })
            );
            let eleven = indexed((0usize..=10).collect());
            assert_eq!(found(Harder::Higher, &eleven).map(|w| w.value), Some(9));
            assert_eq!(found(Harder::Lower, &eleven).map(|w| w.value), Some(1));
            let two = indexed(vec![3.0, 1.0]);
            assert_eq!(
                p90(Harder::Lower, two.iter().copied()),
                Some(Worst {
                    value: 1.0,
                    unit: 1
                })
            );
            assert_eq!(
                found(Harder::Higher, &indexed(vec![1, 1])),
                Some(Worst { value: 1, unit: 0 })
            );
            assert_eq!(found(Harder::Higher, &[]), None);
        }
    }

    mod passage_metrics {
        use super::harder_than;
        use crate::analysis::{
            Absence, FileAnalysis, SentenceAnalysis, Syntax, Thresholds, analyze,
        };
        use crate::nominalization::NominalizationCount;
        use crate::passage::{PASSAGE_WORDS, Passage, passages};
        use crate::prose::SourceFormat;
        use crate::readability::{Readability, SurfaceCounts, readability};
        use crate::testing::{any_file_analysis, markdown_document};
        use crate::worst::{Aggregate, Harder, MetricWorst, Worst, p90, passage_worsts};
        use proptest::prelude::*;
        use proptest::test_runner::TestCaseError;
        use std::ops::Range;

        pub(super) const THRESHOLDS: Thresholds = Thresholds {
            max_sentence_len: 25,
            max_mdd: 3.0,
            max_tree_depth: 5,
            max_clauses: 2,
        };

        pub(super) fn analyzed(source: &str) -> FileAnalysis {
            analyze(source, SourceFormat::Markdown, &THRESHOLDS)
        }

        type Pick = fn(&Readability) -> f64;

        /// A score's name, how it is read, its direction and its worst value.
        type Score = (&'static str, Pick, Harder, MetricWorst<f64, Range<usize>>);

        /// Each score's name, how it is read from a passage's scores, its direction, and its
        /// worst value from `passage_worsts`.
        fn scores(file: &FileAnalysis) -> [Score; 3] {
            let w = passage_worsts(file, Aggregate::Worst);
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
            let got = passage_worsts(file, Aggregate::Worst).nominalization_ratio;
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
                prop_assert_eq!(passage_worsts(&file, Aggregate::Worst).nominalization_ratio, MetricWorst::Found { value: file.nominalizations, at });
            }
        }

        /// P7 for the passage metrics of one file.
        fn passage_p90_law(file: &FileAnalysis) -> Result<(), TestCaseError> {
            let all = passages(&file.sentences);
            let under = |a| passage_worsts(file, a);
            let (w, p) = (under(Aggregate::Worst), under(Aggregate::P90));
            for ((name, pick, h, _), (got, expected)) in scores(file).into_iter().zip([
                (&p.flesch_reading_ease, &w.flesch_reading_ease),
                (&p.flesch_kincaid_grade, &w.flesch_kincaid_grade),
                (&p.gunning_fog, &w.gunning_fog),
            ]) {
                let units = all.iter().filter_map(|x| {
                    Some(Worst {
                        value: pick(&readability(x.counts)?),
                        unit: x.source_range.clone(),
                    })
                });
                let want = match expected {
                    MetricWorst::Found { .. } => {
                        p90(h, units).map_or(MetricWorst::NoCandidate, |x| MetricWorst::Found {
                            value: x.value,
                            at: Some(x.unit),
                        })
                    }
                    other => other.clone(),
                };
                prop_assert_eq!(got, &want, "{}", name);
            }
            let ratios = all.iter().filter_map(|x| {
                Some(Worst {
                    value: x.nominalizations.ratio()?,
                    unit: x,
                })
            });
            let want = match w.nominalization_ratio {
                MetricWorst::Found { .. } => {
                    p90(Harder::Higher, ratios).map_or(MetricWorst::NoCandidate, |x| {
                        let count = x.unit.nominalizations;
                        MetricWorst::Found {
                            value: count,
                            at: (count.nominalizations > 0).then(|| x.unit.source_range.clone()),
                        }
                    })
                }
                other => other,
            };
            prop_assert_eq!(p.nominalization_ratio, want, "ratio");
            Ok(())
        }

        proptest! {
            /// Given a Markdown document's analysis and a synthetic analysis
            /// When their passage metrics are taken under `--aggregate p90`
            /// Then each has its variant under `Worst`, and when found the p90 of its passages'
            /// values, at the first passage with it; a ratio of 0 has no location (P7)
            #[test]
            fn a_files_p90_passage_is_the_p90_of_its_passages(
                d in markdown_document(),
                file in any_file_analysis(),
            ) {
                passage_p90_law(&analyzed(&d))?;
                passage_p90_law(&file)?;
            }
        }

        /// Given 25 sentences of 10 words, sentence `i` with `10 + i` syllables (16 passages of
        /// 10 sentences, FKGL rising with each passage)
        /// When the worst and the p90 FKGL are taken
        /// Then the worst is the 16th passage's and the p90 the 15th's (rank 15 of 16) (W2b)
        #[test]
        fn the_p90_of_16_passages_is_the_15th() {
            let sentences: Vec<SentenceAnalysis> = (0..25)
                .map(|i| {
                    let counts = SurfaceCounts {
                        words: 10,
                        sentences: 1,
                        syllables: 10 + i,
                        complex_words: 0,
                    };
                    SentenceAnalysis {
                        source_range: 20 * i..20 * i + 10,
                        counts,
                        readability: readability(counts),
                        flags: Vec::new(),
                        syntax: Syntax::Unparsed,
                        nominalizations: NominalizationCount {
                            nominalizations: 0,
                            words: 10,
                        },
                    }
                })
                .collect();
            let totals: SurfaceCounts = sentences.iter().map(|s| s.counts).sum();
            let file = FileAnalysis {
                spans: 1,
                totals,
                readability: readability(totals),
                dependency_distance: None,
                nominalizations: sentences.iter().map(|s| s.nominalizations).sum(),
                passives: None,
                sentences,
            };
            let all = passages(&file.sentences);
            assert_eq!(all.len(), 16);
            let fkgl = |p: &Passage| readability(p.counts).map(|r| r.flesch_kincaid_grade);
            assert!(all.windows(2).all(|w| fkgl(&w[0]) < fkgl(&w[1])));
            let at = |k: usize| MetricWorst::Found {
                value: fkgl(&all[k]).unwrap_or(f64::NAN),
                at: Some(all[k].source_range.clone()),
            };
            assert_eq!(
                passage_worsts(&file, Aggregate::Worst).flesch_kincaid_grade,
                at(15)
            );
            assert_eq!(
                passage_worsts(&file, Aggregate::P90).flesch_kincaid_grade,
                at(14)
            );
        }

        /// Given an empty file and a file of only a heading
        /// When their worst passage scores and ratio are taken
        /// Then the scores are absent with `no sentences` and the ratio with `no words` (P12)
        #[test]
        fn a_file_without_sentences_has_absent_passage_worsts() {
            for source in ["", "# Only a heading\n"] {
                let w = passage_worsts(&analyzed(source), Aggregate::Worst);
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
        pub(super) fn text_at<T: std::fmt::Debug>(
            source: &str,
            worst: &MetricWorst<T, Range<usize>>,
        ) -> String {
            match worst {
                MetricWorst::Found { at: Some(at), .. } => source[at.clone()].to_owned(),
                other => format!("not located: {other:?}"),
            }
        }

        pub(super) fn value<T: Copy + std::fmt::Debug>(worst: &MetricWorst<T, Range<usize>>) -> T {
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
            let w = passage_worsts(&analyzed(source), Aggregate::Worst);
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
                passage_worsts(&file, Aggregate::Worst).nominalization_ratio,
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

    mod sentence_metrics {
        use super::passage_metrics::{THRESHOLDS, analyzed, text_at, value};
        use super::{harder_than, p90_law};
        use crate::analysis::{Absence, FileAnalysis, SentenceSyntax, analyze_parsed};
        use crate::dependency::Parser;
        use crate::prose::SourceFormat;
        use crate::testing::{
            EXAMPLE_CONLLU, EXAMPLE_TEXT, EveryTooLong, FixtureParser, PASSIVE_TEXT,
            ProjectedRoots, any_file_analysis, markdown_document, tokens_from_conllu,
        };
        use crate::worst::{
            Aggregate, Harder, MetricWorst, SentenceWorsts, passage_worsts, sentence_worsts,
        };
        use proptest::prelude::*;
        use proptest::test_runner::TestCaseError;
        use std::fmt::Debug;
        use std::ops::Range;

        type Located<T> = MetricWorst<T, Range<usize>>;

        #[allow(clippy::unwrap_used)]
        // why: a test helper; clippy's allow-unwrap-in-tests covers only #[test] items (audit 003).
        fn parsed_with<P: Parser>(source: &str, parser: &mut P) -> FileAnalysis {
            analyze_parsed(source, SourceFormat::Markdown, &THRESHOLDS, parser).unwrap()
        }

        /// The parsed sentences of `file` with their source ranges, in order.
        fn parsed_sentences(file: &FileAnalysis) -> Vec<(&SentenceSyntax, Range<usize>)> {
            file.sentences
                .iter()
                .filter_map(|s| Some((s.syntax.parsed()?, s.source_range.clone())))
                .collect()
        }

        /// The reason of an absent worst value.
        fn absence<T, L>(worst: &MetricWorst<T, L>) -> Option<Absence> {
            match worst {
                MetricWorst::Absent(reason) => Some(*reason),
                MetricWorst::NoCandidate | MetricWorst::Found { .. } => None,
            }
        }

        /// The location of a found worst value.
        fn at_of<T, L: Clone>(worst: &MetricWorst<T, L>) -> Option<L> {
            match worst {
                MetricWorst::Found { at, .. } => at.clone(),
                MetricWorst::Absent(_) | MetricWorst::NoCandidate => None,
            }
        }

        /// False only for a worst value found without a location.
        fn located<T, L>(worst: &MetricWorst<T, L>) -> bool {
            !matches!(worst, MetricWorst::Found { at: None, .. })
        }

        /// P14 for one metric: found exactly when it has a candidate; its value is a candidate's,
        /// no candidate is greater, and when located it is at the first candidate with that value.
        fn first_greatest<T: PartialOrd + Debug>(
            name: &str,
            got: &Located<T>,
            candidates: &[(T, Range<usize>)],
        ) -> Result<(), TestCaseError> {
            let MetricWorst::Found { value, at } = got else {
                prop_assert!(
                    candidates.is_empty(),
                    "{}: {:?} with a candidate",
                    name,
                    got
                );
                return Ok(());
            };
            let first = candidates.iter().position(|(v, _)| v == value);
            prop_assert!(first.is_some(), "{}: {:?} is no candidate's", name, value);
            prop_assert!(
                !candidates
                    .iter()
                    .any(|(v, _)| harder_than(Harder::Higher, v, value)),
                "{}: a candidate is greater than {:?}",
                name,
                value
            );
            if let Some(at) = at {
                prop_assert_eq!(at, &candidates[first.unwrap_or_default()].1, "{}", name);
            }
            Ok(())
        }

        /// P14 over the five metrics, each with its candidates as the Definitions state them.
        fn candidates_law(file: &FileAnalysis) -> Result<(), TestCaseError> {
            let w = sentence_worsts(file, Aggregate::Worst);
            let parsed = parsed_sentences(file);
            let pick = |f: fn(&SentenceSyntax) -> Option<usize>| -> Vec<(usize, Range<usize>)> {
                parsed
                    .iter()
                    .filter_map(|(x, r)| Some((f(x)?, r.clone())))
                    .collect()
            };
            let lengths: Vec<(usize, Range<usize>)> = file
                .sentences
                .iter()
                .map(|s| (s.counts.words, s.source_range.clone()))
                .collect();
            let mdds: Vec<(f64, Range<usize>)> = parsed
                .iter()
                .filter_map(|(x, r)| Some((x.metrics.mdd()?, r.clone())))
                .collect();
            first_greatest("sentence length", &w.sentence_length, &lengths)?;
            first_greatest("MDD", &w.mean_dependency_distance, &mdds)?;
            first_greatest(
                "tree depth",
                &w.tree_depth,
                &pick(|x| Some(x.metrics.depth)),
            )?;
            first_greatest(
                "clauses",
                &w.subordinate_clauses,
                &pick(|x| Some(x.metrics.clauses)),
            )?;
            first_greatest(
                "center-embedding",
                &w.center_embedding,
                &pick(|x| {
                    x.metrics
                        .center_embeddings
                        .iter()
                        .map(|c| c.words_between)
                        .max()
                }),
            )
        }

        /// P13: a worst 0 of subordinate clauses has no location, every other found value has one.
        fn unit_law(w: &SentenceWorsts<Range<usize>>) -> Result<(), TestCaseError> {
            if let MetricWorst::Found { value, at } = &w.subordinate_clauses {
                prop_assert_eq!(at.is_none(), *value == 0, "{:?}", w.subordinate_clauses);
            }
            prop_assert!(located(&w.sentence_length), "{:?}", w.sentence_length);
            prop_assert!(
                located(&w.mean_dependency_distance),
                "{:?}",
                w.mean_dependency_distance
            );
            prop_assert!(located(&w.tree_depth), "{:?}", w.tree_depth);
            prop_assert!(located(&w.center_embedding), "{:?}", w.center_embedding);
            Ok(())
        }

        /// P15: each absence and `NoCandidate` exactly for its reason.
        fn absence_law(file: &FileAnalysis) -> Result<(), TestCaseError> {
            let w = sentence_worsts(file, Aggregate::Worst);
            let parsed = parsed_sentences(file);
            let none_parsed = parsed.is_empty();
            let no_parse = Some(Absence::NoParse);
            prop_assert_eq!(
                absence(&w.sentence_length) == Some(Absence::NoSentences),
                file.sentences.is_empty()
            );
            prop_assert_eq!(absence(&w.tree_depth) == no_parse, none_parsed);
            prop_assert_eq!(absence(&w.subordinate_clauses) == no_parse, none_parsed);
            prop_assert_eq!(
                absence(&w.mean_dependency_distance) == no_parse,
                none_parsed
            );
            prop_assert_eq!(absence(&w.center_embedding) == no_parse, none_parsed);
            let no_mdd = parsed.iter().all(|(x, _)| x.metrics.mdd().is_none());
            prop_assert_eq!(
                absence(&w.mean_dependency_distance) == Some(Absence::NoContentDependency),
                !none_parsed && no_mdd
            );
            let no_embedding = parsed
                .iter()
                .all(|(x, _)| x.metrics.center_embeddings.is_empty());
            prop_assert_eq!(
                w.center_embedding == MetricWorst::NoCandidate,
                !none_parsed && no_embedding
            );
            Ok(())
        }

        /// P7 for the sentence metrics of one file, each with its candidates as the Definitions
        /// state them.
        fn sentence_p90_law(file: &FileAnalysis) -> Result<(), TestCaseError> {
            let (w, p) = (
                sentence_worsts(file, Aggregate::Worst),
                sentence_worsts(file, Aggregate::P90),
            );
            let parsed = parsed_sentences(file);
            let pick = |f: fn(&SentenceSyntax) -> Option<usize>| -> Vec<(usize, Range<usize>)> {
                parsed
                    .iter()
                    .filter_map(|(x, r)| Some((f(x)?, r.clone())))
                    .collect()
            };
            let lengths: Vec<(usize, Range<usize>)> = file
                .sentences
                .iter()
                .map(|s| (s.counts.words, s.source_range.clone()))
                .collect();
            let mdds: Vec<(f64, Range<usize>)> = parsed
                .iter()
                .filter_map(|(x, r)| Some((x.metrics.mdd()?, r.clone())))
                .collect();
            p90_law(
                "sentence length",
                (&w.sentence_length, &p.sentence_length),
                &lengths,
                |_| true,
            )?;
            p90_law(
                "MDD",
                (&w.mean_dependency_distance, &p.mean_dependency_distance),
                &mdds,
                |_| true,
            )?;
            p90_law(
                "tree depth",
                (&w.tree_depth, &p.tree_depth),
                &pick(|x| Some(x.metrics.depth)),
                |_| true,
            )?;
            p90_law(
                "clauses",
                (&w.subordinate_clauses, &p.subordinate_clauses),
                &pick(|x| Some(x.metrics.clauses)),
                |&clauses| clauses > 0,
            )?;
            p90_law(
                "center-embedding",
                (&w.center_embedding, &p.center_embedding),
                &pick(|x| {
                    x.metrics
                        .center_embeddings
                        .iter()
                        .map(|c| c.words_between)
                        .max()
                }),
                |_| true,
            )
        }

        proptest! {
            /// Given a synthetic analysis (every parse mode and knob) and a Markdown document's
            /// When their sentence metrics are taken under `--aggregate p90`
            /// Then each has its variant under `Worst`, and when found the p90 of its candidates,
            /// at the first candidate with it; a p90 of 0 subordinate clauses has no location (P7)
            #[test]
            fn a_files_p90_sentence_is_the_p90_of_its_candidates(
                file in any_file_analysis(),
                d in markdown_document(),
            ) {
                sentence_p90_law(&file)?;
                sentence_p90_law(&analyzed(&d))?;
            }
        }

        /// Given `passages.md` (15 sentences, 5 passages) and `long.md` (3 sentences, 1 passage)
        /// When their metrics are taken under `--aggregate p90`
        /// Then passages.md's sentence length is 11 at `The dog ran to us and we gave it a
        /// bone.` and its passage metrics are their worst; long.md's are all their worst (W2)
        #[test]
        fn the_fixtures_p90_values() {
            let source = include_str!("../tests/fixtures/passages.md");
            let file = analyzed(source);
            let p = sentence_worsts(&file, Aggregate::P90);
            assert_eq!(value(&p.sentence_length), 11);
            assert_eq!(
                text_at(source, &p.sentence_length),
                "The dog ran to us and we gave it a bone."
            );
            assert_eq!(
                passage_worsts(&file, Aggregate::P90),
                passage_worsts(&file, Aggregate::Worst)
            );
            let long = analyzed(include_str!("../tests/fixtures/long.md"));
            assert_eq!(
                passage_worsts(&long, Aggregate::P90),
                passage_worsts(&long, Aggregate::Worst)
            );
            assert_eq!(
                sentence_worsts(&long, Aggregate::P90),
                sentence_worsts(&long, Aggregate::Worst)
            );
        }

        proptest! {
            /// Given any analysis (no parser, every sentence too long, mixed, every sentence
            /// parsed; with the generator's knobs)
            /// When its worst sentence values are taken
            /// Then each metric is found exactly when it has a candidate, with the greatest
            /// candidate value, at the first candidate holding it (P14); found values are located
            /// except a worst 0 of subordinate clauses (P13)
            #[test]
            fn the_worst_sentence_is_the_first_greatest_candidate(file in any_file_analysis()) {
                candidates_law(&file)?;
                unit_law(&sentence_worsts(&file, Aggregate::Worst))?;
            }

            /// Given any analysis
            /// When its worst sentence values are taken
            /// Then each is absent exactly for its reason, center-embedding without a candidate
            /// exactly when parsed sentences hold none (P15), and the worst MDD is absent for the
            /// whole file's reason (P17)
            #[test]
            fn sentence_worsts_are_absent_for_their_reasons(file in any_file_analysis()) {
                absence_law(&file)?;
                prop_assert_eq!(
                    file.mean_dependency_distance().err(),
                    absence(&sentence_worsts(&file, Aggregate::Worst).mean_dependency_distance)
                );
            }

            /// Given any analysis
            /// When its worst syntactic values are taken
            /// Then each location is a parsed sentence's, never a too-long or unparsed one's (P16)
            #[test]
            fn syntactic_worsts_are_at_parsed_sentences(file in any_file_analysis()) {
                let w = sentence_worsts(&file, Aggregate::Worst);
                let parsed: Vec<Range<usize>> =
                    parsed_sentences(&file).into_iter().map(|(_, r)| r).collect();
                let syntactic = [
                    at_of(&w.mean_dependency_distance),
                    at_of(&w.tree_depth),
                    at_of(&w.subordinate_clauses),
                    at_of(&w.center_embedding),
                ];
                for at in syntactic.into_iter().flatten() {
                    prop_assert!(parsed.contains(&at), "{:?} is no parsed sentence", at);
                }
            }
        }

        /// Given `Go.` and `Stop!`, each parsed as one projected root (no content dependency)
        /// When the file's worst sentence values are taken
        /// Then tree depth is 0 at `Go.`, subordinate clauses 0 at no location, center-embedding
        /// has no candidate, MDD is absent with `no content dependency`, and sentence length (1
        /// and 1) is at the first sentence (W4)
        #[test]
        fn projected_roots_have_a_located_depth_0_and_no_unit_for_0_clauses() {
            let source = "Go.\n\nStop!\n";
            let w = sentence_worsts(&parsed_with(source, &mut ProjectedRoots), Aggregate::Worst);
            assert_eq!(value(&w.tree_depth), 0);
            assert_eq!(text_at(source, &w.tree_depth), "Go.");
            assert_eq!(
                w.subordinate_clauses,
                MetricWorst::Found { value: 0, at: None }
            );
            assert_eq!(w.center_embedding, MetricWorst::NoCandidate);
            assert_eq!(
                w.mean_dependency_distance,
                MetricWorst::Absent(Absence::NoContentDependency)
            );
            assert_eq!(value(&w.sentence_length), 1);
            assert_eq!(text_at(source, &w.sentence_length), "Go.");
        }

        /// Given `PASSIVE_TEXT` found too long for the model
        /// When its worst sentence values are taken
        /// Then the four syntactic ones are absent with `no parse`; sentence length is found (W4)
        #[test]
        fn a_file_too_long_for_the_model_has_no_syntactic_worst() {
            let w = sentence_worsts(
                &parsed_with(PASSIVE_TEXT, &mut EveryTooLong),
                Aggregate::Worst,
            );
            let no_parse = Absence::NoParse;
            assert_eq!(w.mean_dependency_distance, MetricWorst::Absent(no_parse));
            assert_eq!(w.tree_depth, MetricWorst::Absent(no_parse));
            assert_eq!(w.subordinate_clauses, MetricWorst::Absent(no_parse));
            assert_eq!(w.center_embedding, MetricWorst::Absent(no_parse));
            assert_eq!(value(&w.sentence_length), 13);
            assert_eq!(text_at(PASSIVE_TEXT, &w.sentence_length), PASSIVE_TEXT);
        }

        /// Given `EXAMPLE_TEXT` parsed from `EXAMPLE_CONLLU`
        /// When its worst sentence values are taken
        /// Then tree depth is 4, subordinate clauses 1, center-embedding 8 and MDD 32/12, each at
        /// the sentence (W4)
        #[test]
        fn the_example_sentence_is_its_own_worst_syntax() {
            let mut parser = FixtureParser(vec![(
                EXAMPLE_TEXT.to_owned(),
                tokens_from_conllu(EXAMPLE_CONLLU),
            )]);
            let w = sentence_worsts(&parsed_with(EXAMPLE_TEXT, &mut parser), Aggregate::Worst);
            assert_eq!(value(&w.tree_depth), 4);
            assert_eq!(value(&w.subordinate_clauses), 1);
            assert_eq!(value(&w.center_embedding), 8);
            assert_eq!(value(&w.mean_dependency_distance), 32.0 / 12.0);
            for text in [
                text_at(EXAMPLE_TEXT, &w.tree_depth),
                text_at(EXAMPLE_TEXT, &w.subordinate_clauses),
                text_at(EXAMPLE_TEXT, &w.center_embedding),
                text_at(EXAMPLE_TEXT, &w.mean_dependency_distance),
            ] {
                assert_eq!(text, EXAMPLE_TEXT);
            }
        }

        /// Given `X & runs.` parsed by hand: `X` the subject of `runs`, the symbol `&` a clause
        /// between them (no word)
        /// When its worst center-embedding is taken
        /// Then it is found with 0 words between, at the sentence (W4)
        #[test]
        fn a_center_embedding_of_0_words_is_a_located_candidate() {
            let text = "X & runs.";
            let conllu = "\
1	X	x	NOUN	_	_	3	nsubj	_	_
2	&	&	SYM	_	_	1	acl	_	_
3	runs	run	VERB	_	_	0	root	_	_
4	.	.	PUNCT	_	_	3	punct	_	_
";
            let mut parser = FixtureParser(vec![(text.to_owned(), tokens_from_conllu(conllu))]);
            let w = sentence_worsts(&parsed_with(text, &mut parser), Aggregate::Worst);
            assert_eq!(value(&w.center_embedding), 0);
            assert_eq!(text_at(text, &w.center_embedding), text);
        }

        /// Given `long.md` (sentences of 3, 30 and 4 words), unparsed
        /// When its worst sentence length is taken
        /// Then it is 30, at the sentence starting `This sentence keeps` (W3)
        #[test]
        fn the_long_fixtures_longest_sentence_is_its_worst() {
            let source = include_str!("../tests/fixtures/long.md");
            let w = sentence_worsts(&analyzed(source), Aggregate::Worst);
            assert_eq!(value(&w.sentence_length), 30);
            let text = text_at(source, &w.sentence_length);
            assert!(text.starts_with("This sentence keeps"), "{text}");
        }
    }

    mod run_metrics {
        use super::passage_metrics::analyzed;
        use crate::analysis::{Absence, FileAnalysis, SentenceAnalysis, SentenceSyntax, Syntax};
        use crate::nominalization::NominalizationCount;
        use crate::passage::{Passage, passages};
        use crate::readability::{Readability, SurfaceCounts, readability};
        use crate::testing::{any_file_analysis, markdown_document};
        use crate::worst::{
            Aggregate, Harder, MetricWorst, PassageWorsts, SentenceWorsts, Worst, p90,
            passage_aggregates, passage_worsts, sentence_aggregates, sentence_worsts, worse, worst,
        };
        use proptest::prelude::*;
        use proptest::test_runner::TestCaseError;
        use std::fmt::Debug;
        use std::ops::Range;

        /// A unit of a run: its file's index and its source range there.
        type Tag = (usize, Range<usize>);

        /// 0..=4 synthetic files; in a quarter of the runs the first file comes again at the end.
        fn files() -> impl Strategy<Value = Vec<FileAnalysis>> {
            (
                prop::collection::vec(any_file_analysis(), 0..=4),
                prop::bool::weighted(0.25),
            )
                .prop_map(|(mut files, repeat)| {
                    if let (true, Some(first)) = (repeat, files.first().cloned()) {
                        files.push(first);
                    }
                    files
                })
        }

        /// The run's passage aggregates: `files`' passages pooled in file order, each tagged.
        fn run_passages(files: &[FileAnalysis], a: Aggregate) -> PassageWorsts<Tag> {
            let all: Vec<Vec<Passage>> = files.iter().map(|f| passages(&f.sentences)).collect();
            let units: Vec<(Tag, &Passage)> = all
                .iter()
                .enumerate()
                .flat_map(|(i, ps)| ps.iter().map(move |p| ((i, p.source_range.clone()), p)))
                .collect();
            passage_aggregates(&units, a)
        }

        /// The run's sentence aggregates: `files`' sentences pooled in file order, each tagged.
        fn run_sentences(files: &[FileAnalysis], a: Aggregate) -> SentenceWorsts<Tag> {
            let units: Vec<(Tag, &SentenceAnalysis)> = files
                .iter()
                .enumerate()
                .flat_map(|(i, f)| {
                    f.sentences
                        .iter()
                        .map(move |s| ((i, s.source_range.clone()), s))
                })
                .collect();
            sentence_aggregates(&units, a)
        }

        /// A metric value as the laws compare it: its rank (the value; a ratio's ratio) and, for
        /// the ratio, the count shown.
        #[derive(Debug, Clone, Copy, PartialEq)]
        struct Shown {
            rank: f64,
            count: Option<NominalizationCount>,
        }

        fn score(rank: f64) -> Shown {
            Shown { rank, count: None }
        }

        fn whole(value: usize) -> Shown {
            score(value as f64)
        }

        fn ratio(count: NominalizationCount) -> Shown {
            Shown {
                rank: count.ratio().unwrap_or(f64::NAN),
                count: Some(count),
            }
        }

        fn shown<T: Copy, L: Clone>(
            w: &MetricWorst<T, L>,
            f: fn(T) -> Shown,
        ) -> MetricWorst<Shown, L> {
            match w {
                MetricWorst::Absent(reason) => MetricWorst::Absent(*reason),
                MetricWorst::NoCandidate => MetricWorst::NoCandidate,
                MetricWorst::Found { value, at } => MetricWorst::Found {
                    value: f(*value),
                    at: at.clone(),
                },
            }
        }

        const NAMES: [&str; 9] = [
            "FRE",
            "FKGL",
            "Fog",
            "ratio",
            "sentence length",
            "MDD",
            "tree depth",
            "clauses",
            "center-embedding",
        ];

        fn harder(m: usize) -> Harder {
            if m == 0 {
                Harder::Lower
            } else {
                Harder::Higher
            }
        }

        /// Whether a value of metric `m` names its unit: a ratio or a clause count of 0 does not.
        fn located(m: usize, value: &Shown) -> bool {
            !matches!(m, 3 | 7) || value.rank > 0.0
        }

        /// The nine metrics of a file's or a run's worsts, in `NAMES`' order.
        fn nine<L: Clone>(
            p: &PassageWorsts<L>,
            s: &SentenceWorsts<L>,
        ) -> [MetricWorst<Shown, L>; 9] {
            [
                shown(&p.flesch_reading_ease, score),
                shown(&p.flesch_kincaid_grade, score),
                shown(&p.gunning_fog, score),
                shown(&p.nominalization_ratio, ratio),
                shown(&s.sentence_length, whole),
                shown(&s.mean_dependency_distance, score),
                shown(&s.tree_depth, whole),
                shown(&s.subordinate_clauses, whole),
                shown(&s.center_embedding, whole),
            ]
        }

        fn run_nine(files: &[FileAnalysis], a: Aggregate) -> [MetricWorst<Shown, Tag>; 9] {
            nine(&run_passages(files, a), &run_sentences(files, a))
        }

        type Candidates = Vec<(Shown, Range<usize>)>;

        /// The candidates of the passage metrics in `file` (M6 P10), with their ranges.
        fn passage_candidates(file: &FileAnalysis) -> [Candidates; 4] {
            let all = passages(&file.sentences);
            let by = |pick: fn(&Readability) -> f64| -> Candidates {
                all.iter()
                    .filter_map(|p| {
                        Some((score(pick(&readability(p.counts)?)), p.source_range.clone()))
                    })
                    .collect()
            };
            let ratios = all
                .iter()
                .filter(|p| p.nominalizations.ratio().is_some())
                .map(|p| (ratio(p.nominalizations), p.source_range.clone()))
                .collect();
            [
                by(|r| r.flesch_reading_ease),
                by(|r| r.flesch_kincaid_grade),
                by(|r| r.gunning_fog),
                ratios,
            ]
        }

        /// The candidates of the sentence metrics in `file` (M6 P14), with their ranges.
        fn sentence_candidates(file: &FileAnalysis) -> [Candidates; 5] {
            let parsed: Vec<(&SentenceSyntax, &Range<usize>)> = file
                .sentences
                .iter()
                .filter_map(|s| Some((s.syntax.parsed()?, &s.source_range)))
                .collect();
            let by = |pick: fn(&SentenceSyntax) -> Option<Shown>| -> Candidates {
                parsed
                    .iter()
                    .filter_map(|&(x, r)| Some((pick(x)?, r.clone())))
                    .collect()
            };
            [
                file.sentences
                    .iter()
                    .map(|s| (whole(s.counts.words), s.source_range.clone()))
                    .collect(),
                by(|x| x.metrics.mdd().map(score)),
                by(|x| Some(whole(x.metrics.depth))),
                by(|x| Some(whole(x.metrics.clauses))),
                by(|x| {
                    x.metrics
                        .center_embeddings
                        .iter()
                        .map(|c| c.words_between)
                        .max()
                        .map(whole)
                }),
            ]
        }

        fn candidates_of(file: &FileAnalysis) -> Vec<Candidates> {
            let mut all = passage_candidates(file).to_vec();
            all.extend(sentence_candidates(file));
            all
        }

        /// The value and location of a found aggregate, `None` otherwise.
        fn found<L: Clone>(w: &MetricWorst<Shown, L>) -> Option<(Shown, Option<L>)> {
            match w {
                MetricWorst::Found { value, at } => Some((*value, at.clone())),
                MetricWorst::Absent(_) | MetricWorst::NoCandidate => None,
            }
        }

        /// P11 (second half) and P12: each run aggregate is the aggregate of the files'
        /// candidates pooled in file order, at the first pooled candidate with its value (none
        /// for a ratio or clause count of 0).
        fn pooled_law(files: &[FileAnalysis], a: Aggregate) -> Result<(), TestCaseError> {
            let got = run_nine(files, a);
            let per_file: Vec<Vec<Candidates>> = files.iter().map(candidates_of).collect();
            for (m, got) in got.iter().enumerate() {
                let pooled = per_file.iter().enumerate().flat_map(|(i, c)| {
                    c[m].iter().map(move |(v, r)| Worst {
                        value: v.rank,
                        unit: (*v, (i, r.clone())),
                    })
                });
                let picked = match a {
                    Aggregate::Worst => worst(harder(m), pooled),
                    Aggregate::P90 => p90(harder(m), pooled),
                };
                let expected =
                    picked.map(|w| (w.unit.0, located(m, &w.unit.0).then_some(w.unit.1)));
                prop_assert_eq!(found(got), expected, "{} under {:?}", NAMES[m], a);
            }
            Ok(())
        }

        /// P11 (first half): the run's worst is the fold of its files' worsts, each tagged with
        /// its file, the earlier file on a tie.
        fn fold_law(files: &[FileAnalysis]) -> Result<(), TestCaseError> {
            let got = run_nine(files, Aggregate::Worst);
            let per_file: Vec<[MetricWorst<Shown, Range<usize>>; 9]> = files
                .iter()
                .map(|f| {
                    nine(
                        &passage_worsts(f, Aggregate::Worst),
                        &sentence_worsts(f, Aggregate::Worst),
                    )
                })
                .collect();
            for (m, got) in got.iter().enumerate() {
                let folded = per_file.iter().enumerate().fold(None, |acc, (i, w)| {
                    let tagged = found(&w[m]).map(|(v, at)| Worst {
                        value: v.rank,
                        unit: (v, at.map(|r| (i, r))),
                    });
                    worse(harder(m), acc, tagged)
                });
                prop_assert_eq!(found(got), folded.map(|w| w.unit), "{}", NAMES[m]);
            }
            Ok(())
        }

        /// P13: M6's absences over the union of the files' sentences.
        fn run_absence_law(files: &[FileAnalysis], a: Aggregate) -> Result<(), TestCaseError> {
            let (p, s) = (run_passages(files, a), run_sentences(files, a));
            let all: Vec<&SentenceAnalysis> = files.iter().flat_map(|f| &f.sentences).collect();
            let parsed: Vec<&SentenceSyntax> =
                all.iter().filter_map(|x| x.syntax.parsed()).collect();
            let (none, none_parsed) = (all.is_empty(), parsed.is_empty());
            let no_sentences = MetricWorst::Absent(Absence::NoSentences);
            for score in [
                &p.flesch_reading_ease,
                &p.flesch_kincaid_grade,
                &p.gunning_fog,
            ] {
                prop_assert_eq!(score == &no_sentences, none);
            }
            prop_assert_eq!(
                p.nominalization_ratio == MetricWorst::Absent(Absence::NoWords),
                none
            );
            prop_assert_eq!(
                s.sentence_length == MetricWorst::Absent(Absence::NoSentences),
                none
            );
            let no_parse = Absence::NoParse;
            prop_assert_eq!(s.tree_depth == MetricWorst::Absent(no_parse), none_parsed);
            prop_assert_eq!(
                s.subordinate_clauses == MetricWorst::Absent(no_parse),
                none_parsed
            );
            prop_assert_eq!(
                s.mean_dependency_distance == MetricWorst::Absent(no_parse),
                none_parsed
            );
            prop_assert_eq!(
                s.center_embedding == MetricWorst::Absent(no_parse),
                none_parsed
            );
            let no_mdd = parsed.iter().all(|x| x.metrics.mdd().is_none());
            prop_assert_eq!(
                s.mean_dependency_distance == MetricWorst::Absent(Absence::NoContentDependency),
                !none_parsed && no_mdd
            );
            let no_embedding = parsed
                .iter()
                .all(|x| x.metrics.center_embeddings.is_empty());
            prop_assert_eq!(
                s.center_embedding == MetricWorst::NoCandidate,
                !none_parsed && no_embedding
            );
            Ok(())
        }

        /// P14: a run of one file has the file's aggregates, each tagged with file 0.
        fn one_file_law(file: &FileAnalysis, a: Aggregate) -> Result<(), TestCaseError> {
            let tag = |w: MetricWorst<Shown, Range<usize>>| match w {
                MetricWorst::Found { value, at } => MetricWorst::Found {
                    value,
                    at: at.map(|r| (0, r)),
                },
                MetricWorst::Absent(reason) => MetricWorst::Absent(reason),
                MetricWorst::NoCandidate => MetricWorst::NoCandidate,
            };
            let expected = nine(&passage_worsts(file, a), &sentence_worsts(file, a)).map(tag);
            prop_assert_eq!(run_nine(std::slice::from_ref(file), a), expected);
            Ok(())
        }

        fn aggregate() -> impl Strategy<Value = Aggregate> {
            prop_oneof![Just(Aggregate::Worst), Just(Aggregate::P90)]
        }

        proptest! {
            /// Given a run of 0..=4 synthetic files (the first sometimes repeated) and an aggregate
            /// When the run's aggregates are taken over the files' pooled units
            /// Then the worst is the fold of the files' worsts and the worst of the pooled
            /// candidates, the p90 the p90 of the pooled candidates, each at the first pooled
            /// unit with its value (P11, P12)
            #[test]
            fn a_runs_aggregate_is_the_aggregate_of_its_pooled_units(f in files(), a in aggregate()) {
                fold_law(&f)?;
                pooled_law(&f, a)?;
            }

            /// Given Markdown documents as a run of two
            /// When the run's passage and sentence aggregates are taken
            /// Then they are those of the pooled units (P11, P12)
            #[test]
            fn a_run_of_documents_pools_their_passages(
                d in markdown_document(),
                e in markdown_document(),
                a in aggregate(),
            ) {
                let f = [analyzed(&d), analyzed(&e)];
                fold_law(&f)?;
                pooled_law(&f, a)?;
            }

            /// Given a run of synthetic files and an aggregate
            /// When the run's aggregates are taken
            /// Then each is absent or without a candidate exactly for M6's reason over the union of
            /// the files' sentences (P13)
            #[test]
            fn a_runs_absences_are_those_of_its_union(f in files(), a in aggregate()) {
                run_absence_law(&f, a)?;
            }

            /// Given one synthetic file or one Markdown document and an aggregate
            /// When it is a run of its own
            /// Then the run's aggregates are the file's, located in file 0 (P14)
            #[test]
            fn a_run_of_one_file_is_that_file(
                file in any_file_analysis(),
                d in markdown_document(),
                a in aggregate(),
            ) {
                one_file_law(&file, a)?;
                one_file_law(&analyzed(&d), a)?;
            }
        }

        /// The file index and source text of a located run aggregate.
        fn text_in<T: Debug>(sources: &[&str], w: &MetricWorst<T, Tag>) -> (usize, String) {
            match w {
                MetricWorst::Found {
                    at: Some((i, r)), ..
                } => (*i, sources[*i][r.clone()].to_owned()),
                other => (usize::MAX, format!("not located: {other:?}")),
            }
        }

        fn value_of<T: Copy + Debug, L: Debug>(w: &MetricWorst<T, L>) -> T {
            match w {
                MetricWorst::Found { value, .. } => *value,
                other => panic!("not found: {other:?}"),
            }
        }

        /// Given `long.md` then `passages.md` as one run
        /// When its aggregates are taken
        /// Then under `Worst` sentence length is long.md's 30 (passages.md's 30 comes later), FKGL
        /// passages.md's 100-word passage, the ratio its coverage passage's 10 of 107 words; under
        /// `P90` sentence length is long.md's 30 again (rank 17 of 18) and the passage metrics
        /// are their worst (6 passages) (W6)
        #[test]
        fn the_run_of_two_fixtures_has_its_aggregates() {
            let sources = [
                include_str!("../tests/fixtures/long.md"),
                include_str!("../tests/fixtures/passages.md"),
            ];
            let files = sources.map(analyzed);
            for a in [Aggregate::Worst, Aggregate::P90] {
                let s = run_sentences(&files, a);
                assert_eq!(value_of(&s.sentence_length), 30, "{a:?}");
                let (i, text) = text_in(&sources, &s.sentence_length);
                assert!(
                    i == 0 && text.starts_with("This sentence keeps"),
                    "{a:?}: {i} {text}"
                );
            }
            let p = run_passages(&files, Aggregate::Worst);
            let (i, text) = text_in(&sources, &p.flesch_kincaid_grade);
            assert!(
                i == 1 && text.starts_with("The dog ran") && text.ends_with("Some days are long."),
                "{i} {text}"
            );
            assert_eq!(
                value_of(&p.nominalization_ratio),
                NominalizationCount {
                    nominalizations: 10,
                    words: 107
                }
            );
            let (i, text) = text_in(&sources, &p.nominalization_ratio);
            assert!(
                i == 1 && text.starts_with("The dog ran") && text.ends_with("quiet celebration."),
                "{i} {text}"
            );
            assert_eq!(run_passages(&files, Aggregate::P90), p);
        }

        /// A file of one unparsed sentence per length, each of that many words.
        fn file_of_lengths(lengths: Range<usize>) -> FileAnalysis {
            let sentences: Vec<SentenceAnalysis> = lengths
                .map(|words| {
                    let counts = SurfaceCounts {
                        words,
                        sentences: 1,
                        syllables: words,
                        complex_words: 0,
                    };
                    SentenceAnalysis {
                        source_range: 20 * words..20 * words + 10,
                        counts,
                        readability: readability(counts),
                        flags: Vec::new(),
                        syntax: Syntax::Unparsed,
                        nominalizations: NominalizationCount {
                            nominalizations: 0,
                            words,
                        },
                    }
                })
                .collect();
            let totals: SurfaceCounts = sentences.iter().map(|s| s.counts).sum();
            FileAnalysis {
                spans: 1,
                totals,
                readability: readability(totals),
                dependency_distance: None,
                nominalizations: sentences.iter().map(|s| s.nominalizations).sum(),
                passives: None,
                sentences,
            }
        }

        /// Given two files of sentence lengths 1..=6 and 7..=12
        /// When the run's p90 sentence length is taken
        /// Then it is 11 (rank 11 of the 12 pooled lengths), in the second file; the worse of the
        /// two files' own p90s would be 12 (W6)
        #[test]
        fn a_runs_p90_pools_the_files_sentences() {
            let files = [file_of_lengths(1..7), file_of_lengths(7..13)];
            let s = run_sentences(&files, Aggregate::P90);
            assert_eq!(
                s.sentence_length,
                MetricWorst::Found {
                    value: 11,
                    at: Some((1, 220..230))
                }
            );
            assert_eq!(
                value_of(&sentence_worsts(&files[1], Aggregate::P90).sentence_length),
                12
            );
        }
    }
}
