# Development Constraints

> This is the always-on bottom-line layer rendered into every host's resident context.
> The generator reads THIS file -- edit here, never in a host directory.
> Docker/network constraints are on demand: [docker.md](docker.md).

## Git Commit Rules

### Cargo.lock Must Be Committed
**ALWAYS** commit `Cargo.lock` along with dependency changes. It tracks exact versions and must stay
in sync with `Cargo.toml`.

**Checklist before committing:**
- [ ] `Cargo.toml` changes committed
- [ ] `Cargo.lock` changes committed (if dependencies changed)
- [ ] `git status` shows a clean working tree

## Always-On Core (five bottom-line constraints)

| # | Constraint | Why always-on |
|---|---|---|
| 1 | Verify immediately after every change; on failure STOP, re-read, restore -- never stack a fix on an unverified failure. | PIT-41 class: the largest measured token-waste source. |
| 2 | Never weaken or bypass a gate to make a change pass. | Gates are the constitution; weakening one hides the failure it was built to catch. |
| 3 | Never hand-edit a generated layer; edit the true source, then re-sync. | Hand edits are silently overwritten and corrupt the projection contract (C4). |
| 4 | No batch starts without the user's explicit authorization; silence or "continue" is not approval. | Stage gates prevent scope creep and cross-stage mixing. |
| 5 | Every conclusion carries evidence (file:line or a reproducible command); unproven claims are labelled speculation. | The evidence standard every review and audit role depends on. |

## Scope boundary (this repo)

This main repo = Rust toolchain + host extensions. The C89 runtime core lives in the independent
`OpenDIADS-RTE` repo (CMake, GJB 5369 + MISRA C:2004) -- out of scope for the Rust gate. Family
projects live under `3rdparty/` as manually-wired submodules (R10).