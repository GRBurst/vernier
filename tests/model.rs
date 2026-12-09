//! End-to-end checks of `vernier` with a real parser (spec 001 M3b criteria 3 and 4). They run
//! only with `VERNIER_TEST_MODEL` set to a model directory (and ONNX Runtime found through
//! `ORT_DYLIB_PATH` or the loader); otherwise each prints why it is skipped.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

/// The model directory of `VERNIER_TEST_MODEL`, or `None` after printing why the test is skipped.
// why: a test helper that says why its test is skipped; allow-print-in-tests covers only
// `#[test]` items (audit 003).
#[allow(clippy::print_stdout)]
fn model() -> Option<OsString> {
    let model = std::env::var_os("VERNIER_TEST_MODEL");
    if model.is_none() {
        println!("skipped: VERNIER_TEST_MODEL is not set");
    }
    model
}

/// Runs `vernier` with `--model-path model` on `sample.md`.
fn vernier(args: &[&str], model: &OsString) -> Output {
    vernier_on(args, model, "sample.md")
}

/// Runs `vernier` with `--model-path model` on the fixture `name`.
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn vernier_on(args: &[&str], model: &OsString, name: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vernier"))
        .args(args)
        .arg("--model-path")
        .arg(model)
        .arg(fixture(name))
        .output()
        .unwrap()
}

/// The `worst` and `at` cells of the table row of `name` in `stdout`, if the row is there: a
/// row's cells hold no two spaces in a row, so two spaces part them.
fn worst_and_at<'a>(stdout: &'a str, name: &str) -> Option<[&'a str; 2]> {
    stdout.lines().find_map(|line| {
        let mut parts = line
            .split("  ")
            .map(str::trim)
            .filter(|cell| !cell.is_empty());
        (parts.next() == Some(name)).then_some(())?;
        Some([parts.next()?, parts.next()?])
    })
}

/// The worst syntax of the M3a example sentence: the table's label, the JSON key and the value.
const EXAMPLE_SYNTAX: [(&str, &str, u64); 3] = [
    ("tree depth", "tree_depth", 4),
    ("subordinate clauses", "subordinate_clauses", 1),
    ("center-embedding", "center_embedding", 8),
];

/// Given `example.md`, whose only line is the M3a example sentence, and the model
/// When `vernier analyze` runs on it in JSON and in text
/// Then its worst tree depth is 4, worst subordinate clauses 1 and worst center-embedding 8,
/// each at line 1, column 1 (`1:1` in the table) (M6 criterion 11)
#[test]
fn the_examples_worst_syntax_is_at_its_first_character() {
    let Some(model) = model() else { return };
    let json = vernier_on(&["analyze", "--format", "json"], &model, "example.md");
    let json = String::from_utf8_lossy(&json.stdout);
    let document: serde_json::Value = serde_json::from_str(&json).unwrap_or_default();
    let text = vernier_on(&["analyze"], &model, "example.md");
    let text = String::from_utf8_lossy(&text.stdout);
    for (label, key, worst) in EXAMPLE_SYNTAX {
        let expected = serde_json::json!({"worst": worst, "line": 1, "column": 1});
        assert_eq!(document["files"][0]["metrics"][key], expected, "{json}");
        let cells = Some([worst.to_string(), "1:1".to_owned()]);
        let found = worst_and_at(&text, label).map(|c| c.map(str::to_owned));
        assert_eq!(found, cells, "{text}");
    }
}

/// Given the spec's example sentence at line 7 of `sample.md`, and the model
/// When `vernier check --format compact` runs on it
/// Then it flags the example's center-embedding — subject `proposal` 8 words from verb
/// `caused` — at `:7:1:` and exits 1 (M3b criterion 4)
#[test]
fn check_reports_the_examples_center_embedding() {
    let Some(model) = model() else { return };
    let out = vernier(&["check", "--format", "compact"], &model);
    let (stdout, stderr) = (
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
    assert_eq!(out.status.code(), Some(1), "{stdout}{stderr}");
    let expected =
        "CenterEmbedding: subject \"proposal\" separated from verb \"caused\" by 8 words";
    assert!(
        stdout
            .lines()
            .any(|line| line.contains(":7:1:") && line.contains(expected)),
        "{stdout}{stderr}"
    );
}

/// Spec 001's intro example (delta 001, MODIFIED): `check`'s stdout between the command and
/// `$ echo $?`, verbatim.
const INTRO_EXAMPLE: &str = r#"warning[CognitiveOverload]: Sentence exceeds human working-memory capacity
  --> docs/architecture.md:42:1
   |
42 | The proposal, which the executive committee rejected after extensive deliberation, caused significant delays.
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = metrics:
     - words: 13 (max 25)
     - mean dependency distance: 2.67 (max 3.00)
     - tree depth: 4 edges (max 5)
     - subordinate clauses: 1 (max 2)
     - center-embedding: subject "proposal" separated from verb "caused" by 8 words (CenterEmbedding)
   = help: Move the clause between the subject and its verb after the verb, or make it a sentence of its own.

docs/architecture.md: worst center-embedding 8 at 42:1

"#;

/// Given a file `docs/architecture.md` whose line 42 is the M3a example sentence, and the model
/// When `vernier check --model-path <model> docs/architecture.md` runs from that file's root
/// Then it exits 1 and its stdout is the spec's intro example byte for byte: the diagnostic, an
/// empty line, the file line and an empty line (delta 001 M7, Implementation Details)
#[test]
fn the_spec_intro_example_is_vernier_s_output() {
    let Some(model) = model() else { return };
    let model = std::path::absolute(Path::new(&model)).unwrap();
    let root = Path::new(env!("CARGO_TARGET_TMPDIR")).join("intro");
    std::fs::create_dir_all(root.join("docs")).unwrap();
    let source = format!("{}{}", "\n".repeat(41), include_str!("fixtures/example.md"));
    std::fs::write(root.join("docs/architecture.md"), source).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_vernier"))
        .current_dir(&root)
        .args(["check", "--model-path"])
        .arg(&model)
        .arg("docs/architecture.md")
        .output()
        .unwrap();
    let (stdout, stderr) = (
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr),
    );
    assert_eq!(out.status.code(), Some(1), "{stdout}{stderr}");
    assert_eq!(stdout, INTRO_EXAMPLE);
}

/// Given `sample.md` and the model
/// When `vernier analyze --format json` runs on it
/// Then the file's mean dependency distance, its worst and whole-file value, and passive count
/// are numbers, not `null` (M3b criterion 3, in M6 criterion 7's shape)
#[test]
fn analyze_json_fills_the_parse_metrics() {
    let Some(model) = model() else { return };
    let out = vernier(&["analyze", "--format", "json"], &model);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let document: serde_json::Value = serde_json::from_str(&stdout).unwrap_or_default();
    let metrics = &document["files"][0]["metrics"];
    let mdd = &metrics["mean_dependency_distance"];
    assert!(mdd["whole_file"].is_number(), "{stdout}");
    assert!(mdd["worst"].is_number(), "{stdout}");
    assert!(metrics["passives"].is_u64(), "{stdout}");
}

/// A copy of the model in `model` under `CARGO_TARGET_TMPDIR` whose `config.json` keeps only
/// four labels, so it no longer matches the graph's `logits`; the other files are linked.
// why: a test helper; clippy's allow-unwrap-in-tests covers only `#[test]` items (audit 003).
#[allow(clippy::unwrap_used)]
fn with_four_labels(model: &Path) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("model-four-labels");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("onnx")).unwrap();
    let config = std::fs::read_to_string(model.join("config.json")).unwrap();
    let mut config: serde_json::Value = serde_json::from_str(&config).unwrap();
    config["id2label"] = serde_json::json!(
        {"0": "-|_|dep", "1": "NOUN|_|nsubj", "2": "VERB|_|root", "3": "X|_|goeswith"}
    );
    std::fs::write(dir.join("config.json"), config.to_string()).unwrap();
    for file in ["tokenizer.json", "onnx/model.onnx"] {
        std::os::unix::fs::symlink(model.join(file).canonicalize().unwrap(), dir.join(file))
            .unwrap();
    }
    dir
}

/// Given a copy of the model whose `config.json` has four labels while its graph's `logits` has
/// one per label of the original, and `sample.md` with a missing file after it
/// When `vernier analyze` and `vernier check` run with it in each format
/// Then each says in one stderr line that the model directory cannot be loaded because the graph
/// does not match `config.json`, processes no file (nothing on stdout, neither file named) and
/// exits 2 (M3b criterion 6)
#[test]
fn a_model_whose_labels_do_not_match_its_graph_processes_no_file() {
    let Some(model) = model() else { return };
    let dir = with_four_labels(Path::new(&model));
    let gone = fixture("no-such-file.md");
    for command in ["analyze", "check"] {
        for format in ["text", "compact", "json"] {
            let out = Command::new(env!("CARGO_BIN_EXE_vernier"))
                .args([command, "--format", format, "--model-path"])
                .arg(&dir)
                .arg(fixture("sample.md"))
                .arg(&gone)
                .output()
                .unwrap();
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert_eq!(out.status.code(), Some(2), "{command} {format}: {stderr}");
            assert!(out.stdout.is_empty(), "{command} {format}");
            let expected = format!(
                "vernier: cannot load the model {}: {} does not match config.json: ",
                dir.display(),
                dir.join("onnx/model.onnx").display()
            );
            assert_eq!(stderr.lines().count(), 1, "{command} {format}: {stderr}");
            assert!(
                stderr.starts_with(&expected),
                "{command} {format}: {stderr}"
            );
        }
    }
}

/// Given `example.md`, whose only line is the M3a example sentence, and the model
/// When `vernier analyze --sentences` runs on it
/// Then the sentence table, the last two lines of stdout, is delta 002 M8 criterion 9's
#[test]
fn the_examples_sentence_table_is_the_criterions() {
    let Some(model) = model() else { return };
    let out = vernier_on(&["analyze", "--sentences"], &model, "example.md");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{stdout}");
    let lines: Vec<&str> = stdout.lines().collect();
    let table = &lines[lines.len().saturating_sub(2)..];
    assert_eq!(
        table,
        [
            "  sentence  words  FRE     FKGL   Fog    nominalizations  MDD   depth  clauses  \
             center-embedding  passives  flags",
            "  1:1       13     -21.11  19.43  23.66  1                2.67  4      1        \
             8                 0         CenterEmbedding",
        ],
        "{stdout}"
    );
}

/// Given `example.md`, the model, and thresholds every syntactic rule trips over
/// (`--max-mdd 2.5 --max-tree-depth 3 --max-clauses 0`)
/// When `analyze --sentences` and `check --format json` run with them
/// Then the row's `flags` are the distinct flag names of the sentence's diagnostic, joined with
/// `, `, and there are four of them: the thresholds reach the rows (delta 002 M8 criteria 5, 9)
#[test]
fn thresholds_reach_the_rows_flags() {
    let Some(model) = model() else { return };
    let options = [
        "--max-mdd",
        "2.5",
        "--max-tree-depth",
        "3",
        "--max-clauses",
        "0",
    ];
    let check = vernier_on(
        &[&["check", "--format", "json"][..], &options].concat(),
        &model,
        "example.md",
    );
    let document: serde_json::Value = serde_json::from_slice(&check.stdout).unwrap_or_default();
    let names: Vec<&str> = document["files"][0]["diagnostics"][0]["flags"]
        .as_array()
        .map(|flags| flags.iter().filter_map(|f| f["name"].as_str()).collect())
        .unwrap_or_default();
    assert_eq!(names.len(), 4, "{document}");
    let analyze = vernier_on(
        &[&["analyze", "--sentences"][..], &options].concat(),
        &model,
        "example.md",
    );
    let stdout = String::from_utf8_lossy(&analyze.stdout);
    let row = stdout.lines().last().unwrap_or_default();
    assert!(row.ends_with(&format!("  {}", names.join(", "))), "{row}");
}

/// Given `example.md`, whose only line is the M3a example sentence, and the model
/// When `vernier analyze --sentences --format json` runs on it
/// Then its one sentence object holds the parse's values: tree depth 4, subordinate clauses 1,
/// center-embedding 8, passives 0, flags `["CenterEmbedding"]`, and the mean dependency distance
/// of the whole file (delta 002 M8 criterion 7)
#[test]
fn analyze_json_sentences_hold_the_parse_values() {
    let Some(model) = model() else { return };
    let out = vernier_on(
        &["analyze", "--sentences", "--format", "json"],
        &model,
        "example.md",
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    let document: serde_json::Value = serde_json::from_str(&stdout).unwrap_or_default();
    let file = &document["files"][0];
    let rows = file["sentences"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    assert_eq!(rows.len(), 1, "{stdout}");
    let row = &rows[0];
    assert_eq!(row["tree_depth"], 4, "{stdout}");
    assert_eq!(row["subordinate_clauses"], 1, "{stdout}");
    assert_eq!(row["center_embedding"], 8, "{stdout}");
    assert_eq!(row["passives"], 0, "{stdout}");
    assert_eq!(
        row["flags"],
        serde_json::json!(["CenterEmbedding"]),
        "{stdout}"
    );
    let whole_file = &file["metrics"]["mean_dependency_distance"]["whole_file"];
    assert!(whole_file.is_number(), "{stdout}");
    assert_eq!(&row["mean_dependency_distance"], whole_file, "{stdout}");
}
