# CONSTRAINTS

> Generated from `.agents/` (the always-on core lives in `.agents/rules/common/constraints.md`).
> The single gate-leg census is `scripts/check.sh --list`.

## Always-On Core (five)

1. Verify immediately after every change; on failure STOP, re-read, restore -- never stack a fix.
2. Never weaken or bypass a gate to make a change pass.
3. Never hand-edit a generated layer; edit the true source, then re-sync.
4. No batch starts without the user's explicit authorization; silence/"continue" is not approval.
5. Every conclusion carries evidence (file:line or a reproducible command); unproven = speculation.

## Scope

Main repo = Rust toolchain + host extensions. C89 runtime core = independent `OpenDIADS-RTE` repo.
Family projects = `3rdparty/` submodules, manual integration.

## Gate legs (`scripts/check.sh --list`)

gate-i18n, i18n-selftest, skill-lint, gate-agents, gate-mcp, numbering, entry, manifest,
license, provenance, memory-digest, cargo-check, cargo-test, cargo-lint, commit-shape.

> All cargo legs SKIP visibly until crates land (`members = []`) or a toolchain is present;
> with `OPENDIADS_TOOLCHAIN=pixi` and pixi absent they FAIL (reproducibility lock).

## Workspace manifests

- `Cargo.toml` — virtual manifest; version single source in `[workspace.package]`.
- `pixi.toml` — environment/toolchain single source; native lane is the fallback.
- Version discipline enforced by the `manifest` gate leg (no drift, no per-crate literal).