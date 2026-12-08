# Entry (this workspace)

> The thin entry contract. OpenDIADS is the main repo; family projects under `3rdparty/` are
> submodules wired manually.

| Action | Command form |
|---|---|
| Run the local gate | `bash scripts/check.sh` (or `pixi run ci` when pixi is present) |
| Regenerate host layers | `python3 scripts/agents/agents-cli.py sync` (or `pixi run agents sync`) |
| Verify generated layers | `python3 scripts/agents/agents-cli.py check` |
| Build Rust (primary) | `pixi run cargo ...` |
| Build Rust (fallback) | `cargo ...` when pixi is unavailable (R2) |
| TS / npm (fallback lane) | `npm` / `pnpm` when a frontend surface is live |

Rules:

- The generator is the single source of host layers; never hand-edit a generated layer.
- Native cargo + npm is a first-class fallback (container builds, pixi-less environments).
- Family integration is manual; no auto-wiring of `3rdparty/*`.