# Crate Map — the Rust workspace inventory (L1→L5)

> Ruling sync (D227-D251): D229 makes contracts normative and architecture/crate docs
> informative; D231 keeps v1 as an unsupported prototype reference and v2 as sole mainline;
> D232 makes the C89 core the product simulator/steel engine and demotes Rust Interp to test
> oracle; D234/D221 set core lifecycle/zeroing boundaries; D238-D242 add gateway/security/
> safety/privacy/input obligations at host/L5; D244 keeps host protocol adapters at L5; D248/
> D250 doc/user surfaces; D251 slice DAG with D171 alignment first. D249 packaging metadata/
> crate metadata/CMake install-export and supply-chain work remains owed.

> Status: design doc. The crate map exists before code; current landed subsets and gate
> state are recorded in `.agents/memorys/status.md` and the phase plans (P1 crates through
> P1-9a have landed). Every crate name here is frozen at creation time (a crate that has
> not landed yet may still adjust its name in a minted note, never by silent drift).
> v2 core/contract additions (D157-D226) are ruled direction and remain implementation
> owed behind explicit approval; D171 minimal ABI alignment is the first slice.
> Layer roles: see `docs/architecture.md` (five-layer map). This file is the inventory.

## 1. The full crate map

| Layer | Crate | What | Ruling anchor |
|---|---|---|---|
| L1 toolchain | `opendiads-st` | ST → bytecode (the only P1 frontend) | D9/D12, roadmap §6 |
| L1 toolchain | `opendiads-il` | IL frontend/lineariser (internal IR; user-facing never) | D12/D15/D20 |
| L1 toolchain | `opendiads-ld` | LD → IL (P2+) | D12/D15 |
| L1 toolchain | `opendiads-fbd` | FBD → IL (P2+) | D12/D15 |
| L1 toolchain | `opendiads-sfc` | SFC → IL (P2+) | D12/D15 |
| L1 toolchain | `opendiads-gcode` | G-code frontend (CNC group, P3 per D42) | roadmap, D42 |
| L1 toolchain | `opendiads-bytecode` | bytecode contract's Rust face: constants + byte emission + bindgen idempotence baseline (reads `docs/contracts/opendiads-bc.md`; the name self-documents on crates.io -- the bc.h/ODI_BC_* family stays internal identifiers) | T-2 layer 1, V38 naming |
| L2/L3 runtime | `opendiads-rte-sys` | generated raw FFI binding `opendiads_bc.h` (bindgen-generated, never hand-written — T-1) | T-2 layer 2 |
| L2/L3 runtime | `opendiads-rte` | safe wrapper (ctx direct field access = offset reads, D38) | T-2 layer 3 |
| L2/L3 runtime | `opendiads-sim` | simulator persona (P1 exit: golden harness early form → sim host crate); P2+ tiers: Renode backend (steel-tier CI; Renode's own Linux-boot demos verified this session -- our shim builds ride it P2+) + host-side process models (D39) + the D49 depth tiers: signal (P2) -> motion (P3, D42 twin) -> physical/visual (P3+, VisiaEngine family route -- Rust+wgpu dual-end, glTF model library as data) | M4, roadmap, D39 |
| L5 host | `opendiads-dap-adapter` | DAP control plane for Theia/IDE tier | D34 |
| L5 host | `opendiads-diag` | diagnostics + drain + analysis: ring drain (.odiag own format = truth), err/ctx post-mortem reads, audit trail (D37), MCAP/CSV export converters, analysis read/subscribe/replay API for the Studio face (D50) | V14, D32/D35/D37, D50 |
| L5 host | `opendiads-agent` | agent extension (P3: the supervisor face rides the fusion track, D44/D45) | AGENTS.md repo role, D44 |
| L5 host | `opendiads-runtime-client` | runtime client extension -- the SDK command face: deploy/pause/resume/force over the D44 bridge (P2 with the SDK batch, D46) | AGENTS.md repo role, D46 |
| L5 host | `opendiads-amw-zenoh` | zenoh-backed AMW extension | AGENTS.md repo role |
| L5 host | `opendiads-modbus` | Modbus protocol extension | AGENTS.md repo role |
| L5 host | `opendiads-hart` | HART protocol extension (P3: field-protocol track) | AGENTS.md repo role |
| L4a deploy | `opendiads-cli` | the build/run/deploy verbs' host (the D52 DAG node; the P1 exit's first two commands' producer) | D52 |
| L4a deploy | (deploy-artifact tools; names ruled with the P1-exit toolchain verbs) | binding dehydrator (yaml → const array), image packaging | V5, backlog J |

## 2. Naming and placement discipline

- `opendiads-<domain>` lowercase hyphenated; one crate per language / per protocol / per persona.
- L5 extensions are each their own crate under `crates/` (host README ruling).
- Dependency edges: every compiler crate depends on `opendiads-bytecode`; `opendiads-rte-sys`
  depends on bindgen + the header (bind, never mirror — T-1); `opendiads-rte` wraps
  `rte-sys`; L5 crates stay independent of each other.
- The SDK is dual-surface (D46): C via the RTE repo's three CMake consumption modes,
  Rust via crates.io, dev tooling via DAP/LSP-speaking extensions; the version-alignment
  discipline (bc.h contract x crate semver x image magic) is law, details at the P2
  release batch.
- Cross-platform hosting (Linux/macOS/Windows; Android/iOS are class-A host targets, not D24 shim ports): the Rust wrapper layer needs
  **zero change** per platform — each platform is a D24 shim (`ports/<plat>/plat.c`,
  compile-time-selected; depth per D75: `ports/arm-cm/none/gnu/` for bare metal, one level for
  an OS-backed port) plus a bindgen run under that platform's toolchain.
- `opendiads-diag` naming note: "diag" over "log" because the crate's face is the
  diagnostics triple (err read, ctx post-mortem, ring events) plus the audit trail,
  with logging as one sub-face (V14 drain).

## 3. Verification

```bash
# crate-name drift check (C0): every crates/*/Cargo.toml name appears in this map
for d in crates/*/; do
  n=$(grep -m1 '^name' "$d/Cargo.toml" | cut -d'"' -f2)
  grep -q "$n" docs/modules/crates.md || echo "UNMAPPED: $n"
done
```

Red/green observed at first `crates/` landing; until then the map is the authoritative
pre-code inventory.
