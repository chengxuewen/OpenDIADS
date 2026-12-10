# Product plan of record — OpenDIADS

> Status: **ruled, not started.** Altitude: product. The RTE execution slice lives in
> [`../rte-phase1/PLAN.md`](../rte-phase1/PLAN.md); the bytecode spec lives in
> [`../../contracts/opendiads-bc.md`](../../contracts/opendiads-bc.md).
> Ruling source: `.agents/memorys/decisions.md` D2.

## 1. Status card

| Field | Value |
|---|---|
| What it is | Open-source distributed industrial automation **development system** |
| Tagline | *One program. Simulator and steel.* |
| Peers | CODESYS, TwinCAT, Rockwell Studio 5000, Eclipse 4diac |
| Language split | Rust toolchain (this repo) + C89 runtime (`OpenDIADS-RTE`, separate repo) |
| Phase now | **P0, blocked**: the RTE submodule is not wired (S-1 manual) |
| Landed today | agent-governance layer, contract spec (D26-D47 patched), crate map, reference profiles (7), this plan, RTE Phase-1 plan |

## 2. Positioning (F-3 = C)

Delivery order is fixed: **low-level runtime and toolchain first.** Distributed
capability is a published commitment on a later phase, never a present-state claim.

This splits the story in two, and the split is a discipline, not a slide:

| Page | Says | Check |
|---|---|---|
| **Present state** | only what is implemented and gated today | every claim names a command that proves it |
| **Vision** | why "Distributed" is in the name | marked as roadmap, with the phase number that delivers it |

**The rule**: a reader of the present-state page must never be able to find a capability
there that has no passing gate. If a capability has no gate, it belongs on the vision page.
Without this rule, option C degrades into option B with better manners.

## 3. What this project is not

From the whitepaper section 2.2, unchanged:

- **Not HMI / visualisation.** That is OmniLet. This project supplies data, not pictures.
- **Not a packaging / installer product.** Container images are a deployment concern.
- **Not IT operations.** No log aggregation, no CI/CD platform, no server monitoring.

Adding any of the three would make the peer comparison dishonest: none of CODESYS /
TwinCAT / Studio 5000 wins on those either.

## 4. Relationship to the reference projects

The reference implementations (`weftik`, `AUDESYS` — the same lineage before and after a
rename) are **read-only reference, never ported** (F-2).

| Fact | Value |
|---|---|
| Reference shape | 24-25 Rust crates, ~38,700 LOC, 826 `#[test]` |
| Reference strength | soft PLC + CNC compilers, HAL signals, scan-cycle engine |
| Reference weakness | 61499 mapping, cross-node transport, fleet management (design only) |
| What we take | nothing at the source level |
| What we reuse | concepts, and their golden-frame discipline |

Evidence note: the reference projects have **no** `bindgen` / `cbindgen` / `extern "C"` anywhere in
their crates. Their debugger talks to the runtime over UDS IPC, not FFI. So the FFI story
in this project (T-2) is new ground, not a port.

## 5. Scenarios, and what each one actually forces

A scenario does not create requirements; its constraints do. Sorted by how much of the
codebase must exist before the scenario is honest:

| # | Scenario | What it forces | Reference coverage |
|---|---|---|---|
| 1 | **Soft PLC / industrial control** | deterministic scan cycle, hot swap without losing a cycle, bit-level I/O mapping | complete |
| 2 | **Measurement and data acquisition** | high-rate sampling, timestamp consistency, float precision | partial (signals exist; rate and time base undefined) |
| 3 | **CNC machining** | 1 ms RT tier, trapezoid / S-curve, look-ahead buffer, homing, soft limits, backlash | motion planner + axis group skeleton; interpolation and tool compensation not seen |
| 4 | **Robotics control** | multi-node coordination, motion planning, sensor fusion, 61499 event orchestration | design only (D79 + robotics spec) |
| 5 | **HMI / SCADA** | not our job; supply data + an alarm model | contract only |
| 6 | **Distributed / multi-machine / fleet** | cross-device clock sync, causal tracing, application/resource/device mapping | zenoh transport marked skeleton in its own crate description |

The uncomfortable fact this table states: reference strength sits entirely in rows 1-2, while
the differentiating narrative sits in rows 3-6. So the phase plan below is ordered by
**what can be proven**, not by what is most exciting.

## 6. Capability map against the five layers

| # | Layer | Where it lives | Status |
|---|---|---|---|
| L1 | Toolchain (5 IEC compilers + G-code + DAP) | this repo, `crates/` | not started; the reference project has the algorithms |
| L2 | **Bytecode contract** (`opendiads_bc.h`) | RTE repo, frozen surface | spec written; header blocked on S-1 |
| L3 | Runtime core (C89) | RTE repo | not started; C89-first (F-1=B) |
| L4a | Linux / edge full runtime | RTE + this repo | not started |
| L4b | MCU / RTOS minimal runtime | RTE repo | last; may degrade to protocol bridge |
| L5 | Host extensions (modbus, hart, zenoh, agent; hub ported under docs/modules/hub) | this repo, `crates/` | not started |

**Net new work is three things**: the contract, the CLI/project model, and the distributed
layer. Everything else is re-derivation from the reference project's algorithms. That is why the
marginal cost of this product sits in **redefining boundaries**, not in rewriting logic.

## 7. Phase plan

Each phase names its exit criterion as a command, because a phase without one is a mood.

### P0 — one vertical slice (current)

| Item | Ruling |
|---|---|
| Bytecode contract frozen (7 opcodes, 4-byte fixed instructions) | R-1, R-6, T-4 |
| C89 VM, `switch` dispatch, no file-scope mutable state | R-7, T-2 |
| C89 assembler, no other language in the RTE repo | R-4 |
| Four golden frames: control flow, signal read/write, multi-pass, checksum-negative | R-3, R-10, D32/D33 |
| Three-part gate: strict C89 compile, byte diff, opcode budget | R-2 |
| Compliance probe recorded, not gated | R-11 |

**Exit**: `OpenDIADS-RTE` builds under `-std=c89 -pedantic -Werror`, all four goldens pass
(g001 control flow, g002 signal read/write, g003 multi-pass, gneg checksum negative),
`check.sh` is green. Nothing else.

**P0 batches (D51, gate+batch discipline)**:
| Batch | Content | Acceptance |
|---|---|---|
| P0-0 | S-1 wiring — TWO separate maintainer actions (D53): (a) first push = the six-file compliance skeleton (prepared at rte-phase1/skeleton/: README/LICENSE-MIT/.gitignore/SECURITY/CMake stub/docs pointer + ports scaffold); (b) `git submodule add` = its own adjudication per the standing rule, never automatic; main repo references no subrepo path before the gitlink | submodule resolves; subrepo holds the skeleton commits |
| P0-1 | Header transcription (T3+T4 types folded, D38 one-include; the CURRENT spec incl. D26-D38 patches + D47 error table) | `grep -c ODI_BC_OP_ == 7`; error zones present |
| P0-2 | VM + sched + hal (T5-T7; D32 pass boundary, D33 six MUSTs, D36 breakpoint table) | c89 -Werror compile of all three |
| P0-3 | Assembler + four goldens (T8-T10b; §8a grammar verbatim) | regen-diff byte-exact x4; g003 registers-survive; gneg rejects at load |
| P0-4 | Three-part gate + CMake (T11+T12) | `bash check.sh` green |
| P0-5 | Compliance probe page (T13; cppcheck+gcov record) | page exists with negative results recorded |

**S-1 idle track (D52, licensed while the submodule pends)**: the ST compiler's
header-free front end (lexer/parser/AST/type-check), the project.yaml validator (D31's
five rules need no header), CLI scaffolding, and a spec-derived stub header for
opendiads-bytecode/bindgen that is diffed against the real header in one command at wiring
time (T-3's anti-mirror ruling intact: the stub is a transcription artifact, never a
second normative source). The single point's dead time becomes the block-period

**DONE (first idle-track output, D53)**: the six-file skeleton + ports scaffold is prepared at `docs/plans/rte-phase1/skeleton/` — the maintainer's copy-and-push payload, ready.
capacity.

**P2 batches pre-staged (D51/D52; each has minted ammunition)**: FFI hardening (the
layers themselves are P1 content; P2 = F-2 cross-check + bindgen idempotence) ->
LSP+SDK face -> Renode CI cross-target (prerequisites ride this batch: ports shims +
the platform.yaml schema) -> log-analysis face (converter/API first; the UI rides the
Studio batch) -> compiler track (LD/FBD/SFC via IL linearisation; the IL crate's P1
membership recorded: ST lowers through IL, D15) -> Studio shell -> release batch
(crates.io publish + the D46 version-alignment discipline). The licence-or-abandon
compliance adjudication rides the P2 OPENING batch (D52 -- it decides the P3 split).
P3 batches split at gate opening (61499 / CNC / fusion / physical-sim / compliance).

### P1 — the toolchain becomes usable

Compilers land in `crates/` as `opendiads-*` (R9). `project.yaml` single file with an
`includes` hook (F-4). CLI verbs `build` / `run`. DAP debugging against a running VM.
Modbus on real hardware.

**Exit**: an engineer compiles ST from `project.yaml`, runs it on the simulator, and
deploys the same bytecode to one Linux controller — without touching git internals.
(The simulator persona is ruled D24/M4: same C89 core in a Rust host, never its own
engine; early-P1 form = the golden harness, P1-exit form = `opendiads-sim` host crates.
The minimal diagnostics face lands with the sim: the D35 ring + the V14 drain to
text/JSON -- `opendiads-diag` rides the same batch.)

#### P1 dependency DAG (the execution map for the first post-S-1 session)

```text
S-1 (submodule wired) ──> RTE T3 bc.h ──> T4 types ──> T5 vm ──> T6 sched ──> T7 hal ──> T8 asm ──> T9/T10 goldens ──> T11 check ──> T12 CMake ──> T13 probe   [P0 vertical slice]
                                     |
                                     +--> opendiads-bytecode / rte-sys / rte crates (T-2 three layers; bindgen binds bc.h)
                                     +--> opendiads-st (ST compiler, reads project.yaml D31)
                                     +--> opendiads-sim (golden harness -> sim host; ring D35 + diag drain V14 ride along)
                                     +--> opendiads-dap-adapter (DAP control plane; binds the same rte wrapper)
                                     +--> opendiads-modbus on real hardware (P1 last leg)
                                     +--> opendiads-cli (the build/run/deploy verbs' host; D52)
                                     +--> ports/linux shim (D24 -- the Linux deploy needs it; D52)
CLI verbs build/run (F-4 shell) knit the crates into the P1 exit flow; the deploy leg
is human-in-the-loop (hardware provisioning).
```

**P1 exit acceptance (executable)**:
```bash
opendiads build            # compiles ST from project.yaml -> .hex (exit 0, artifact exists)
opendiads run              # runs the .hex on the sim host crates (the P1-exit form)
opendiads deploy           # deploys the same .hex to one Linux controller
                           # HUMAN-IN-THE-LOOP (D52): the deploy leg needs the ports/linux
                           # shim node below + real hardware provisioned -- flag before the leg
```
P0 exit acceptance lives in `../rte-phase1/PLAN.md` acceptance commands (already executable). P2/P3 exits
gain their command blocks when those phases open (the same C0 discipline applied forward).

#### P1 batches (V42, D51 discipline: each batch leaves the workspace compilable and gated)

Nine batches. Ordering follows the dependency DAG above, with two deliberate reorderings:
the bindgen toolchain lands FIRST because `rte-sys` cannot exist without libclang (measured:
this host has none, and the pixi default environment does not declare one), and `ports/linux`
moves ahead of the deploy leg it serves (D24: the deploy leg needs the shim, not the reverse).

| Batch | Content | Acceptance (executable) |
|---|---|---|
| **P1-0** | The FFI toolchain: a `ffi` feature + `ffi-spike` environment carrying `clang`, `libclang`; `LIBCLANG_PATH` set through that environment's activation | `pixi run -e ffi-spike bash -c 'test -f "$LIBCLANG_PATH/libclang.so" -o -f "$LIBCLANG_PATH/libclang-cpp.so" '`; a scratch `bindgen` run over the real header exits 0 |
| **P1-1** | `opendiads-bytecode` (constants + byte emission, reads the contract) | every `ODI_BC_OP_*` value equals the header's; emitted bytes for g001 reproduce the checked-in `.hex` exactly |
| **P1-2** | `opendiads-rte-sys`: bindgen-generated raw FFI, never hand-written (T-1) | bindgen idempotence (D38): two consecutive generations byte-identical; the crate compiles |
| **P1-3** | `opendiads-rte`: safe wrapper (ctx field access as offset reads, D38) | the wrapper loads g002's image and reproduces its `.expected` signal array in an integration test |
| **P1-4** | `opendiads-st`: lexer/parser/AST/type-check (the D52 idle-track front end, now a crate) | a valid ST subset file parses to an AST; a malformed one reports a line:column diagnostic, with both cases as tests |
| **P1-5** | `opendiads-st` codegen: AST -> bytecode, no IL in this path (D15: ST compiles direct) | ST equivalent of g001 compiles to the SAME bytes as the checked-in `.hex` -- the strongest possible compiler test |
| **P1-6** | `opendiads-sim` + `opendiads-diag` (D24: the same C89 core in a Rust host; D35 ring + V14 drain) | `opendiads run`-equivalent entry runs a pass and drains one ring record to text |
| **P1-7** | `opendiads-cli` + `project.yaml` (D31 five fields, five rules) | `opendiads build` reads a five-field manifest and emits a `.hex`; an invalid manifest fails with the offending field named |
| **P1-8** | `ports/linux` shim (D24) + the deploy leg | the shim builds under `-std=c89 -pedantic -Werror`; `opendiads deploy` reaches one Linux controller (HUMAN-IN-THE-LOOP, D52) |
| **P1-9** | `opendiads-dap-adapter` + `opendiads-modbus` | DAP breakpoint hit against a running VM (D36 acceptance); a Modbus read against real hardware |

Two batches carry a hard prerequisite that is already satisfied and must not be re-derived:

- **P1-2 requires nothing this repo lacks.** Measured this session: `bindgen` run over
  `opendiads_bc.h` with the conda `libclang` produces 6,972 bytes of stable output, the
  `odi_vm_ctx` struct lands with all eleven fields in ABI order, all seven opcode constants
  and the error codes come through, three consecutive generations are byte-identical, and
  the generated file compiles as Rust. The only trap: `bindgen-cli` installs to
  `~/.cargo/bin`, which is NOT on the pixi PATH -- the gate must prepend it explicitly.
- **Gate commands under pixi use `bash -c`, never `bash -lc`.** A login shell sources
  `/etc/profile`, resets PATH, and silently discards the environment activation -- the
  probe manufactures its own false negative (PIT-5, measured here).

**P1 exit acceptance** (unchanged from the exit definition above, restated as the nine
batches make it concrete): `opendiads build` -> `opendiads run` -> `opendiads deploy`, with
no git internals touched by the engineer. The deploy leg flags human-in-the-loop.

### P2 — contract alignment

The T-2 three layers (bc/rte-sys/rte) are P1 content (the P1 exit runs the sim and
DAP on them; D52 homing); P2 hardens them: cross-check against the reference repo in
place (F-2) + bindgen idempotence (the D38 acceptance). Thinnest LSP layer: ST
hover/goto/diagnostic (F-5) -- the D46 SDK dev face. Cross-target golden (x86 vs STM32) once hardware or Renode CI
exists (R-5; D39 tier-2 -- QEMU is out of the mainline).

**Exit**: bidirectional golden frames pass; the same `.hex` produces identical output from
two independent implementations.

### P3 — distributed, then compliance

61499 application/resource/device mapping, real zenoh transport, cross-node clock sync.
Then CNC motion migration to C89 and the MISRA/GJB compliance gate.

**Exit**: two nodes, one signal, one golden proving cross-node determinism. And a
compliance gate that is either real (a licensed tool) or explicitly abandoned.

## 8. Where the risk actually is

| Risk | Severity | Why it bites |
|---|---|---|
| The builder is an AI agent across session boundaries (no community precedent; the PIT ledger proves the failure classes already occur) | **High** | Mitigated by the governance layer (memory files, C0 negative proof, per-batch acceptance) -- but it is the largest unproven assumption; each batch's acceptance command is the session-continuity anchor |
| No calendar forcing function (scope-only gates cannot force descoping) | Medium | Batch acceptance commands are the de-facto cadence; a per-batch "ship or trim" rule may be minted at P1 opening |
| Misplaced ambition | **High** | Rows 4-6 of section 5 are the narrative but not the code. Selling the platform before P1 exists is the failure mode. |
| Bytecode contract drift | **High** | One byte of layout drift breaks both sides. Mitigated by two implementations + goldens, not by discipline. |
| Compliance gate empty | **High** | `cppcheck` 1.90 does not implement MISRA C:2004. R-11 records a negative result honestly. |
| Two build systems, two gate sets | Medium | C89 CMake + Rust cargo, forever. Accepted, priced in. |
| "Simulator and steel" is only true if one VM runs both | Medium | If the simulator ever gets its own engine, the tagline becomes marketing. |

## 9. Still open

| # | Question | Blocking? |
|---|---|---|
| 1 | `odi_vm_ctx` layout | resolved: register file is a pointer to a caller-provided array (D23) | no |
| 2 | MISRA/GJB: licence purchased, or the compliance gate dropped? | no, but decides P3's shape |
| 3 | Trademark classes 9 / 42 (whitepaper 1.2) | no |
| 4 | MCU scope | resolved: executes programs, no management/network/hot update (D17) | no |

## 10. Evidence standard

Every claim in the present-state pages must cite either a file and line, or a command that
passes. Where a claim cannot be evidenced it is labelled as speculation and kept off the
present-state page (section 2).