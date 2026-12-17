# OpenDIADS

**Open Distributed Industrial Automation Development System** <!-- c1:allow:trigger --> (开源分布式工业自动化开发系统)

> *One program. Simulator and steel.*

OpenDIADS is an open-source, code-first, modular development system for distributed industrial
automation. Write -> compile -> debug -> simulate -> deploy -> run across the full lifecycle, for
single controllers, distributed control systems, and multi-device applications.

Peers: CODESYS, TwinCAT, Rockwell Studio 5000, Eclipse 4diac (IEC 61499).

## Differentiators

1. **Open source** -- main repo Apache-2.0; `OpenDIADS-RTE`/vendored C89 remains MIT (D228).
2. **Code-first** -- projects live in git as text, not a proprietary binary format plus GUI config.
3. **Modular** -- each component is independently consumable; the host substrate (ModuKit) is replaceable.

## Repositories

| Project | Role | Language |
|---|---|---|
| **OpenDIADS** (this repo) | Rust toolchain + host extensions | Rust |
| **OpenDIADS-RTE** | C89 runtime core; written to a machine-checked GJB/MISRA subset, no conformance claim (D55) | C89 |
| **ModuKit** | Plugin host -- how modules run | Rust |
| **OmniLet** | Multi-end light-app container -- HMI | Rust + TypeScript |
| **MediaServo** | Real-time media platform | Rust |

Family projects live under `3rdparty/` as manually-wired submodules.

## Status

Early product. The C89 runtime core runs one program on x86 and on a Cortex-M3 under Renode; the
Rust toolchain has an ST-to-bytecode path with a simulator and a DAP debugger, and the plant/steel
track has landed through a manual Renode run (D233 steel/Renode gate leg and CI job remain owed).
Early v1 is an unsupported prototype reference; **v2 is the sole mainline** (D231). The task
scheduler and the v2 runtime rules are ruled and not yet written; the fourth review queue
(25/25, D227-D251) and follow-up adjudications D252-D257 are closed as docs-only rulings whose
implementation/tooling is owed. The D251 v2-runtime plan exists (rev 5, drafted/reviewed);
Batch 0 foundations landed: E0-3 strict tri-state gate, E0-2 traceability ledger/view,
E0-6 contract-sync gate + Phase 1 v2 contract sections, Batch 1 E0-10 D242 runtime-limits
contract/shared input fixture corpus and E0-7 threat model/verification baseline + hermetic
runner/nightly skeleton and P1-3 N0/M0 scheduling contract gate/C0 fixtures (pinned CI
provisioning/artifacts, C0 gate self-tests, `docs/traceability.md`); remaining slices await
explicit approval: Phase 0 enablers plus
v1 blocker fixes come first, then P1-1 D171
settled-ABI alignment as the first ABI slice, P1-2 walking skeleton (profile-neutral), and P1-3
N0/M0 scheduling contract gate. D254-D257 adopt execution profiles U/P (U mainline, P preserves
D135), multi-VM 4a/4b (4c deferred), strict U native-block admission, and platform/deployment
scheduling schema ownership; N0/M0 contract text is frozen in `docs/contracts/opendiads-bc-v2.md`
and `docs/contracts/deployment-config-v1.md`; P1-3 N0/M0 consistency gate/C0 fixtures landed,
while header/layout/validators/tests remain owed.
Three committed v1 code defects remain open (D80 bound, pause clearing, register block zeroing).
Under D232 the product simulator and steel target will run the same C89 core via a safe wrapper
and the Rust interpreter is test-only (refactor/tests owed).

## Getting started

Architecture, contracts and design docs are indexed in [`docs/README.md`](docs/README.md).
Quick local checks:

```bash
bash scripts/check.sh                # local gate (single source; CI mirrors it)
python3 scripts/agents/agents-cli.py sync   # regenerate host layers
```

Build with pixi (`pixi run cargo ...`) or the native fallback (`cargo ...`).

## Help, contributors and governance

User/contributor documentation and community files are ruled in D249/D250 and remain owed; until
those land, start from [`docs/README.md`](docs/README.md) and the maintainer-governance tree
under `.agents/`; `CONTRIBUTING.md` and the other D249 community files are owed. Release/versioning
and supply-chain policy is ruled in D249; the first public release requires separate explicit approval.

## License

Main repository Apache-2.0 (see [`LICENSE`](LICENSE)); `OpenDIADS-RTE` and vendored C89 components
remain MIT with attribution/NOTICE updates owed per D228 (see [`NOTICE`](NOTICE)).
