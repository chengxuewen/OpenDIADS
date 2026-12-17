# L2 — Design Rationale

> Ruling sync (D227-D251): D229 makes the versioned contracts the sole normative text and this
> rationale informative; D231 makes v2 the sole mainline and v1 an unsupported prototype
> reference; D232 uses one C89 core for simulator and steel; D242 treats bytecode/compiler inputs
> as untrusted with strict validation/limits; D244 keeps language standards at L1; D247 requires
> the layered verification baseline; D251 schedules contract-first slices via the dependency DAG.

> Status: design rationale. Explains why the bytecode contract exists; it does not restate
> the normative bytes. v1 bytes live in [`../../contracts/opendiads-bc.md`](../../contracts/opendiads-bc.md)
> (frozen, D201); v2 normative direction lives in
> [`../../contracts/opendiads-bc-v2.md`](../../contracts/opendiads-bc-v2.md).

## 1. Why a bytecode contract at all

OpenDIADS is two repositories: this Rust toolchain, and a separate C89 runtime core
(`OpenDIADS-RTE`). The toolchain emits; the runtime executes. Between them must sit a
format that neither side owns unilaterally.

Without a frozen format, every change on one side is a silent break on the other. The
contract pins the bytes *before either side exists*, so the first header is transcribed,
not invented.

## 2. The hub position

The contract is the hub of the five-layer split. Dependency direction is one-way:

```
L1 toolchain -> L2 contract -> L3 runtime
```

- L1 reads the contract to know what bytes to emit.
- L3 reads the contract to know what bytes to accept.
- L1 never knows L3 exists; L3 never knows L1 exists. Each only sees L2.

This is the same "one public header" discipline the reference corpus uses (`qpc.h`,
`unity.h`). The value is the *shape* — a single frozen interface between independent
halves — not the reference projects' lines.

## 3. Single source of authority

The contract is the only place that states the normative values: header layout, opcode
numbers, instruction encoding, loader rules. v1 values stay frozen in the v1 contract; v2
values live only in the separate v2 contract (D201), never appended to v1. The design docs
here explain and justify those values; they never restate them as a second copy.

If a design doc and the contract disagree, the contract wins. This is rule T-1: never two
hand-written copies of the same bytes. A copy that drifts is a bug that compiles fine.

## 4. Why the split is priced in, not free

Two build systems (C89 CMake + Rust cargo), two gate sets, one shared byte format. This is
accepted cost, not an accident: the alternative (one repo, one build) would collapse the
two independent implementations that make the format testable.

The gate that protects this: the `.hex` golden is regenerated from `.asm` and diffed. A
drifted assembler and a stale checked-in image both go red. That is the proof the format
has not silently moved.