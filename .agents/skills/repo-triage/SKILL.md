---
name: repo-triage
description: "Triage an ambiguous task into the right layer and files before editing: Rust crates, agent governance, docs, scripts, or a family submodule. Use when a broad ask has no obvious entry point."
---

# repo-triage — Find the Layer First

> Classify the artifact surface and the blast radius before touching a file.

## Layer map (this repo)

| Surface | Location |
|---|---|
| Rust toolchain / compilers | `crates/` |
| agent governance | `.agents/`, `.opencode/`, `scripts/agents/` |
| gates / CI | `scripts/check.sh`, `.github/workflows/` |
| docs / plans | `docs/` |
| family projects (manual) | `3rdparty/` (submodules) |
| C89 runtime core | external `OpenDIADS-RTE` repo |

## Procedure

1. Ask: what is the artifact surface, and how wide is the blast radius?
2. Route to the owning layer/role.
3. Check whether the change crosses a boundary (contract, wire, FFI, submodule pin).

## Hand-off

- Which skill -> `skill-router`.
- Symbol impact before editing -> native grep / LSP (tool-routing).
- Whole-repo audit -> `repo-audit` (P2 skill).