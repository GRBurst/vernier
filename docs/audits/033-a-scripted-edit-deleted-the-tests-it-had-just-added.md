# Audit 033 — A scripted edit deleted the T7 bin tests after their red, before their green

**Severity:** low
**Tags:** process, tdd

## Symptom
M8 T7. The bin tests (`the_command_line_reaches_the_mode`, `a_loaded_parser_adds_the_syntactic_columns`, P9) were written and seen red (E0425, no `args_and_mode`). A second Python edit script then replaced a span from `command_line`'s doc comment up to the next anchor, and that span held the tests inserted before the anchor. The production code went in and `cargo test --bin vernier` printed `11 passed` and two `unused import` warnings; only the warnings showed that the three tests were gone. They were written again and passed on their first run, so their red was seen once (the compile error) and afterwards only through plants 28–31 and 37 and the CLI tests.

## Root cause
An edit script located its replacement span by two anchors without checking what lay between them, and its author read "green" from a test count that nobody compared with the number expected. A green run proves the new tests only if they ran.

## Fix
The tests were restored in the same task and each of plants 28–31 and 37 was seen red on them (`plan-M8.md`, *Planted violations*). No production code changed.

## Rule
After a scripted edit of a test module, list the new tests before reading a result (`cargo test -- --list | grep <name>`), and make a script that replaces a span assert that the span holds none of the text it did not mean to remove. A count of passed tests is compared with the count expected.
