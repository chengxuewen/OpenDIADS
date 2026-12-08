# OpenDIADS

**Open Distributed Industrial Automation Development System** <!-- c1:allow:trigger --> (开源分布式工业自动化开发系统)

> *One program. Simulator and steel.*

OpenDIADS is an open-source, code-first, modular development system for distributed industrial
automation. Write -> compile -> debug -> simulate -> deploy -> run across the full lifecycle, for
single controllers, distributed control systems, and multi-device applications.

Peers: CODESYS, TwinCAT, Rockwell Studio 5000, Eclipse 4diac (IEC 61499).

## Differentiators

1. **Open source** -- Apache-2.0. Every peer above is closed and commercial.
2. **Code-first** -- projects live in git as text, not a proprietary binary format plus GUI config.
3. **Modular** -- each component is independently consumable; the host substrate (ModuKit) is replaceable.

## Repositories

| Project | Role | Language |
|---|---|---|
| **OpenDIADS** (this repo) | Rust toolchain + host extensions | Rust |
| **OpenDIADS-RTE** | C89 runtime core (GJB 5369 + MISRA C:2004) | C89 |
| **ModuKit** | Plugin host -- how modules run | Rust |
| **OmniLet** | Multi-end light-app container -- HMI | Rust + TypeScript |
| **MediaServo** | Real-time media platform | Rust |

Family projects live under `3rdparty/` as manually-wired submodules.

## Status

Pre-product: the agent-governance layer is the first landed asset. Product code has not started.
See `.agents/memorys/status.md` (loaded every turn) and the plan of record
`docs/plans/agent-governance-port/PLAN.md`.

## Getting started

```bash
bash scripts/check.sh                # local gate (single source; CI mirrors it)
python3 scripts/agents/agents-cli.py sync   # regenerate host layers
```

Build with pixi (`pixi run cargo ...`) or the native fallback (`cargo ...`).

## License

Apache-2.0 (see `LICENSE`).