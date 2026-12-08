---
name: context-engineering
description: "Feed agents the right context for a polyglot Rust+contract workspace: what to mount, what to read on demand, which tool answers which question. Use when a task spans crates, contracts, and governance and the context budget matters."
---

# context-engineering — Right Context, Right Cost

> Context is a budget: mount what every turn needs, read the rest on demand.

## Tiers

| Tier | Mounted every turn | Notes |
|---|---|---|
| Always-on | `status.md`, `conventions.md`, the common always-on set, rust coding/hooks | keep short |
| On demand | `decisions.md`, `pitfalls.md`, `backlog.md`, `history-archive.md`, other language packs | read when the task needs them |

## Rules

- Mounting a rule is latency + cost every turn; mount the minimum.
- Prefer reading one targeted file over dumping a directory.
- Use the tool-routing division: exact -> grep/LSP; structure -> codegraph; runtime -> playwright.
- Source returned by an MCP tool counts as Read; do not re-Read it.

## Hand-off

- Which layer/files -> `repo-triage`.
- Symbol impact -> LSP (tool-routing).
- Keep memory small -> `documentation-and-adrs`.