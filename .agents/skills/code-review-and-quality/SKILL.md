---
name: code-review-and-quality
description: "Five-axis review of a change (correctness, safety, clarity, tests, gate health); label findings Blocking/Optional/Nit/FYI; every finding carries a reproducible command. Use after writing code and before a commit or merge."
---

# code-review-and-quality — Five-Axis Verdict

> A review is a verdict with evidence, not an opinion.

## Five axes

| Axis | Question |
|---|---|
| Correctness | Does it do what it claims, on the edge cases? |
| Safety | Security boundary, unsafe/FFI, untrusted input? |
| Clarity | Readable, well-named, small enough to hold? |
| Tests | Does a regression guard exist and actually run? |
| Gate health | Are the gates green, and none weakened? |

## Verdict ladder

- **Blocking** — must fix before merge (correctness bug, security hole, weakened gate).
- **Optional** — should fix, not a blocker.
- **Nit** — style / minor.
- **FYI** — context, no action.
- Overall: Approve / Request Changes / Needs Discussion.

## Evidence rule

Every finding carries a `file:line` or a reproducible command. An unproven claim is labelled speculation.

## Workflow

1. `git diff` to see the change.
2. Security checklist first (`.agents/rules/common/security.md`).
3. Five axes; run the relevant tests.
4. Confirm the gate chain is green.

## Hand-off

- Deep security -> `security-hardening`.
- Complexity -> `code-simplification` (P2 skill).
- The change spans many files -> `incremental-implementation`.