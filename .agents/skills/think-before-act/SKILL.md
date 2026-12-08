---
name: think-before-act
description: "Meta-constraint: investigate before acting, list options for user approval, never brute-force. Auto-triggers before any non-trivial action. Use when a task is ambiguous, risky, expensive, or architectural."
---

# think-before-act — Investigate, Then Ask

> Check before acting; list options for approval; no brute-forcing.

## Triggers

- Any non-trivial action (multi-file change, architecture, external dependency, destructive op).
- The task is ambiguous or several approaches compete.
- A prior attempt failed and the obvious retry keeps failing.

## Protocol

1. **Investigate** the code and the governing rules first; locate the real layer.
2. **Enumerate options** (2-3) with trade-offs; recommend one and say why.
3. **Ask** via the `question` tool with explicit options; wait for a ruling.
4. **Execute only after** the maintainer's affirmative answer.

## Hard rules

- A plan is not approval. "What can be done" / "is it possible" are questions, not instructions.
- Silence / "continue" / timeout is not approval.
- Never fall back to an alternative architecture without approval (edit-safety).

## Hand-off

- Divergent options to decide one at a time -> `adjudication-walkthrough` (P2 skill).
- Multi-role review of one plan -> `expert-panel-review` (P2 skill).
- Fix a concrete failure -> `debugging-and-error-recovery`.