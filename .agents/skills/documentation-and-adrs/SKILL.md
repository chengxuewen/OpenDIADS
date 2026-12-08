---
name: documentation-and-adrs
description: "Record decisions and keep docs consistent: D-series entries, architecture/module updates, changelog, and living reference. Use when a decision is made, an architecture surface changes, or docs drift from code."
---

# documentation-and-adrs — Decision Records & Living Docs

> A decision without a record is a decision that will be re-litigated.

## When

- A decision is made -> append `D{n}` to `.agents/memorys/decisions.md` (never rewrite history).
- A convention is established -> `C{n}` in `conventions.md` with a runnable check.
- Architecture changes -> update `docs/architecture.md` / `docs/modules/`.
- A plan round is delivered -> status lifecycle + index (`.agents/shell/docs-convention.md`).

## Format

- Decision: `## D{n}: title` + status + reason + impact.
- Convention: `C{n}: "constraint" + check command` (C0: executable).

## Rules

- Append-only; supersede, never delete.
- Register a docs move in `docs/README.md` in the same commit.
- Keep `status.md` short; offload history to `history-archive.md`.

## Hand-off

- Whole-corpus consistency -> `doc-audit` (P2 skill).
- Draft a proposal -> `openspec-propose` (P2 skill).