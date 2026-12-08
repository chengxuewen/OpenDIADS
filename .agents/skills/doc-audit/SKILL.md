---
name: doc-audit
description: "Document and architecture audit: parallel checks of self-consistency, completeness, gaps, and optimization across architecture docs, plans, memory, and AGENTS.md. Use when docs may have drifted from code or from each other."
---

# doc-audit — Document & Architecture Audit

> Docs are a surface with a gate; audit them like code.

## Checks

- **Self-consistency**: counts, ids (D/C/PIT), paths cited in prose vs the actual tree.
- **Completeness**: every plan registered in the index; every decision referenced where claimed.
- **Gaps**: a claim with no source (`file:line`), a dead path, a stale "TODO" that shipped.
- **Optimization**: duplicated prose, over-long status files past their size cap.

## Procedure

1. Fresh-eyes passes in parallel by domain (memory / plans / architecture / AGENTS hubs).
2. Each finding: location, what disagrees with what, evidence.
3. Rank; do not rewrite docs in the audit pass.

## Anti-patterns

- Quoting a stale doc as truth without checking the code.
- Registering a doc-move without the index update in the same commit.

## Hand-off

- Durable decision fix -> `documentation-and-adrs`.
- Whole-repo sweep -> `repo-audit`.