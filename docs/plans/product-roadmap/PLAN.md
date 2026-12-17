# Product plan of record — OpenDIADS

> Status: **ruled; present-state reconciliation/generated views owed (D227/D250).** Altitude:
> product. The RTE execution slice lives in [`../rte-phase1/PLAN.md`](../rte-phase1/PLAN.md);
> the bytecode specs live in [`../../contracts/opendiads-bc.md`](../../contracts/opendiads-bc.md)
> (v1 frozen v1-only; D231 makes early v1 an unsupported prototype reference and v2 the sole
> mainline) and [`../../contracts/opendiads-bc-v2.md`](../../contracts/opendiads-bc-v2.md) (sole
> v2 normative home, D229). Ruling source: `.agents/memorys/decisions.md` D2 and D227-D257.
> Product/user documentation and public status surfaces are ruled by D249/D250 and remain owed.

## 1. Status card

| Field | Value |
|---|---|
| What it is | Open-source distributed industrial automation **development system** |
| Tagline | *One program. Simulator and steel.* |
| Peers | CODESYS, TwinCAT, Rockwell Studio 5000, Eclipse 4diac |
| Language split | Rust toolchain (this repo) + C89 runtime (`OpenDIADS-RTE`, separate repo) |
| Phase now | **P0/P1 execution slices landed; v2 mainline ruled, not built**; Phase 0 enablers + v1 blocker fixes precede the P1-1 D171 settled-ABI alignment, then P1-2 profile-neutral walking skeleton and P1-3 N0/M0 contract gate (plan rev 5; Batch 0: E0-2/E0-3/E0-6 + Batch 1 E0-10/E0-7/P1-3 landed, later slices not authorized) |
| Landed today | agent-governance layer, P1 Rust crates through P1-9a, RTE P0/P1, simulator/plant/steel track through Renode, contract specs (v1 frozen; v2 normative scaffold), crate map, reference profiles, plans; RTE submodule wired/pinned (S-1 resolved 2026-12-10); D227-D257 rulings incl. scheduling profiles/N0-M0 contract text (docs only, implementation/tooling owed) |

> Present-state note (D227/D231/D250): this section's rule is tightened beyond vision wording:
> present-state facts (phase/landed/unbuilt/deferred, plan status, verification) must come from
> the D227 single machine-readable source with generated/validated views rather than hand-copied
> statements; early v1 is an unsupported prototype reference and v2 is the sole mainline
> (D231). The status cards above are a manual snapshot until that source and gate are authorized.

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

**P2-1 (NEW, D56) — the cross-check, first because the exit predicate depends on it.**
A pure-Rust reference interpreter in `opendiads-sim` executes the same `.hex` as the C89 core;
the acceptance drives both in lockstep and compares pc, all 16 registers, the zero flag, the
halt flag and every signal slot after each step. Leg `p2-1-crosscheck`. Measured coverage gap
found and closed: the golden corpus has no negative immediate and no negative division, so
the first sabotage run missed sign-extension and rounding errors; a purpose-built image covers
both now, and all three semantic sabotages redden.

**P2-5 (LANDED) — the log-analysis formats.** D50's three layers, at the layer that exists
now: `.odiag` is the truth (round-trips exactly, preserves unknown kinds, streams), CSV is an
interchange exit (RFC 4180, header-checked). Leg `p2-5-formats`. The Studio UI and the MCAP
converter ride the Studio batch, as D50 scheduled them. One asymmetry is deliberate and
asserted: CSV carries kind NAMES, so an unknown kind cannot round-trip through it -- the
binary form can. Stating that beats discovering it later.

**Release records (D61, ruled at the P2 release batch, deferred to the first real release).**
No CHANGELOG exists and none is created now: the first tag has not been cut, so a directory
of empty release notes would announce a project with no releases. The SHAPE is ruled now so
the first release does not improvise it: an **index** `CHANGELOG.md` (one line per version,
linking out) plus one file per version under `docs/release-notes/`. The index stays short
forever -- that is the whole reason to prefer it over a single accumulating file, and the
in-repo evidence is decisive: of nine reference projects surveyed first-hand, nine keep some
release record (libuv's ChangeLog is 7,034 lines; MediaServo's 1,256; CppMicroServices' 1,088
-- the accumulation shape), while iceoryx2's mature CHANGELOG is only 16 lines because it is
an index into per-version files. qpc and zenoh keep a CHANGELOG that is a pointer elsewhere;
none of the nine keeps nothing. Trigger: the first `git tag` on either repo.

**P2 batches pre-staged (D51/D52; each has minted ammunition)**: FFI hardening (the
layers themselves are P1 content; P2 = F-2 cross-check + bindgen idempotence) ->
LSP+SDK face (**DEFERRED, trigger-based**: a survey found the real gap is not the LSP
protocol but that the ST AST carries no source spans -- hover and goto cannot exist without
them, and the protocol layer is only the thin last mile. The need is real but its user is not
here yet: ST programs are five lines, there is one file, and no external user exists. Reopen
when ANY of: an ST program passes ~50 lines, P3 Studio opens, or a first external user asks.
Until then nothing is built) -> Renode CI cross-target (prerequisites ride this batch: ports shims +
the platform.yaml schema) -> log-analysis face (converter/API first; the UI rides the
Studio batch) -> compiler track (LD/FBD/SFC via IL linearisation, D15/D20; ST compiles
DIRECT and does not route through IL -- D15 says so, and the pipeline doc shows
ST -> HalProgram direct) -> Studio shell -> release batch
(crates.io publish + the D46 version-alignment discipline). The licence-or-abandon
compliance adjudication rides the P2 OPENING batch (D52 -- it decides the P3 split).
**RESOLVED (D55):** no conformance claim + a machine-checked subset, landed as the
`gjb-subset` leg. P3 therefore splits into FOUR tracks (61499 / CNC / fusion / physical-sim),
not five; the compliance track became a code-quality gate rather than a phase.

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

#### P1 batches (D54, D51 discipline: each batch leaves the workspace compilable and gated)

Ten batch SLOTS, P1-0 .. P1-9, two of them split into a gateable half and a manual half
(P1-8a/b, P1-9a/b) so twelve rows carry ten slots. Status marks (2026-12-14): ✅ landed and gated; ✋ a manual leg, closed by a signed run record and
never by a green leg. Every gateable row is ✅; the two manual rows are the only open ones. Ordering follows the dependency DAG above, with two
deliberate reorderings:
the bindgen toolchain lands FIRST because `rte-sys` cannot exist without libclang (measured:
this host has none, and the pixi default environment does not declare one), and `ports/linux`
moves ahead of the deploy leg it serves (D24: the deploy leg needs the shim, not the reverse).

| Batch | Content | Gate leg | Sabotage that reddens it |
|---|---|---|---|
| **P1-0** ✅ | FFI toolchain: `ffi` feature + `ffi-spike` env, `clang`/`libclang`, `LIBCLANG_PATH` published by activation | `p1-preflight` | remove `ffi` from the env → LIBCLANG_PATH unset |
| **P1-1** ✅ | `opendiads-bytecode`: constants from the contract + ASCII-hex image decode (the `.hex` reader no other row owns) | `p1-1-bytecode` | change one opcode constant → header/contract/crate triple disagrees |
| **P1-2** ✅ | `opendiads-rte-sys`: bindgen 0.73.2+ (`--formatter=none`), generation script, **and the C89 library compile+link** (`cc` build-dep over the submodule) | `p1-2-bindgen` | hand-edit one generated line → the second generation differs |
| **P1-3** ✅ | `opendiads-rte`: safe wrapper (offset reads, D38/D23) | `p1-3-wrapper` | read `ctx.pc` at the wrong offset → g001 (has JMP/JZ) diverges |
| **P1-4** ✅ | `opendiads-st` front end: lexer/parser/AST/type-check | `p1-4-st-frontend` | a malformed ST file must produce a line:column error, not a panic |
| **P1-5** ✅ | `opendiads-st` codegen: AST -> bytecode. The lowering rules are normative in `docs/contracts/st-subset-v1.md` (written before the code, per the panel's finding that unfixed rules make "same bytes" either a fit or a permanent red) | `p1-5-codegen` | rename one ST identifier → byte diff vs g001 |
| **P1-6** ✅ | `opendiads-sim` + `opendiads-diag` + **the D35 ring in the C89 core** (it exists nowhere today) | `p1-6-sim-ring` | truncate the ring to zero slots → the drain finds nothing |
| **P1-7** ✅ | `opendiads-cli` + `project.yaml` (D31 five fields/five rules) — **build AND run** (the draft left `run` unowned) | `p1-7-cli` | omit `target.runtime` → the validator names the field |
| **P1-8a** ✅ | `ports/linux` shim — gateable half | `p1-8a-shim` | drop `-pedantic` → the C89 compile still passes but the flag check reds |
| **P1-8b** ✋ | deploy leg — HUMAN-IN-THE-LOOP, **not gateable** | *(manual)* | n/a — closed by a signed run record, never by a green leg |
| **P1-9a** ✅ | `opendiads-dap-adapter` — DAP breakpoint over a running VM | `p1-9a-dap` | clear the breakpoint table → the hit never fires |
| **P1-9b** ✋ | `opendiads-modbus` — HUMAN-IN-THE-LOOP against real hardware | *(manual)* | n/a — same |

Ten gateable legs plus two manual rows. The manual rows are named as manual on purpose: a
hardware predicate cannot be observed red-then-green, and pretending otherwise is how a
green gate starts lying.
**Three technical bindings the split depends on — measured, not assumed:**

1. **bindgen must be >= 0.73.2 with `--formatter=none`.** Version 0.69.5 emits `extern "C" {}`,
   which edition 2024 rejects with nine `extern blocks must be unsafe` errors — and this
   workspace is `edition = "2024"` (`Cargo.toml:14`). 0.73.2 emits `unsafe extern "C" {}` and
   compiles clean; the C-derived identifiers then need
   `#![allow(non_camel_case_types, non_snake_case, non_upper_case_globals)]` so the gate's
   `-D warnings` stays green. `--formatter=none` is mandatory: with rustfmt on PATH the output
   is 6972 bytes, without it 5165 — the byte count is NOT an invariant, idempotence is.
2. **`deny.toml` + the `cargo-deny` leg land with P1-2**, the first crate with a real
   dependency graph. D16's trigger condition ("the first dependency-adding change") finally
   fires there; `Cargo.lock` is committed from P1-1 onward.
3. **The `.hex` corpus has an undocumented trailing space per line** (`asm.c` emits `"%02x "`
   unconditionally; `cat -A` shows it). Whichever crate decodes or re-emits `.hex` must treat
   that as the format, not as noise — an acceptance that is byte-exact on an undocumented
   format is a trap for the Rust emitter. P1-1 owns the decoder and documents the shape.

**The P1 exit predicate, as it actually runs** (`scripts/gate-p1-exit.sh`, leg `p1-exit`):
```bash
bash scripts/gate-p1-exit.sh
#   ok   p1-exit build: built examples/g001/src/g001.st -> examples/g001/build/g001_if_while.hex
#   ok   p1-exit artifact present (9 lines)
#   ok   p1-exit artifact is byte-identical to the C-side golden
#   ok   p1-exit run: signals: [0, 0, 0, 0, 0, 0, 0, 0]
#   MANUAL p1-exit deploy: needs one Linux controller + a ruled transport (P1-8b)
```
Two of the exit's three verbs are gate-able and both pass. The third is a `MANUAL` line, not
a pass: the deploy leg needs hardware and a transport that no ruling has chosen yet, so
labeling it green would be the one thing the gate cannot check.

The byte-identity step is the strongest claim the phase can make: the ST compiled by the
Rust toolchain and the hand-written C assembler produce the SAME image, checksum included.

**A note on three stale details this block used to carry** (corrected 2026-12-10): it named
`examples/g001/out/` where the CLI writes `build/`, it passed `--image` where the verb takes
`--project`, and it invoked a `deploy` verb that does not exist. Those are the defects a
never-executed predicate accumulates; running it once is what found them.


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

**P1 exit acceptance**: the exit is reached at **P1-9**; P1-10 onward (DAP/Modbus) is
post-exit hardening and adds nothing to the exit predicate. The command block above is the
predicate; its ticket is D54 and its executable form lands with P1-8 (repair note below).

### P2 — contract alignment

The T-2 three layers (bc/rte-sys/rte) are P1 content (the P1 exit runs the sim and
DAP on them; D52 homing); P2 hardens them: cross-check against the reference repo in
place (F-2) + bindgen idempotence (D54 -- D38 itself is the ABI ruling and does not state it). Thinnest LSP layer: ST
hover/goto/diagnostic (F-5) -- the D46 SDK dev face. Cross-target golden (x86 vs STM32) once hardware or Renode CI
exists (R-5; D39 tier-2 -- QEMU is out of the mainline).

**Exit**: bidirectional golden frames pass; the same `.hex` produces identical output from
two independent implementations.

**LANDED as a runnable command (D62)**: `bash scripts/gate-p2-exit.sh`, leg `p2-exit`. Both
directions are asserted, because the word "bidirectional" had no definition and TWO readings
turned out to be intended:
- **C -> Rust**: the assembler's bytes decode, re-encode to an identical token stream
  (including the header-on-one-line shape), and reach the same signal state in the reference.
- **Rust -> C**: an image BUILT BY the Rust toolchain loads in the C library and reaches the
  state its source implies -- the SDK user's actual path, which a golden-only suite cannot
  see, since every golden is C-authored.
The leg was observed red from an opcode change (7 failures), a header-shape regression (5
failures), and a bad checksum in the Rust emitter -- the last one reddening the Rust->C half
while the lockstep half stayed green, which is the proof the two clauses are independent.

### P3 — distributed, then motion

61499 application/resource/device mapping, real zenoh transport, cross-node clock sync.
Then CNC motion migration to C89. The MISRA/GJB question is settled (D55): no conformance
claim, and the structural subset is already gate-enforced rather than deferred to a phase.

**Exit**: two nodes, one signal, one golden proving cross-node determinism. And a
motion track that runs G-code on the same VM. A conformance determination, if it is ever
wanted, is a purchase plus a standard-text reading, not a phase exit.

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
| 2 | ~~MISRA/GJB: licence purchased, or the compliance gate dropped?~~ | RESOLVED (D55): neither -- no claim is made, and the checkable subset is a gate leg |
| 3 | Trademark classes 9 / 42 (whitepaper 1.2) | no |
| 4 | MCU scope | resolved: executes programs, no management/network/hot update (D17) | no |

## 10. Evidence standard

Every claim in the present-state pages must cite either a file and line, or a command that
passes. Where a claim cannot be evidenced it is labelled as speculation and kept off the
present-state page (section 2).