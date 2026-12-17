# L3 — Design Rationale

> Status: design rationale. Explains why the runtime is split from the toolchain, and why
> the T-2 invariant holds. Synchronized with v2 rulings through D257: caller/host ownership,
> exact-pair ABI/context boundaries, core-enforced initialization/lifecycle and the C89
> representation/no-heap contract are recorded in `docs/architecture.md`,
> `docs/contracts/opendiads-bc-v2.md` and the D-ledger; implementation is owed.

> **D227-D251 ruling sync (2026-12-17, informative; implementation owed):** D229 fixes
> versioned contracts as sole normative text, decisions as rationale/history, architecture as
> informative and header/bindings as checked projections; D231 makes v2 the sole mainline and
> early v1 an unsupported prototype reference; D232 makes simulator and steel execute the same
> C89 core (Rust Interp test-only); D234 keeps storage host-owned and makes core-owned lifecycle
> zeroing mandatory after validation (v1 fail-closed fix owed); D228 keeps main-repo Apache-2.0
> and RTE/vendored C89 MIT; D238-D242 place threat modeling, key/session, safety-stop, privacy
> and untrusted-input boundaries in host/port/gateway while the core stays security-agnostic;
> D244 keeps the C89 core standards-neutral; D247 defines the verification tiers and D251 the
> dependency-DAG walking-skeleton slice order. **D254-D257 (2026-12-17):** one logical
> execution model with explicit per-VM profile U (unified core scheduler mainline) or P
> (preemptive OS preserving D135); profile-neutral image/task table; per-VM profile in D204
> manifest; multi-VM 4a/4b (4c deferred); U native-block strict bounded/checkpoint+RTA
> admission; scheduling/profile fields owned by platform.yaml/deployment.yaml schema owner
> (backlog L/H), no parallel schema; N0/M0 contract text frozen in v2 contract and
> deployment-config-v1, P1-3 gate/header/layout/tests owed. No code/header/binding/script
> changed here.

## 1. Why a separate C89 runtime

The toolchain is Rust; the runtime core is C89. Why not one language?

- **C89 is the portable substrate.** The runtime must run on toolchains with no Rust, no
  build system, no OS — microcontrollers. C89 is the floor.
- **The two halves evolve independently.** The contract freezes the bytes; once frozen, the
  Rust emitter and the C89 executor are free to evolve on opposite sides.

This mirrors the reference design's split (Rust toolchain emitting, C runtime executing), but the
reason is our own: the C89 core is the thing that must be portable.

## 2. The T-2 invariant

**No file-scope mutable state in the C runtime.** Every byte of VM state lives behind an
`odi_vm_ctx *` that the caller owns. Why:

- **Multiple VM instances per process.** The signal-table shape and the register file must
  not be global, or two VMs cannot coexist.
- **No hidden init order.** A global would impose an initialization order across
  translation units; the ctx pointer makes it explicit.
- **Thread-safety by construction.** No global means no global lock, no race on init.

Any patch that introduces a file-scope `static` mutable variable is a defect by definition.
The over-arching rule: if a function touches VM state, it takes a ctx.

v2 rulings refine ownership without adding hidden state: D198 makes the frozen `odi_vm_ctx`
a read-only execution-state view with all mutation through core APIs and callers owning
image/signal/register/control storage lifetime; D200 appends one `odi_runtime *` link to a
separately versioned exact-pair struct (control block, snapshot, per-task state/epoch links);
D218 moves authoritative per-task state/progress into caller/host-owned `odi_task_state`;
D191/D207 keep audit storage/keys/durability host/gateway-owned while the core stays
crypto-free/security-agnostic; D211 adds an independent hardware safety supervisor outside
the RT core for real outputs; D221 makes v2 load/init/reload/reset zero valid caller-owned
state (signals/registers/snapshot pool/readback/execution/task state) before arming rather
than pre-zeroing by the host; D222 requires supported C89 targets to satisfy an explicit
32-bit binary two's-complement/no-trap representation contract checked by compile-time/init
assertions and centralized bit-pattern/64-bit helpers; D224 keeps numeric faults strict
fail-fast with typed validation at loader/API boundaries; D223 puts standard FB/native-block
instance state in explicit image/caller-owned regions and bounds CALL/RET to image-local
frames (native block registry is build-time static, no runtime loading). No dynamic
allocation/heap or OS call enters the core RT path (D102/D143/D173/D215 seam only).

## 3. Why `switch` dispatch, not function pointers

The VM dispatches with a `switch` on opcode, plus a nested `switch` on the `ARI`
sub-selector. Why:

- **GJB-compliant.** The standard forbids function-pointer arrays; a switch is the portable
  idiom.
- **No relocations at load.** A jump table of addresses would need relocation; a switch
  compiles to a jump table in the compiler's control.
- **Debuggable.** A switch is steppable and settable in a debugger without symbol games.

The cost: adding an opcode means editing the switch. That cost is accepted; v1 is small
(7) and frozen (D201); v2 adds typed/REAL/TIME/LTIME/constant/extension opcodes and the
D223 standard-FB/timer/counter/edge operations plus bounded image-local CALL/RET, with exact
v2 opcode encodings/IDs fixed in the v2 contract/header before implementation (D30/D160/D162/
D223) — the switch grows with them.

## 4. Why the runtime owns the capability table

L5 extensions (modbus, hart, zenoh, agent) need to know what the runtime can do without
linking to runtime internals. The runtime publishes a capability table; L5 reads it and
declares what it needs. This keeps L5 free of reverse dependencies on L3 internals (T-2
spirit: one-way dependency).

The table's architecture-level content was dissolved (2026-12-09) into the ctx interface;
v2 replaces that sketch with the D171 exact-pair ABI, D198 read-only ctx view/API-only
mutation, D200 `odi_runtime`/`odi_task_state` links, D190 control-block accessors, D192
`odi_runtime_caps`, D219 debug snapshot/API surface and D223 native-block/static registry
interfaces. The concrete v2 C structs/functions/opcode tables remain header/contract work
(D171 alignment first) and are tracked under the D226 traceability ledger.