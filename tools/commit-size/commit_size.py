"""commit-msg gate: a commit staging more than LIMIT files needs a marker.

AGENTS.md splits a task touching more than 5 files (A3); audit 028 found
commits that staged more without saying why. A commit that must stay whole
(e.g. a fold-back) carries a line `split-exempt: <reason>` in its message.
Usage (commit-msg hook): python3 tools/commit-size/commit_size.py <msg-file>
"""

import subprocess
import sys

LIMIT = 5
MARKER = "split-exempt:"


def has_marker(text):
    """True iff a non-comment line starts with MARKER and gives a reason."""
    for line in text.splitlines():
        if line.startswith("#") or not line.startswith(MARKER):
            continue
        if line[len(MARKER):].strip():
            return True
    return False


def verdict(staged, text):
    """None when the commit may pass, else the message to print."""
    if len(staged) <= LIMIT or has_marker(text):
        return None
    return (
        f"commit stages {len(staged)} files (limit {LIMIT}, audit 028): split it, "
        f"or add a line '{MARKER} <reason>' to the message"
    )


def staged_files():
    out = subprocess.run(
        ["git", "diff", "--cached", "--name-only", "-z"],
        check=True,
        capture_output=True,
        text=True,
    ).stdout
    return [name for name in out.split("\0") if name]


def main(argv):
    if len(argv) != 2:
        print("usage: commit_size.py <commit-msg-file>", file=sys.stderr)
        return 2
    with open(argv[1], encoding="utf-8") as handle:
        text = handle.read()
    message = verdict(staged_files(), text)
    if message is None:
        return 0
    print(message, file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main(sys.argv))
