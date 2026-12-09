"""Tests for commit_size: the >5-staged-files gate (audit 028, BACKLOG 15).

Laws (A4): a commit passes iff it stages at most LIMIT files or its message
carries a `split-exempt:` line with a reason; comment lines never count.
Run: python3 -m unittest discover -s tools/commit-size
"""

import unittest

from commit_size import LIMIT, verdict


def files(n):
    return [f"f{i}" for i in range(n)]


class Limit(unittest.TestCase):
    def test_up_to_the_limit_passes_without_a_marker(self):
        for n in range(LIMIT + 1):
            self.assertIsNone(verdict(files(n), "Fix x (direct-patch)\n"), n)

    def test_beyond_the_limit_fails_without_a_marker(self):
        for n in range(LIMIT + 1, LIMIT + 4):
            message = verdict(files(n), "Fix x (direct-patch)\n")
            self.assertIsNotNone(message, n)
            self.assertIn(str(n), message)
            self.assertIn("split-exempt:", message)

    def test_the_limit_is_five(self):
        self.assertEqual(LIMIT, 5)


class Marker(unittest.TestCase):
    def test_a_marker_with_a_reason_lets_any_size_pass(self):
        text = "Fold delta (full-spec)\n\nsplit-exempt: one atomic fold-back\n"
        for n in (LIMIT + 1, 40):
            self.assertIsNone(verdict(files(n), text), n)

    def test_a_marker_without_a_reason_does_not_count(self):
        text = "Fold delta (full-spec)\n\nsplit-exempt:   \n"
        self.assertIsNotNone(verdict(files(LIMIT + 1), text))

    def test_a_marker_in_a_comment_line_does_not_count(self):
        text = "Fold delta (full-spec)\n# split-exempt: from the template\n"
        self.assertIsNotNone(verdict(files(LIMIT + 1), text))

    def test_the_marker_must_start_its_line(self):
        text = "Fold delta, no split-exempt: here (full-spec)\n"
        self.assertIsNotNone(verdict(files(LIMIT + 1), text))


if __name__ == "__main__":
    unittest.main()
