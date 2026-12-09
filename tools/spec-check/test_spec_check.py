"""Tests for spec_check: one clean spec, then one mutation per rule.

Each test breaks exactly one thing and asserts that exactly that rule fires,
so a rule that goes silent or starts firing on clean text fails a test (A4).
Run: python3 -m unittest discover -s tools/spec-check
"""

import unittest

from pathlib import Path

from spec_check import VAGUE, check_text, is_delta

CLEAN = """# Spec 001 — Example

**Status:** Draft

**Scope:**

- One thing.

**Non-Goals:**

- THE tool SHALL NOT do another thing.

## M1 — First (Status: PLANNED)
<a id="M1"></a>

**Acceptance Criteria:**

- [ ] WHEN a file is given, THE tool SHALL print its word count.

```text
## M9 — inside a fence (Status: WHATEVER)
```

## M2 — Second (Status: DONE)
<a id="M2"></a>

**Acceptance Criteria:**

- [x] THE tool SHALL exit 0 on an empty file, even for `fast` input.
"""


def rules(text: str, severity: str = "error") -> list[str]:
    return [f.rule for f in check_text(text) if f.severity == severity]


class CleanSpec(unittest.TestCase):
    def test_clean_spec_has_no_findings(self):
        self.assertEqual(check_text(CLEAN), [])


class EachRuleFiresAlone(unittest.TestCase):
    CASES = {
        "spec-title": ("# Spec 001 — Example", "# Example"),
        "spec-status": ("**Status:** Draft", "Status: Draft"),
        "spec-section": ("**Scope:**", "Scope:"),
        "ms-heading": ("## M1 — First (Status: PLANNED)", "## M1 First"),
        "ms-status": ("(Status: PLANNED)", "(Status: MAYBE)"),
        "ms-anchor": ('<a id="M1"></a>', '<a id="M7"></a>'),
        "ms-duplicate": ("## M2 — Second", "## M1 — Second"),
        "ac-shall": ("THE tool SHALL print", "THE tool prints"),
        "ac-vague": ("print its word count", "print its word count quickly"),
        "ms-done-unticked": ("- [x] THE tool SHALL exit", "- [ ] THE tool SHALL exit"),
    }

    def test_each_mutation_fires_exactly_its_rule(self):
        for rule, (old, new) in self.CASES.items():
            with self.subTest(rule=rule):
                self.assertIn(old, CLEAN)
                found = rules(CLEAN.replace(old, new, 1))
                self.assertIn(rule, found)
                # ms-duplicate also breaks the anchor of the renamed milestone
                self.assertLessEqual(set(found) - {rule}, {"ms-anchor"})

    def test_missing_criteria_fires(self):
        text = CLEAN.replace("- [ ] WHEN a file is given, THE tool SHALL print its word count.\n", "")
        self.assertEqual(rules(text), ["ms-criteria"])

    def test_every_vague_word_fires(self):
        for word in sorted(VAGUE):
            with self.subTest(word=word):
                text = CLEAN.replace("its word count", f"its word count {word}", 1)
                self.assertEqual(rules(text), ["ac-vague"])


class Clarification(unittest.TestCase):
    MARKED = CLEAN.replace("- One thing.", "- One thing. [NEEDS CLARIFICATION: which?]")

    def test_draft_marker_is_only_a_warning(self):
        self.assertEqual(rules(self.MARKED), [])
        self.assertEqual(rules(self.MARKED, "warning"), ["clarify-open"])

    def test_approved_marker_is_an_error(self):
        text = self.MARKED.replace("**Status:** Draft", "**Status:** Approved")
        self.assertEqual(rules(text), ["clarify-approved"])

    def test_marker_in_code_span_is_data(self):
        text = CLEAN.replace("- One thing.", "- One thing, see `[NEEDS CLARIFICATION: x]`.")
        self.assertEqual(check_text(text), [])


CLEAN_DELTA = """# Delta 001 — Example change

**Target:** ../spec.md
**Status:** PROPOSED

## Why

The user asked for it.

## Evidence

- One measurement.

## MODIFIED

### Scope — the first bullet (replaced in full)

- The new bullet.

## REMOVED

### M1 — one criterion

- [x] WHEN a file is given, THE tool SHALL print its word count.

## ADDED

### Non-Goals — bullets added

- THE tool SHALL NOT do another thing.

```text
## M9 — inside a fence (Status: WHATEVER)
```

## M2 — Second (Status: PLANNED)
<a id="M2"></a>

**Acceptance Criteria:**

- [ ] THE tool SHALL exit 0 on an empty file, even for `fast` input.
"""

DELTA_PATH = Path("docs/specs/001-example/history/delta-001-example.md")


def delta_rules(text: str, severity: str = "error") -> list[str]:
    return [f.rule for f in check_text(text, DELTA_PATH) if f.severity == severity]


class DeltaDetection(unittest.TestCase):
    def test_path_in_history_marks_a_delta(self):
        self.assertTrue(is_delta(DELTA_PATH, ""))

    def test_spec_path_is_not_a_delta(self):
        self.assertFalse(is_delta(Path("docs/specs/001-example/spec.md"), CLEAN))

    def test_title_form_marks_a_delta_without_a_path(self):
        self.assertTrue(is_delta(None, CLEAN_DELTA))
        self.assertFalse(is_delta(None, CLEAN))

    def test_delta_is_not_judged_by_spec_rules(self):
        self.assertEqual(check_text(CLEAN_DELTA), [])
        self.assertEqual(check_text(CLEAN_DELTA, DELTA_PATH), [])

    def test_a_delta_path_with_a_spec_title_is_a_delta_error(self):
        self.assertIn("delta-title", rules_at(CLEAN, DELTA_PATH))


def rules_at(text: str, path: Path) -> list[str]:
    return [f.rule for f in check_text(text, path) if f.severity == "error"]


class DeltaRuleFiresAlone(unittest.TestCase):
    CASES = {
        "delta-title": ("# Delta 001 — Example change", "# Example change"),
        "delta-target": ("**Target:** ../spec.md", "**Target:** spec.md"),
        "delta-status": ("**Status:** PROPOSED", "**Status:** Draft"),
        "delta-why": ("## Why", "## Reason"),
        "delta-evidence": ("## Evidence", "## Proof"),
        "delta-blocks": (
            "## MODIFIED\n\n### Scope — the first bullet (replaced in full)\n\n- The new bullet.\n\n"
            "## REMOVED\n\n### M1 — one criterion\n\n"
            "- [x] WHEN a file is given, THE tool SHALL print its word count.\n\n"
            "## ADDED\n\n### Non-Goals — bullets added\n\n- THE tool SHALL NOT do another thing.",
            "## Notes",
        ),
        "delta-entry": (
            "### Non-Goals — bullets added\n\n- THE tool SHALL NOT do another thing.\n\n"
            "```text\n## M9 — inside a fence (Status: WHATEVER)\n```\n\n",
            "",
        ),
        "delta-entry-twice": (
            "- THE tool SHALL NOT do another thing.",
            "- THE tool SHALL NOT do another thing.\n\n### Non-Goals — bullets added\n\n- Again.",
        ),
        "ms-heading": ("## M2 — Second (Status: PLANNED)", "## M2 Second"),
        "ms-status": ("(Status: PLANNED)", "(Status: MAYBE)"),
        "ms-anchor": ('<a id="M2"></a>', '<a id="M7"></a>'),
        "ms-criteria": ("- [ ] THE tool SHALL exit 0 on an empty file, even for `fast` input.\n", ""),
        "ac-shall": ("THE tool SHALL exit 0", "THE tool exits 0"),
        "ac-vague": ("on an empty file", "on an empty file quickly"),
        "ms-done-unticked": ("(Status: PLANNED)", "(Status: DONE)"),
    }

    def test_each_mutation_fires_its_rule(self):
        for rule, (old, new) in self.CASES.items():
            with self.subTest(rule=rule):
                self.assertIn(old, CLEAN_DELTA)
                found = delta_rules(CLEAN_DELTA.replace(old, new, 1))
                self.assertIn(rule, found)

    def test_each_mutation_fires_only_its_rule(self):
        # a title lost, a block lost or a heading renamed may drag a neighbour rule along
        allowed = {"delta-blocks": {"delta-entry"}, "ms-anchor": set(), "ms-criteria": set()}
        for rule, (old, new) in self.CASES.items():
            with self.subTest(rule=rule):
                found = set(delta_rules(CLEAN_DELTA.replace(old, new, 1)))
                self.assertLessEqual(found - {rule}, allowed.get(rule, set()))

    def test_every_vague_word_fires_in_a_delta_criterion(self):
        for word in sorted(VAGUE):
            with self.subTest(word=word):
                text = CLEAN_DELTA.replace("on an empty file", f"on an empty file {word}", 1)
                self.assertEqual(delta_rules(text), ["ac-vague"])

    def test_a_criterion_in_a_removed_block_needs_shall_too(self):
        text = CLEAN_DELTA.replace("THE tool SHALL print", "THE tool prints", 1)
        self.assertEqual(delta_rules(text), ["ac-shall"])

    def test_combined_heading_forms_are_blocks(self):
        for heading in ("## ADDED / REMOVED", "## MODIFIED — references only", "## ADDED"):
            with self.subTest(heading=heading):
                text = CLEAN_DELTA.replace("## MODIFIED", heading, 1)
                self.assertEqual(delta_rules(text), [])

    def test_a_references_only_block_of_bullets_is_an_entry(self):
        text = CLEAN_DELTA.replace(
            "## REMOVED\n\n### M1 — one criterion\n\n",
            "## MODIFIED — references only\n\n",
        )
        self.assertEqual(delta_rules(text), [])

    def test_every_status_form_passes(self):
        for status in ("PROPOSED", "APPROVED", "FOLDED", "SUPERSEDED by delta-002"):
            with self.subTest(status=status):
                text = CLEAN_DELTA.replace("PROPOSED", status, 1)
                self.assertEqual(delta_rules(text), [])


class DeltaClarification(unittest.TestCase):
    MARKED = CLEAN_DELTA.replace("- One measurement.", "- One measurement. [NEEDS CLARIFICATION: which?]")

    def test_proposed_marker_is_only_a_warning(self):
        self.assertEqual(delta_rules(self.MARKED), [])
        self.assertEqual(delta_rules(self.MARKED, "warning"), ["clarify-open"])

    def test_approved_or_folded_marker_is_an_error(self):
        for status in ("APPROVED", "FOLDED"):
            with self.subTest(status=status):
                text = self.MARKED.replace("PROPOSED", status)
                self.assertEqual(delta_rules(text), ["clarify-approved"])


class BlockTwice(unittest.TestCase):
    """Audit 032: a fold that holds a block twice passed every rule."""

    BLOCK = "Example (M5), with a model: this paragraph is long enough to count as a block of its own."
    FENCE = "```text\n$ vernier check a.md\nwarning: a diagnostic that is long enough to count\n```"

    def test_a_repeated_paragraph_in_a_spec_fires(self):
        text = CLEAN.replace("**Scope:**", f"{self.BLOCK}\n\n**Scope:**").replace(
            "**Non-Goals:**", f"{self.BLOCK}\n\n**Non-Goals:**"
        )
        self.assertEqual(rules(text), ["block-twice"])

    def test_a_repeated_fenced_block_in_a_spec_fires(self):
        text = CLEAN.replace("**Scope:**", f"{self.FENCE}\n\n**Scope:**").replace(
            "**Non-Goals:**", f"{self.FENCE}\n\n**Non-Goals:**"
        )
        self.assertEqual(rules(text), ["block-twice"])

    def test_a_repeated_paragraph_in_a_delta_fires(self):
        text = CLEAN_DELTA.replace("The user asked for it.", self.BLOCK + "\n\n" + self.BLOCK)
        self.assertEqual(delta_rules(text), ["block-twice"])

    def test_the_same_block_once_is_clean(self):
        text = CLEAN.replace("**Scope:**", f"{self.BLOCK}\n\n**Scope:**")
        self.assertEqual(rules(text), [])

    def test_short_repeats_are_data(self):
        text = CLEAN.replace("**Scope:**", "- One thing.\n\n**Scope:**")
        self.assertEqual(rules(text), [])

    def test_line_wrapping_does_not_hide_a_repeat(self):
        wrapped = self.BLOCK.replace("long enough", "long\nenough")
        text = CLEAN.replace("**Scope:**", f"{self.BLOCK}\n\n**Scope:**").replace(
            "**Non-Goals:**", f"{wrapped}\n\n**Non-Goals:**"
        )
        self.assertEqual(rules(text), ["block-twice"])


class FailsClosed(unittest.TestCase):
    def test_no_spec_found_is_a_failure(self):
        import contextlib
        import io
        import os
        import tempfile

        from spec_check import main

        here, stderr = os.getcwd(), io.StringIO()
        with tempfile.TemporaryDirectory() as empty:
            os.chdir(empty)
            try:
                with contextlib.redirect_stderr(stderr):
                    self.assertEqual(main([]), 1)
            finally:
                os.chdir(here)
        self.assertIn("no spec found", stderr.getvalue())


class DefaultPaths(unittest.TestCase):
    def test_the_default_run_includes_deltas(self):
        from spec_check import default_paths

        import os
        import tempfile

        here = os.getcwd()
        with tempfile.TemporaryDirectory() as root:
            history = Path(root, "docs/specs/001-x/history")
            history.mkdir(parents=True)
            Path(root, "docs/specs/001-x/spec.md").write_text(CLEAN, encoding="utf-8")
            Path(history, "delta-001-x.md").write_text(CLEAN_DELTA, encoding="utf-8")
            os.chdir(root)
            try:
                found = [str(p) for p in default_paths()]
            finally:
                os.chdir(here)
        self.assertEqual(
            found,
            ["docs/specs/001-x/spec.md", "docs/specs/001-x/history/delta-001-x.md"],
        )


if __name__ == "__main__":
    unittest.main()
