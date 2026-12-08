---
name: expert-panel-review
description: "Multi-role expert panel reviewing ONE artifact (a plan, a decision, a conclusion, a design): announce the lineup, independent conclusions first, keep disagreements, a mandatory adversary. Use for a high-stakes single artifact, not a whole-repo sweep."
---

# expert-panel-review — Bounded Multi-Role Review

> Independence first, then merge. The lead merges but does not review its own work.

## Lineup

Pick roles that each bring ONE distinct judgment path (existing roles or lenses). Include a
mandatory adversary whose job is to break the artifact. Members per panel: <= 4 (more needs a ruling).

## Protocol

1. Announce the lineup and each member's lens.
2. Each member forms an **independent** conclusion before seeing the others.
3. Record disagreements verbatim; do not average them away.
4. The lead merges into one verdict with the dissent preserved.

## Anti-patterns

- Sequential review where later reviewers anchor on earlier ones.
- The lead both authoring and approving.

## Hand-off

- One-at-a-time user ruling -> `adjudication-walkthrough`.
- Whole doc corpus -> `doc-audit`; repo -> `repo-audit`.