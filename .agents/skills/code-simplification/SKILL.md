---
name: code-simplification
description: "Reduce complexity without changing behaviour: Chesterton's Fence (understand before deleting), dead-code removal, borrow/ownership simplification, rule-of-500 file size. Use on a change that is correct but hard to hold."
---

# code-simplification — Less Code, Same Behaviour

> Understand why code exists before removing it (Chesterton's Fence).

## Checks

- Dead code: no caller, no test, no doc reference -> remove (verify with the tool-routing search).
- Oversized file (> 800 lines) or function (> 50 lines) -> extract a focused unit.
- Borrow/ownership noise -> prefer `&str`/`&[T]`, borrow over clone.
- Duplicated logic -> one shared function, not copy-paste drift.

## Procedure

1. Prove the change is behaviour-preserving (tests green before and after).
2. Remove/extract in thin slices; verify each.
3. Never simplify across a contract boundary silently (api-interface-design).

## Anti-patterns

- Deleting code you do not understand ("looks unused").
- Workspace-wide reformat mixed into a logic change.

## Hand-off

- Review the result -> `code-review-and-quality`.
- Bulk structural edits -> `ast-grep-rewrites` (P2).