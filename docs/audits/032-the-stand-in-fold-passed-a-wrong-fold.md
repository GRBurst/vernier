# Audit 032 — The mock fold-back passed spec-check although it was not the fold the delta asks for

**Severity:** low
**Tags:** process, spec, fold-back

## Symptom
`gates.md` (*Delta 001 — Clarification*, its follow-up and *Review pass 5*) records, as the stand-in for the Phase 1 gate (BACKLOG 13), that the delta folded into `.sdd/d001-fold/spec.md` "passes `just spec-check` with 0 errors and 0 markers". When the real fold-back was made from the same scratch script, the folded spec held the intro example and its sentence twice: once at the top, once inside Definitions. The script sliced the six *File metrics* entries from the delta up to the heading `### Provenance`, but the delta orders its blocks Definitions, Intro example, Provenance, so the intro block lay inside the slice. `just spec-check` still printed 0 errors on the duplicated spec, and the recorded stand-in gate would have passed it too.

## Root cause
The stand-in checks house style, not content: spec-check has no rule that fails a repeated block, a block in the wrong section or a missing one. The script's slice was bounded by a heading that was not the next block's, and nothing compared the fold with the delta. The mistake never reached a commit: the exact-output check of the folded spec (every fenced block run against the binary) showed two blocks that began with `$ vernier check`, where one was expected.

## Fix
The real fold-back (d915215) bounds the slice at `### Intro example`. Before the commit the fold was compared with the delta line by line (`.sdd/d001-fold/check-fold.py`, scratch): every non-trivial line of the folded blocks occurs in the spec, no long line occurs more often than in the original plus the delta, and every line the original lost is one a block replaces. Only the three expected differences remained: the intro sentence (its date), the Provenance heading (not folded) and the Provenance entry (its approval date).

## Rule
A fold-back, and the mock of it, is verified against the delta and not only by `just spec-check`: each folded line of the delta occurs in the folded spec, no block occurs twice, and every removed line of the old spec is one a delta block replaces. Where the folded spec carries output of the tool, the fenced blocks are re-run against the binary (the fold-back's own exit check). Until spec-check can check a delta (BACKLOG 13), a recorded "mock fold passes spec-check" is not evidence that the fold is right.
