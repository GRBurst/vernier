//! Passages (delta 001 M6): runs of consecutive sentences of about 100 words, the unit of a file's
//! worst Flesch Reading Ease, Flesch-Kincaid Grade, Gunning Fog and nominalization ratio.

use std::ops::Range;

use crate::analysis::SentenceAnalysis;
use crate::nominalization::NominalizationCount;
use crate::readability::SurfaceCounts;

/// The words a passage holds at least, unless the file holds fewer.
pub const PASSAGE_WORDS: usize = 100;

/// The passages of sentences with these word counts, as ranges of sentence indices, in passage
/// order: from each sentence whose suffix holds at least 100 words, the shortest run holding at
/// least 100; then, when none of these ends with the last sentence, the coverage passage.
pub fn passage_bounds(words: &[usize]) -> Vec<Range<usize>> {
    let n = words.len();
    if words.iter().sum::<usize>() < PASSAGE_WORDS {
        return if n == 0 {
            Vec::new()
        } else {
            std::iter::once(0..n).collect()
        };
    }
    with_coverage(sliding(words), n)
}

/// From each start whose suffix holds at least 100 words, the shortest run holding at least 100;
/// the end never moves back, so `held` is always the sum of `words[start..end]`.
fn sliding(words: &[usize]) -> Vec<Range<usize>> {
    let mut found = Vec::new();
    let (mut end, mut held) = (0, 0);
    for (start, &first) in words.iter().enumerate() {
        while held < PASSAGE_WORDS && end < words.len() {
            held += words[end];
            end += 1;
        }
        if held < PASSAGE_WORDS {
            break; // no later start reaches 100 either
        }
        found.push(start..end);
        held -= first;
    }
    found
}

/// `found` and, when its last passage stops before the last of `n` sentences, the coverage
/// passage: from that passage's start to the end.
fn with_coverage(found: Vec<Range<usize>>, n: usize) -> Vec<Range<usize>> {
    let coverage = found
        .last()
        .filter(|last| last.end < n)
        .map(|last| last.start..n);
    found.into_iter().chain(coverage).collect()
}

/// One passage: the source range from its first sentence's first character to just past its
/// last sentence's last character, and its sentences' summed counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passage {
    pub source_range: Range<usize>,
    pub counts: SurfaceCounts,
    pub nominalizations: NominalizationCount,
}

/// The passages of a file's sentences, in passage order.
pub fn passages(sentences: &[SentenceAnalysis]) -> Vec<Passage> {
    let words: Vec<usize> = sentences.iter().map(|s| s.counts.words).collect();
    passage_bounds(&words)
        .into_iter()
        .filter_map(|r| passage(sentences.get(r)?))
        .collect()
}

/// The passage of these consecutive sentences, `None` without a sentence.
fn passage(sentences: &[SentenceAnalysis]) -> Option<Passage> {
    let (first, last) = (sentences.first()?, sentences.last()?);
    Some(Passage {
        source_range: first.source_range.start..last.source_range.end,
        counts: sentences.iter().map(|s| s.counts).sum(),
        nominalizations: sentences.iter().map(|s| s.nominalizations).sum(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Sentence word counts: sums of exactly 100, files under 100 words and trailing short
    /// sentences all occur.
    fn word_counts() -> impl Strategy<Value = Vec<usize>> {
        let count = prop_oneof![1usize..=60, Just(25), Just(50), Just(100)];
        prop::collection::vec(count, 0..=30)
    }

    /// Word counts holding fewer than 100 words: the longest prefix of `word_counts` that does.
    fn short_word_counts() -> impl Strategy<Value = Vec<usize>> {
        word_counts().prop_map(|w| {
            let mut held = 0;
            w.into_iter()
                .take_while(|&words| {
                    held += words;
                    held < PASSAGE_WORDS
                })
                .collect()
        })
    }

    /// A list of one passage.
    fn only(passage: Range<usize>) -> Vec<Range<usize>> {
        vec![passage]
    }

    fn sum(words: &[usize], range: Range<usize>) -> usize {
        words[range].iter().sum()
    }

    /// The sliding passages of `bounds`: all but the coverage passage, which is the last one
    /// exactly when it starts where the one before it starts (sliding starts are distinct).
    fn sliding_part(bounds: &[Range<usize>]) -> &[Range<usize>] {
        match bounds {
            [.., before, last] if before.start == last.start => &bounds[..bounds.len() - 1],
            _ => bounds,
        }
    }

    /// The coverage passage of `bounds`, if it has one.
    fn coverage_part(bounds: &[Range<usize>]) -> Option<&Range<usize>> {
        bounds.get(sliding_part(bounds).len())
    }

    proptest! {
        /// Given sentence word counts holding at least 100 words
        /// When their passages are made
        /// Then the sliding passages start exactly at the sentences whose suffix holds at least
        /// 100 words, each once, and each holds at least 100 words and fewer without its last
        /// sentence (P1)
        #[test]
        fn sliding_passages_start_where_100_words_remain(w in word_counts()) {
            prop_assume!(w.iter().sum::<usize>() >= PASSAGE_WORDS);
            let bounds = passage_bounds(&w);
            let starts: Vec<usize> = sliding_part(&bounds).iter().map(|r| r.start).collect();
            let expected: Vec<usize> = (0..w.len()).filter(|&i| sum(&w, i..w.len()) >= PASSAGE_WORDS).collect();
            prop_assert_eq!(starts, expected, "{:?}", bounds);
            for r in sliding_part(&bounds) {
                prop_assert!(sum(&w, r.clone()) >= PASSAGE_WORDS, "{:?}", r);
                prop_assert!(sum(&w, r.start..r.end - 1) < PASSAGE_WORDS, "{:?}", r);
            }
        }

        /// Given sentence word counts
        /// When their passages are made
        /// Then there is a coverage passage exactly when the counts hold at least 100 words and
        /// no sliding passage ends with the last sentence; it ends with the last sentence and
        /// holds at least 100 words, fewer without its first sentence (P2)
        #[test]
        fn a_coverage_passage_ends_with_the_last_sentence_when_none_does(w in word_counts()) {
            let n = w.len();
            let bounds = passage_bounds(&w);
            let needed = w.iter().sum::<usize>() >= PASSAGE_WORDS
                && !sliding_part(&bounds).iter().any(|r| r.end == n);
            let coverage = coverage_part(&bounds);
            prop_assert_eq!(coverage.is_some(), needed, "{:?}", bounds);
            if let Some(r) = coverage {
                prop_assert_eq!(r.end, n);
                prop_assert!(sum(&w, r.clone()) >= PASSAGE_WORDS, "{:?}", r);
                prop_assert!(sum(&w, r.start + 1..n) < PASSAGE_WORDS, "{:?}", r);
            }
        }

        /// Given sentence word counts
        /// When their passages are made
        /// Then every sentence lies in at least one passage (P3)
        #[test]
        fn every_sentence_lies_in_a_passage(w in word_counts()) {
            let bounds = passage_bounds(&w);
            for i in 0..w.len() {
                prop_assert!(bounds.iter().any(|r| r.contains(&i)), "{} in none of {:?}", i, bounds);
            }
        }

        /// Given sentence word counts holding fewer than 100 words
        /// When their passages are made
        /// Then there is none without a sentence, and otherwise one, all the sentences (P4)
        #[test]
        fn a_file_under_100_words_is_one_passage(w in short_word_counts()) {
            let expected = if w.is_empty() { Vec::new() } else { only(0..w.len()) };
            prop_assert_eq!(passage_bounds(&w), expected);
        }

        /// Given sentence word counts
        /// When their passages are made
        /// Then they are strictly increasing by first, then last sentence (P5)
        #[test]
        fn passages_are_ordered_by_first_then_last_sentence(w in word_counts()) {
            let bounds = passage_bounds(&w);
            for pair in bounds.windows(2) {
                prop_assert!((pair[0].start, pair[0].end) < (pair[1].start, pair[1].end), "{:?}", bounds);
            }
        }
    }

    proptest! {
        /// Given a Markdown document and its analysis
        /// When the passages of its sentences are made
        /// Then there is one passage per range of `passage_bounds` over the sentences' words,
        /// holding the summed counts and nominalizations of its sentences, from its first
        /// sentence's start to its last sentence's end (P6)
        #[test]
        fn passages_sum_their_sentences(d in crate::testing::markdown_document()) {
            let t = crate::analysis::Thresholds { max_sentence_len: 25, max_mdd: 3.0, max_tree_depth: 5, max_clauses: 2 };
            let file = crate::analysis::analyze(&d, crate::prose::SourceFormat::Markdown, &t);
            let words: Vec<usize> = file.sentences.iter().map(|s| s.counts.words).collect();
            let bounds = passage_bounds(&words);
            let made = passages(&file.sentences);
            prop_assert_eq!(made.len(), bounds.len());
            for (passage, r) in made.iter().zip(bounds) {
                let sentences = &file.sentences[r];
                prop_assert_eq!(&passage.counts, &sentences.iter().map(|s| s.counts).sum::<SurfaceCounts>());
                prop_assert_eq!(&passage.nominalizations, &sentences.iter().map(|s| s.nominalizations).sum::<NominalizationCount>());
                let (first, last) = (&sentences[0], &sentences[sentences.len() - 1]);
                prop_assert_eq!(&passage.source_range, &(first.source_range.start..last.source_range.end));
            }
        }
    }

    /// Given passages.md's sentence word counts and five small cases
    /// When their passages are made
    /// Then they are the delta's passages: four sliding ones and the coverage passage from
    /// sentence 3 for passages.md, and a coverage passage only where no sliding one ends last (W1)
    #[test]
    fn witnesses_of_passage_bounds() {
        let cases: [(&[usize], Vec<Range<usize>>); 7] = [
            (
                &[6, 5, 9, 11, 6, 8, 8, 6, 9, 6, 6, 6, 30, 4, 7],
                vec![0..13, 1..13, 2..13, 3..14, 3..15],
            ),
            (&[100, 1], vec![0..1, 0..2]),
            (&[100, 100, 1], vec![0..1, 1..2, 1..3]),
            (&[50, 50, 1], vec![0..2, 0..3]),
            (&[50, 50], only(0..2)),
            (&[99], only(0..1)),
            (&[], vec![]),
        ];
        for (words, expected) in cases {
            assert_eq!(passage_bounds(words), expected, "{words:?}");
        }
    }
}
