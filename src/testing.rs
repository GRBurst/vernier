//! Test support for the syntactic metrics (spec 001 M3a): hand-built parses in CoNLL-U and a
//! generator of well-formed dependency trees.

use std::ops::Range;

use proptest::prelude::*;
use proptest::sample::Index;
use proptest::test_runner::TestCaseError;

use crate::analysis::{
    Absence, FileAnalysis, Flag, SentenceAnalysis, SentenceSyntax, Syntax, Thresholds, analyze,
    syntactic_flags,
};
use crate::dependency::{Parse, Parser, Token};
use crate::nominalization::NominalizationCount;
use crate::passive::Passive;
use crate::position::{LineIndex, PositionError};
use crate::prose::SourceFormat;
use crate::readability::{Readability, SurfaceCounts, readability};
use crate::summary::{
    FileSummary, LocatedUnits, PassiveVoice, RunFile, Span, locate_units, summarize,
};
use crate::syntax::{CenterEmbedding, DependencyDistance, SyntacticMetrics};
use crate::worst::{Aggregate, Harder, MetricWorst, PassageWorsts, SentenceWorsts};

/// The tokens of a CoNLL-U sentence: every line starting with a digit, except multiword ranges
/// (`7-8`) and empty nodes (`8.1`), columns ID FORM LEMMA
/// UPOS … HEAD DEPREL (1, 2, 3, 4, 7, 8), separated by tabs or spaces (no form holds a space).
/// Panics on malformed input; test code only.
pub(crate) fn tokens_from_conllu(conllu: &str) -> Vec<Token> {
    conllu
        .lines()
        .map(str::trim_start)
        .filter(|line| line.starts_with(|c: char| c.is_ascii_digit()))
        .filter(|line| {
            let id = line.split_whitespace().next().unwrap_or_default();
            !id.contains(['-', '.'])
        })
        .map(|line| {
            let columns: Vec<&str> = line.split_whitespace().collect();
            Token {
                id: columns[0].parse().expect("an integer id"),
                form: columns[1].to_owned(),
                lemma: columns[2].to_owned(),
                upostag: columns[3].to_owned(),
                head: columns[6].parse().expect("an integer head"),
                deprel: columns[7].to_owned(),
            }
        })
        .collect()
}

/// The spec's M3a example sentence.
pub(crate) const EXAMPLE_TEXT: &str = "The proposal, which the executive committee rejected after extensive deliberation, caused significant delays.";

/// The spec's M3a example sentence parsed by UDPipe 2 (LINDAT REST service, model
/// `english-ewt-ud-2.17-251125`, fetched 2026-09-27); used as test data only.
pub(crate) const EXAMPLE_CONLLU: &str = "\
# generator = UDPipe 2, https://lindat.mff.cuni.cz/services/udpipe (fetched 2026-09-27)
# udpipe_model = english-ewt-ud-2.17-251125
# udpipe_model_licence = CC BY-NC-SA
# text = The proposal, which the executive committee rejected after extensive deliberation, caused significant delays.
1	The	the	DET	DT	Definite=Def|PronType=Art	2	det	_	_
2	proposal	proposal	NOUN	NN	Number=Sing	13	nsubj	_	SpaceAfter=No
3	,	,	PUNCT	,	_	8	punct	_	_
4	which	which	PRON	WDT	PronType=Rel	8	obj	_	_
5	the	the	DET	DT	Definite=Def|PronType=Art	7	det	_	_
6	executive	executive	ADJ	JJ	Degree=Pos	7	amod	_	_
7	committee	committee	NOUN	NN	Number=Sing	8	nsubj	_	_
8	rejected	reject	VERB	VBD	Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin	2	acl:relcl	_	_
9	after	after	ADP	IN	_	11	case	_	_
10	extensive	extensive	ADJ	JJ	Degree=Pos	11	amod	_	_
11	deliberation	deliberation	NOUN	NN	Number=Sing	8	obl	_	SpaceAfter=No
12	,	,	PUNCT	,	_	2	punct	_	_
13	caused	cause	VERB	VBD	Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin	0	root	_	_
14	significant	significant	ADJ	JJ	Degree=Pos	15	amod	_	_
15	delays	delay	NOUN	NNS	Number=Plur	13	obj	_	SpaceAfter=No
16	.	.	PUNCT	.	_	13	punct	_	SpaceAfter=No
";

/// The M4 nominalization witness sentence.
pub(crate) const NOMZ_TEXT: &str = "We commission a review of the committee's decisions because their implementation needs careful consideration.";

/// `NOMZ_TEXT` parsed by UDPipe 2 (LINDAT REST service, `tokenizer=presegmented&tagger&parser`,
/// model `english-ewt-ud-2.17-251125`, fetched 2026-09-27), with its `7-8` multiword line.
pub(crate) const NOMZ_CONLLU: &str = "\
# generator = UDPipe 2, https://lindat.mff.cuni.cz/services/udpipe
# udpipe_model = english-ewt-ud-2.17-251125
# udpipe_model_licence = CC BY-NC-SA
# text = We commission a review of the committee's decisions because their implementation needs careful consideration.
1	We	we	PRON	PRP	Case=Nom|Number=Plur|Person=1|PronType=Prs	2	nsubj	_	_
2	commission	commission	VERB	VBP	Mood=Ind|Number=Plur|Person=1|Tense=Pres|VerbForm=Fin	0	root	_	_
3	a	a	DET	DT	Definite=Ind|PronType=Art	4	det	_	_
4	review	review	NOUN	NN	Number=Sing	2	obj	_	_
5	of	of	ADP	IN	_	9	case	_	_
6	the	the	DET	DT	Definite=Def|PronType=Art	7	det	_	_
7-8	committee's	_	_	_	_	_	_	_	_
7	committee	committee	NOUN	NN	Number=Sing	9	nmod:poss	_	_
8	's	's	PART	POS	_	7	case	_	_
9	decisions	decision	NOUN	NNS	Number=Plur	4	nmod	_	_
10	because	because	SCONJ	IN	_	13	mark	_	_
11	their	their	PRON	PRP$	Case=Gen|Number=Plur|Person=3|Poss=Yes|PronType=Prs	12	nmod:poss	_	_
12	implementation	implementation	NOUN	NN	Number=Sing	13	nsubj	_	_
13	needs	need	VERB	VBZ	Mood=Ind|Number=Sing|Person=3|Tense=Pres|VerbForm=Fin	2	advcl	_	_
14	careful	careful	ADJ	JJ	Degree=Pos	15	amod	_	_
15	consideration	consideration	NOUN	NN	Number=Sing	13	obj	_	SpaceAfter=No
16	.	.	PUNCT	.	_	2	punct	_	SpaceAfter=No
";

/// The M4 passive witness sentence.
pub(crate) const PASSIVE_TEXT: &str =
    "The report was written by the committee after the proposal had been rejected.";

/// `PASSIVE_TEXT` parsed by UDPipe 2 (same service, model and date as `NOMZ_CONLLU`).
pub(crate) const PASSIVE_CONLLU: &str = "\
# generator = UDPipe 2, https://lindat.mff.cuni.cz/services/udpipe
# udpipe_model = english-ewt-ud-2.17-251125
# udpipe_model_licence = CC BY-NC-SA
# text = The report was written by the committee after the proposal had been rejected.
1	The	the	DET	DT	Definite=Def|PronType=Art	2	det	_	_
2	report	report	NOUN	NN	Number=Sing	4	nsubj:pass	_	_
3	was	be	AUX	VBD	Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin	4	aux:pass	_	_
4	written	write	VERB	VBN	Tense=Past|VerbForm=Part|Voice=Pass	0	root	_	_
5	by	by	ADP	IN	_	7	case	_	_
6	the	the	DET	DT	Definite=Def|PronType=Art	7	det	_	_
7	committee	committee	NOUN	NN	Number=Sing	4	obl:agent	_	_
8	after	after	SCONJ	IN	_	13	mark	_	_
9	the	the	DET	DT	Definite=Def|PronType=Art	10	det	_	_
10	proposal	proposal	NOUN	NN	Number=Sing	13	nsubj:pass	_	_
11	had	have	AUX	VBD	Mood=Ind|Number=Sing|Person=3|Tense=Past|VerbForm=Fin	13	aux	_	_
12	been	be	AUX	VBN	Tense=Past|VerbForm=Part	13	aux:pass	_	_
13	rejected	reject	VERB	VBN	Tense=Past|VerbForm=Part|Voice=Pass	4	advcl	_	SpaceAfter=No
14	.	.	PUNCT	.	_	4	punct	_	SpaceAfter=No
";

/// Finds every sentence too long for the model: 600 subword pieces, the tested model's maximum
/// 509 (spec 001 M3b).
pub(crate) struct EveryTooLong;

impl Parser for EveryTooLong {
    type Error = std::convert::Infallible;

    fn parse(&mut self, _sentence: &str) -> Result<Parse, Self::Error> {
        Ok(Parse::TooLong {
            pieces: 600,
            max: 509,
        })
    }
}

/// Parses every sentence without a content dependency: its whitespace-separated words as content
/// tokens (`INTJ`), each headed by a trailing `PUNCT` root, so every content token is a projected
/// root (a sentence of one word, like `Go.`, has one; `Yes no.` has two).
pub(crate) struct ProjectedRoots;

impl Parser for ProjectedRoots {
    type Error = std::convert::Infallible;

    fn parse(&mut self, sentence: &str) -> Result<Parse, Self::Error> {
        let words: Vec<&str> = sentence.split_whitespace().collect();
        let root = words.len() + 1;
        let token = |id: usize, form: &str, upostag: &str, head: usize, deprel: &str| Token {
            id,
            form: form.to_owned(),
            lemma: form.to_lowercase(),
            upostag: upostag.to_owned(),
            head,
            deprel: deprel.to_owned(),
        };
        let content = words
            .iter()
            .enumerate()
            .map(|(i, form)| token(i + 1, form, "INTJ", root, "discourse"));
        Ok(Parse::Tokens(
            content
                .chain(std::iter::once(token(root, ".", "PUNCT", 0, "root")))
                .collect(),
        ))
    }
}

const DEPRELS: [&str; 13] = [
    "nsubj",
    "nsubj:pass",
    "obj",
    "det",
    "obl",
    "advmod",
    "xcomp",
    "advcl",
    "acl",
    "acl:relcl",
    "ccomp",
    "csubj",
    "punct",
];

const FORMS: [&str; 7] = ["the", "proposal", "which", "caused", "42", "%", ","];

const CONTENT_UPOS: [&str; 6] = ["NOUN", "VERB", "PRON", "DET", "NUM", "SYM"];

/// One generated token's random choices: its parent's rank in the order, `PUNCT` or not, deprel,
/// form and content tag.
type Draw = (Index, bool, &'static str, &'static str, &'static str);

fn draw() -> impl Strategy<Value = Draw> {
    (
        any::<Index>(),
        prop::bool::weighted(1.0 / 3.0),
        prop::sample::select(DEPRELS.to_vec()),
        prop::sample::select(FORMS.to_vec()),
        prop::sample::select(CONTENT_UPOS.to_vec()),
    )
}

/// Well-formed trees of 1..=20 tokens: a random order `π` whose first token is the root and whose
/// k-th token is headed by a random earlier one (so every shape and non-projective orders occur);
/// each token is `PUNCT` with probability ⅓, internal and root nodes included.
pub(crate) fn well_formed_tree() -> impl Strategy<Value = Vec<Token>> {
    (1usize..=20)
        .prop_flat_map(|n| {
            (
                Just((1..=n).collect::<Vec<usize>>()).prop_shuffle(),
                prop::collection::vec(draw(), n),
            )
        })
        .prop_map(|(order, draws)| tree_from(&order, &draws))
}

fn tree_from(order: &[usize], draws: &[Draw]) -> Vec<Token> {
    let mut heads = vec![0; order.len()];
    for k in 1..order.len() {
        heads[order[k] - 1] = order[draws[k].0.index(k)];
    }
    heads
        .iter()
        .zip(draws)
        .enumerate()
        .map(|(i, (&head, &(_, is_punct, deprel, form, upos)))| Token {
            id: i + 1,
            form: form.to_owned(),
            lemma: form.to_owned(),
            upostag: if is_punct { "PUNCT" } else { upos }.to_owned(),
            head,
            deprel: if head == 0 { "root" } else { deprel }.to_owned(),
        })
        .collect()
}

/// A Markdown document: 0..=8 paragraphs, some `- ` list items and some hard-wrapped, of
/// 1..=4 sentences of 1..=30 words each, from a pool with non-ASCII words (`Café`, `漢字`) and
/// inline markup (`**bold**`); half the documents draw from a pool with nominalizations
/// (`implementation`, `deliberation`), half from one without.
pub(crate) fn markdown_document() -> impl Strategy<Value = String> {
    const PLAIN: [&str; 8] = [
        "the", "cat", "Café", "漢字", "**bold**", "ran", "quickly", "x2",
    ];
    const NOMINAL: [&str; 3] = ["implementation", "deliberation", "decisions"];
    any::<bool>().prop_flat_map(|with_nominalizations| {
        let mut pool = PLAIN.to_vec();
        if with_nominalizations {
            pool.extend(NOMINAL);
        }
        let opener = prop::sample::select(vec!["The", "We", "Café", "A"]);
        let sentence = (
            opener,
            prop::collection::vec(prop::sample::select(pool), 0..=29),
        )
            .prop_map(|(opener, rest)| format!("{}.", [vec![opener], rest].concat().join(" ")));
        let paragraph = (
            prop::collection::vec(sentence, 1..=4),
            any::<bool>(),
            any::<bool>(),
        )
            .prop_map(|(sentences, is_item, is_wrapped)| {
                let text = sentences.join(if is_wrapped { "\n" } else { " " });
                if is_item { format!("- {text}") } else { text }
            });
        prop::collection::vec(paragraph, 0..=8).prop_map(|paragraphs| paragraphs.join("\n\n"))
    })
}

/// Why a `FixtureParser` gave no parse: the sentence's text is not in its table.
#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[error("no parse for {0:?}")]
pub(crate) struct Unparsable(pub(crate) String);

/// Knows the parses of a fixed table of sentence texts and fails on any other text.
pub(crate) struct FixtureParser(pub(crate) Vec<(String, Vec<Token>)>);

impl Parser for FixtureParser {
    type Error = Unparsable;

    fn parse(&mut self, sentence: &str) -> Result<Parse, Unparsable> {
        self.0
            .iter()
            .find(|(text, _)| text == sentence)
            .map(|(_, tokens)| Parse::Tokens(tokens.clone()))
            .ok_or_else(|| Unparsable(sentence.to_owned()))
    }
}

/// How a generated file's sentences were parsed: no parser ran, every sentence too long for the
/// model, each sentence parsed or too long at random, or every sentence parsed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ParseMode {
    NoParser,
    AllTooLong,
    Mixed,
    AllParsed,
}

/// File-level switches, each forcing one syntactic metric to its extreme in every parsed
/// sentence of the file.
#[derive(Debug, Clone, Copy)]
struct Knobs {
    no_clauses: bool,
    flat: bool,
    no_content_dependency: bool,
    no_embedding: bool,
    zero_between: bool,
}

/// One parsed sentence's random syntax before the file's knobs apply.
#[derive(Debug, Clone)]
struct SyntaxDraw {
    dependencies: usize,
    extra_distance: usize,
    depth: usize,
    clauses: usize,
    words_between: Vec<usize>,
    passives: usize,
}

/// One sentence's random choices before the file's parse mode and knobs apply.
#[derive(Debug, Clone)]
struct SentenceDraw {
    gap: usize,
    length: usize,
    words: usize,
    extra_syllables: usize,
    complex_words: usize,
    nominalizations: usize,
    parsed_if_mixed: bool,
    syntax: SyntaxDraw,
}

fn knobs() -> impl Strategy<Value = Knobs> {
    let on = || prop::bool::weighted(0.3);
    (on(), on(), on(), on(), on()).prop_map(
        |(no_clauses, flat, no_content_dependency, no_embedding, zero_between)| Knobs {
            no_clauses,
            flat,
            no_content_dependency,
            no_embedding,
            zero_between,
        },
    )
}

fn syntax_draw() -> impl Strategy<Value = SyntaxDraw> {
    (
        prop_oneof![Just(0usize), 1usize..=8],
        0usize..=20,
        0usize..=6,
        0usize..=3,
        prop::collection::vec(0usize..=8, 0..=2),
        0usize..=2,
    )
        .prop_map(
            |(dependencies, extra_distance, depth, clauses, words_between, passives)| SyntaxDraw {
                dependencies,
                extra_distance,
                depth,
                clauses,
                words_between,
                passives,
            },
        )
}

fn sentence_draw() -> impl Strategy<Value = SentenceDraw> {
    (
        0usize..=3,
        1usize..=60,
        1usize..=40,
        0usize..=60,
        0usize..=40,
        prop_oneof![3 => Just(0usize), 1 => 0usize..=40],
        any::<bool>(),
        syntax_draw(),
    )
        .prop_map(
            |(
                gap,
                length,
                words,
                extra_syllables,
                complex_words,
                nominalizations,
                parsed_if_mixed,
                syntax,
            )| {
                SentenceDraw {
                    gap,
                    length,
                    words,
                    extra_syllables,
                    complex_words,
                    nominalizations,
                    parsed_if_mixed,
                    syntax,
                }
            },
        )
}

/// A synthetic analysis: 0..=12 sentences with increasing disjoint source ranges, 1..=40 words
/// and nominalizations ≤ words (often 0), and a parse mode for the file; a parsed sentence has
/// 0..=2 passive constructions and syntax under the file's knobs (every clause count 0, every
/// tree depth 0, no content dependency, no center-embedding, every center-embedding with 0 words
/// between; each on in about 30% of files). The file is consistent with its sentences: summed
/// counts and their scores, summed nominalizations, the parsed sentences' summed dependency
/// distance (`None` without a parser) and passives (`None` without a parsed sentence).
pub(crate) fn any_file_analysis() -> impl Strategy<Value = FileAnalysis> {
    let mode = prop::sample::select(vec![
        ParseMode::NoParser,
        ParseMode::AllTooLong,
        ParseMode::Mixed,
        ParseMode::AllParsed,
    ]);
    (
        mode,
        knobs(),
        prop::collection::vec(sentence_draw(), 0..=12),
    )
        .prop_map(|(mode, knobs, draws)| file_from(mode, knobs, &draws))
}

/// A run of 0..=4 files as `(path, source, analysis)`, paths `f0.md`, `f1.md`, …: in half the
/// runs synthetic analyses with `source_for`'s sources, in the other half Markdown documents
/// analyzed without a parser.
pub(crate) fn any_run() -> impl Strategy<Value = Vec<(String, String, FileAnalysis)>> {
    const THRESHOLDS: Thresholds = Thresholds {
        max_sentence_len: 25,
        max_mdd: 3.0,
        max_tree_depth: 5,
        max_clauses: 2,
    };
    let synthetic = any_file_analysis().prop_map(|f| (source_for(&f), f));
    let document = markdown_document().prop_map(|d| {
        let f = analyze(&d, SourceFormat::Markdown, &THRESHOLDS);
        (d, f)
    });
    prop_oneof![
        prop::collection::vec(synthetic, 0..=4),
        prop::collection::vec(document, 0..=4),
    ]
    .prop_map(|files| {
        files
            .into_iter()
            .enumerate()
            .map(|(i, (source, f))| (format!("f{i}.md"), source, f))
            .collect()
    })
}

/// A run as `any_run` draws it: `(path, source, analysis)` per file.
pub(crate) type Run = Vec<(String, String, FileAnalysis)>;

/// Each file's summary under `a` and its located units.
pub(crate) fn measured_run(
    run: &Run,
    a: Aggregate,
) -> Result<Vec<(FileSummary, LocatedUnits)>, TestCaseError> {
    let fail = |e: PositionError| TestCaseError::fail(e.to_string());
    run.iter()
        .map(|(_, source, f)| {
            Ok((
                summarize(source, SourceFormat::Markdown, f, a).map_err(fail)?,
                locate_units(source, f).map_err(fail)?,
            ))
        })
        .collect()
}

/// The run's files with their summaries and located units, in the order given.
pub(crate) fn run_files<'a>(
    run: &'a Run,
    measured: &'a [(FileSummary, LocatedUnits)],
) -> Vec<RunFile<'a>> {
    run.iter()
        .zip(measured)
        .map(|((path, _, analysis), (summary, units))| RunFile {
            path,
            analysis,
            summary,
            units,
        })
        .collect()
}

/// A source for a synthetic analysis: `a` up to its last sentence's end, so every offset of its
/// ranges is a character boundary on line 1.
pub(crate) fn source_for(file: &FileAnalysis) -> String {
    "a".repeat(file.sentences.last().map_or(0, |s| s.source_range.end))
}

fn file_from(mode: ParseMode, knobs: Knobs, draws: &[SentenceDraw]) -> FileAnalysis {
    let mut end = 0;
    let sentences: Vec<SentenceAnalysis> = draws
        .iter()
        .map(|draw| {
            let start = end + draw.gap;
            end = start + draw.length;
            sentence_from(start..end, draw, syntax_of(mode, knobs, draw, start))
        })
        .collect();
    let totals: SurfaceCounts = sentences.iter().map(|s| s.counts).sum();
    let parsed: Vec<&SentenceSyntax> = sentences.iter().filter_map(|s| s.syntax.parsed()).collect();
    let dependency_distance =
        (mode != ParseMode::NoParser).then(|| parsed.iter().map(|s| s.metrics.distance).sum());
    let passives = (!parsed.is_empty()).then(|| parsed.iter().map(|s| s.passives.len()).sum());
    FileAnalysis {
        spans: usize::from(!sentences.is_empty()),
        totals,
        readability: readability(totals),
        dependency_distance,
        nominalizations: sentences.iter().map(|s| s.nominalizations).sum(),
        passives,
        sentences,
    }
}

fn sentence_from(
    source_range: Range<usize>,
    draw: &SentenceDraw,
    syntax: Syntax,
) -> SentenceAnalysis {
    let counts = SurfaceCounts {
        words: draw.words,
        sentences: 1,
        syllables: draw.words + draw.extra_syllables,
        complex_words: draw.complex_words.min(draw.words),
    };
    SentenceAnalysis {
        source_range,
        counts,
        readability: readability(counts),
        flags: Vec::new(),
        syntax,
        nominalizations: NominalizationCount {
            nominalizations: draw.nominalizations.min(draw.words),
            words: draw.words,
        },
    }
}

fn syntax_of(mode: ParseMode, knobs: Knobs, draw: &SentenceDraw, start: usize) -> Syntax {
    let too_long = Syntax::TooLong {
        pieces: 600,
        max: 509,
    };
    match mode {
        ParseMode::NoParser => Syntax::Unparsed,
        ParseMode::AllTooLong => too_long,
        ParseMode::Mixed if !draw.parsed_if_mixed => too_long,
        ParseMode::Mixed | ParseMode::AllParsed => {
            Syntax::Parsed(parsed_syntax(knobs, &draw.syntax, start))
        }
    }
}

fn parsed_syntax(knobs: Knobs, draw: &SyntaxDraw, start: usize) -> SentenceSyntax {
    let dependencies = if knobs.no_content_dependency {
        0
    } else {
        draw.dependencies
    };
    let total = if dependencies == 0 {
        0
    } else {
        dependencies + draw.extra_distance
    };
    let embedding = |&words_between: &usize| CenterEmbedding {
        subject: "proposal".to_owned(),
        verb: "caused".to_owned(),
        words_between: if knobs.zero_between { 0 } else { words_between },
    };
    SentenceSyntax {
        metrics: SyntacticMetrics {
            distance: DependencyDistance {
                total,
                dependencies,
            },
            depth: if knobs.flat { 0 } else { draw.depth },
            clauses: if knobs.no_clauses { 0 } else { draw.clauses },
            center_embeddings: if knobs.no_embedding {
                Vec::new()
            } else {
                draw.words_between.iter().map(embedding).collect()
            },
        },
        flags: Vec::new(),
        passives: (0..draw.passives)
            .map(|i| Passive {
                verb: "written".to_owned(),
                source_offset: start + i,
            })
            .collect(),
    }
}

fn any_absence() -> impl Strategy<Value = Absence> {
    prop::sample::select(vec![
        Absence::NoParse,
        Absence::TooLongForTheModel,
        Absence::NoContentDependency,
        Absence::NoSentences,
        Absence::NoWords,
    ])
}

/// A span between two character boundaries of a generated source (multi-byte characters and
/// line feeds included), its positions taken through `LineIndex`.
fn any_span() -> impl Strategy<Value = Span> {
    let source = prop::collection::vec(
        prop::sample::select(vec!["a", "é", "漢", " ", "\n"]),
        0..=40,
    )
    .prop_map(|chars| chars.concat());
    (source, any::<Index>(), any::<Index>()).prop_filter_map(
        "positions of the source",
        |(source, a, b)| {
            let bounds: Vec<usize> = source
                .char_indices()
                .map(|(i, _)| i)
                .chain(std::iter::once(source.len()))
                .collect();
            let (x, y) = (a.index(bounds.len()), b.index(bounds.len()));
            let index = LineIndex::new(&source);
            Some(Span {
                start: index.position(bounds[x.min(y)]).ok()?,
                end: index.position(bounds[x.max(y)]).ok()?,
            })
        },
    )
}

/// A worst value of every variant: absent with any reason, no candidate, or found with a value
/// from `value`, located or not.
fn any_worst<T: Clone + std::fmt::Debug + 'static>(
    value: impl Strategy<Value = T> + 'static,
) -> impl Strategy<Value = MetricWorst<T, Span>> {
    prop_oneof![
        1 => any_absence().prop_map(MetricWorst::Absent),
        1 => Just(MetricWorst::NoCandidate),
        3 => (value, prop::option::of(any_span())).prop_map(|(value, at)| MetricWorst::Found { value, at }),
    ]
}

fn any_passage_worsts() -> impl Strategy<Value = PassageWorsts<Span>> {
    let ratio = (1usize..=200, 0usize..=200).prop_map(|(words, n)| NominalizationCount {
        nominalizations: n.min(words),
        words,
    });
    (
        any_worst(-50.0..10.0f64),
        any_worst(10.0..40.0f64),
        any_worst(40.0..70.0f64),
        any_worst(ratio),
    )
        .prop_map(|(fre, fkgl, fog, ratio)| PassageWorsts {
            flesch_reading_ease: fre,
            flesch_kincaid_grade: fkgl,
            gunning_fog: fog,
            nominalization_ratio: ratio,
        })
}

fn any_sentence_worsts() -> impl Strategy<Value = SentenceWorsts<Span>> {
    (
        any_worst(1usize..=99),
        any_worst(0.0..10.0f64),
        any_worst(100usize..=199),
        any_worst(prop_oneof![Just(0usize), 200usize..=299]),
        any_worst(prop_oneof![Just(0usize), 300usize..=399]),
    )
        .prop_map(|(length, mdd, depth, clauses, embedding)| SentenceWorsts {
            sentence_length: length,
            mean_dependency_distance: mdd,
            tree_depth: depth,
            subordinate_clauses: clauses,
            center_embedding: embedding,
        })
}

fn any_readability() -> impl Strategy<Value = Readability> {
    (-50.0..120.0f64, 0.0..30.0f64, 0.0..30.0f64, 1.0..60.0f64).prop_map(
        |(flesch_reading_ease, flesch_kincaid_grade, gunning_fog, average_sentence_length)| {
            Readability {
                flesch_reading_ease,
                flesch_kincaid_grade,
                gunning_fog,
                average_sentence_length,
            }
        },
    )
}

/// Two different passive counts: the constructions exceed the sentences holding one.
fn any_passive_voice() -> impl Strategy<Value = PassiveVoice> {
    (0usize..=30, 1usize..=10).prop_map(|(sentences_with_passive, more)| PassiveVoice {
        passives: sentences_with_passive + more,
        sentences_with_passive,
    })
}

/// A summary with independent random fields: counts, scores (or none), nominalizations, the
/// mean dependency distance (or each absence), passive voice (or none) and parsed sentences, and
/// either aggregate, and every worst value from all its variants, each metric's found values from
/// its own range so that two metrics' cells never coincide by accident.
pub(crate) fn any_file_summary() -> impl Strategy<Value = FileSummary> {
    let counts = (0usize..=500, 0usize..=40, 0usize..=900, 0usize..=100).prop_map(
        |(words, sentences, syllables, complex_words)| SurfaceCounts {
            words,
            sentences,
            syllables,
            complex_words,
        },
    );
    let nominalizations = (0usize..=500, 0usize..=60).prop_map(|(words, n)| NominalizationCount {
        nominalizations: n.min(words),
        words,
    });
    let mdd = prop_oneof![(0.0..10.0f64).prop_map(Ok), any_absence().prop_map(Err)];
    let surface = (
        0usize..=20,
        0usize..=500,
        counts,
        prop::option::of(any_readability()),
    );
    let parse = (
        nominalizations,
        mdd,
        prop::option::of(any_passive_voice()),
        0usize..=50,
    );
    let aggregate = prop::sample::select(vec![Aggregate::Worst, Aggregate::P90]);
    let worsts = (aggregate, any_passage_worsts(), any_sentence_worsts());
    (surface, parse, worsts).prop_map(
        |(
            (spans, words, counts, readability),
            (nominalizations, mean_dependency_distance, passive_voice, parsed_sentences),
            (aggregate, worst_passages, worst_sentences),
        )| FileSummary {
            spans,
            words,
            counts,
            readability,
            nominalizations,
            mean_dependency_distance,
            passive_voice,
            parsed_sentences,
            aggregate,
            worst_passages,
            worst_sentences,
        },
    )
}

/// A metric value as the run laws compare it (delta 001 M7): its rank (the value; a ratio's
/// ratio) and, for the ratio, the count shown.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Shown {
    pub(crate) rank: f64,
    pub(crate) count: Option<NominalizationCount>,
}

pub(crate) fn score(rank: f64) -> Shown {
    Shown { rank, count: None }
}

pub(crate) fn whole(value: usize) -> Shown {
    score(value as f64)
}

pub(crate) fn ratio(count: NominalizationCount) -> Shown {
    Shown {
        rank: count.ratio().unwrap_or(f64::NAN),
        count: Some(count),
    }
}

fn shown<T: Copy, L: Clone>(w: &MetricWorst<T, L>, f: fn(T) -> Shown) -> MetricWorst<Shown, L> {
    match w {
        MetricWorst::Absent(reason) => MetricWorst::Absent(*reason),
        MetricWorst::NoCandidate => MetricWorst::NoCandidate,
        MetricWorst::Found { value, at } => MetricWorst::Found {
            value: f(*value),
            at: at.clone(),
        },
    }
}

/// The names of the nine passage and sentence metrics, in `nine`'s order.
pub(crate) const METRIC_NAMES: [&str; 9] = [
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

/// The direction of metric `m` of `nine`: only Flesch Reading Ease is harder lower.
pub(crate) fn harder_of(m: usize) -> Harder {
    if m == 0 {
        Harder::Lower
    } else {
        Harder::Higher
    }
}

/// The nine metrics of a file's or a run's worsts, in `METRIC_NAMES`' order.
pub(crate) fn nine<L: Clone>(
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

/// The value and location of a found aggregate, `None` otherwise.
pub(crate) fn found<L: Clone>(w: &MetricWorst<Shown, L>) -> Option<(Shown, Option<L>)> {
    match w {
        MetricWorst::Found { value, at } => Some((*value, at.clone())),
        MetricWorst::Absent(_) | MetricWorst::NoCandidate => None,
    }
}

/// Thresholds that cut through the generated files' values.
pub(crate) fn any_thresholds() -> impl Strategy<Value = Thresholds> {
    (
        0usize..=40,
        prop::sample::select(vec![0.5, 1.25, 2.5, 3.0, 6.0]),
        0usize..=6,
        0usize..=3,
    )
        .prop_map(
            |(max_sentence_len, max_mdd, max_tree_depth, max_clauses)| Thresholds {
                max_sentence_len,
                max_mdd,
                max_tree_depth,
                max_clauses,
            },
        )
}

/// `f` with every sentence's flags and its parse's flags recomputed from `t`.
pub(crate) fn with_flags(mut f: FileAnalysis, t: &Thresholds) -> FileAnalysis {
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
