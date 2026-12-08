//! Worst values (delta 001 M6): the hardest-to-read candidate of a metric, the first on a tie.
//! The fold is a monoid over `Option<Worst>`, `None` its identity, so a file's worst is the fold
//! of its units and a run's worst the fold of its files' worsts.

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
}
