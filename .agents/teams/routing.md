# Task routing map (orchestration intent, host-neutral)

> This is a routing map, not a team and not a skill. It classifies a task into one of four categories
> and routes it to the right team / role / discipline. All names below are existing roles / teams /
> skills. The main session is the lead.

## Classify first

Ask: what is the artifact surface and the blast radius? Then route:

| Category | Signal | Route | Gates |
|---|---|---|---|
| Toolchain code | a change in `crates/**` | `rust-core` (or `toolchain-compiler` for bytecode) | `cargo check/test/clippy -D` |
| Contract / protocol | a trait, message, or bytecode-contract field | `api-interface-design` + `toolchain-compiler` | golden frames, parity |
| Governance / gates | `.agents/**`, `scripts/agents/**` | agent-infrastructure team | `agents check`, `check.sh` |
| Release / pins | `3rdparty/*` pointer, changelog | `release-captain` | `check.sh` + pin consistency |

## Discipline

- Choose ONE category first; do not mix delivery with governance in one batch.
- A change that crosses a boundary (contract, wire, FFI, submodule pin) gets an `evidence-critic` pass.
- The lead plans and merges; the roles review and implement.