# The OpenDIADS bytecode contract (Phase 1)

> Status: **Phase 1 spec, normative for v1 (D229).** The header landed in P0-1 (`2ee52c3`)
> and the runtime, assembler, and goldens in P0-2..P0-5. Per D229 this document is the v1
> normative contract; `OpenDIADS-RTE/include/opendiads_bc.h` and generated bindings are
> projections checked against it, and contract/header mismatches are open defects rather
> than a second source of truth. The earlier T-3 'header wins' wording is superseded by D229;
> provisional v2 pointers and the per-feature 'IMPLEMENTED' cleanup remain owed.
>
> Authority chain: this spec -> `OpenDIADS-RTE/include/opendiads_bc.h` -> generated Rust
> constants. Never two hand-written copies (T-1).
>
> Product status (D231): this v1 contract remains frozen/normative for the v1 format only, but
> early v1 is an unsupported prototype reference, not a maintained support line; v2 is the sole
> mainline and the cleanup prompt is tracked as backlog item R (first v2 end-to-end mainline gate
> or before first public release). D228 keeps main-repo licensing Apache-2.0 while
> `OpenDIADS-RTE`/vendored C89 stays MIT with attribution/NOTICE updates owed. D242 untrusted
> input/loader validation and D229 contract-sync requirements remain rules for any v1-facing
> test/loader maintenance, not new v1 features.
>
> Implementation order (D171, 2026-12-15; D200, 2026-12-15): before any D143-D170 implementation
> slice lands, one minimal alignment updates the settled ABI pieces (leading `struct_size`/`abi_version`,
> D200 ctx layout with one appended `odi_runtime *` and exact new 32/64-bit ctx/runtime layout
> table, existing error codes, 32/64-bit layout assertions, regenerated bindings and
> vendored copy/pin chain) and clears stale normative sentences already settled by existing
> rulings; unsettled v2 fields are not declared in the header until ruled. Thereafter each ruling
> that touches this surface updates contract, header, bindings and tests in the same change.
>
> D201 version boundary (2026-12-15): this file is frozen as the **v1-only** contract.
> The complete v2 byte-level/runtime contract lives in [`opendiads-bc-v2.md`](opendiads-bc-v2.md);
> v2 additions embedded below are provisional pointers only and for v2 the v2 contract wins.
> Image/runtime version 1 maps to this file; version 2 maps to the v2 contract; v3 opens another file.
>
> Scope discipline (R-1): <= 8 opcodes, Structured Text subset = assignment / four
> arithmetic / comparison / if / while, signals via an in-process array. No 61499, no
> network, no floating-point exception semantics. Out of scope -> stop and re-adjudicate.

## 1. Why this file exists

`opendiads_bc.h` is the only interface between the Rust toolchain and the C89 runtime
(whitepaper section 5). It is the single point of failure: one byte of layout drift breaks
everything. This spec pins the bytes before either side exists, so that the first header
is transcribed, not invented.

## 2. Byte order and types (invariant, R-5)

- **All multi-byte integers are little-endian.** The assembler packs them byte by byte
  (`>>` and `0xFF`), the VM unpacks the same way. Host byte order is never consulted.
- Fixed-width types come from `types.h` with compile-time width assertions, following the
  whitepaper section 4.3 substitution table (`typedef char assert_x[(cond)?1:-1];`).
- 64-bit values (D175): `odi_u64` and `odi_i64` are pure C89 two-word types (two `odi_u32`
  fields, `lo` then `hi`, 8 bytes, 4-byte alignment, low word first); no `long long`,
  `<stdint.h>` or compiler extension is used in the header/core; arithmetic uses explicit core
  helpers with unsigned intermediates and two's-complement wrap; serialized values store the
  low word then the high word (little-endian bytes).

## 3. Image layout

```
offset  size  field
------  ----  ------------------------------------------------
0       2     magic         0x4F 0x44  ("OD")
2       1     version       0x01
3       1     reserved      0x00  (loader rejects any non-zero value)
4       4     code_len      u32 LE, byte length of the code segment
8       4     code_sum      u32 LE, FNV-1a 32-bit over the code segment
12      n     code          code_len bytes of fixed-width instructions
```

- `code_len` MUST be a non-zero multiple of 4. The loader rejects anything else
  (no partial instruction, no trailing garbage), caps the segment at **65535 instructions
  (262140 code bytes)** and rejects overflowing header/length arithmetic with
  `ODI_BC_ERR_LOAD_SIZE` at 0x8A (D159/D187); 0x8B-0x8F remain reserved. `pc` and jump targets stay 16-bit; an image
  needing more needs a new instruction/pointer version.
- `code_sum` is FNV-1a 32-bit: offset basis `2166136261`, prime `16777619`, applied to every
  code byte in order. It detects truncation and accidental edits, not adversaries.
- Version discipline: a loader MUST refuse a version it does not implement. Version 1 is the
  only version this spec defines.

**v2 image layout additions (D160/D184, 2026-12-15)**: v2 adds whole-image checksum `image_sum`
(u32 FNV-1a 32; exact header offset fixed in the v2 header spec) computed over all v2 image
bytes from header through image end -- header fields, code, constant table, variable/task tables
and extension records -- with the `image_sum` field itself excluded/placeholder; the loader verifies
it before decoding any section (mismatch uses a dedicated D158 load error); v1 keeps `code_sum`
over the code segment only. The v2 header also carries `const_off u32`, `const_len u32`,
`const_count u32` (LE) describing a read-only 32-bit constant table (alignment 4;
`const_len == const_count*4` overflow-safe; in-bounds/non-overlapping with other sections;
`const_count <= 65536`; port declared capacity may be lower and over-capacity is rejected).
Entries are raw 32-bit LE bit patterns (DINT/TIME/REAL bits; LTIME uses two adjacent entries lo
then hi); `LOADK` is 4 bytes: opcode byte + destination register byte + `idx16` LE, with the
opcode ID in D30 0xC0-0xDF assigned in the v2 opcode spec; loader checks destination <16 and
index < const_count (both words for LTIME pair); constants stay immutable at runtime. The same
v2 header also carries the D188 extension descriptor `ext_off u32/ext_len u32/ext_count u32`
(LE): 4-byte aligned, overflow-safe bounds, no section overlap, covered by `image_sum`; strict
8-byte-header TLV records sorted unique tag u16/flags=0/reserved=0/length u32 (>=8, multiple of
4), unknown or undeclared-vendor extensions rejected, variable type descriptors checked.

## 4. Machine model

| Item | Value |
|---|---|
| Registers | 16, `r0`..`r15`, each `i32` |
| Register file | lives in `odi_vm_ctx`, never in file-scope mutable state (T-2) |
| Signals | host-owned in-process array; the image carries **no** signal table. (D123: image format v2 will add a VARIABLE table, which names the slots of that array with a name, a type and an index; the array itself stays host-owned and outside the image.) |
| Signal reference | 8-bit index into that array (`SIG` instruction, section 6) |
| Program counter | instruction index (not byte offset) |
| Zero flag `Z` | single flag, written by `CMP` only |
| Halt | `HALT` opcode, or `pc` leaving `[0, code_len/4)` |
| Iteration | `odi_vm_step` executes one instruction; no recursion (GJB 5369) |
| `err` | single-value error enum, latch (D32): first fault freezes the ctx |
| `halted` | pass-boundary flag (D32) |
| Breakpoint table | 8-slot u16 pc table in ctx, host-written (D36); after a hit, a resume or single step executes one step before the same breakpoint can fire again (D142) |
| Pause flag | ctx flag; a paused VM stops at the next step boundary, not the pass boundary (D96, withdrawing D36's sentence) |
| Context layout | D157 header (`u32 struct_size`@0 + `u32 abi_version`@4) applies only to pointer-passed public ABI structs (ctx, control block, future public option/request structs); each struct publishes an exact `(abi_version, struct_size)` compatibility table: newer library accepts listed old pairs (prefix read, optional absent fields default, missing required rejected), any unlisted/unknown/newer/larger/misaligned pair rejected with ABI error (D176); serialized/storage/embedded structures (`odi_ring_record`, `odi_ring`, `odi_u64`/`odi_i64`) are excluded and keep their own format/value rules (D156, D175); caller initializes both header fields, validation precedes field reads, rejection leaves state unmodified; D200 supersedes the D157 ctx sizes: the v2 ctx keeps this D157 header and fields, appends one `odi_runtime *runtime` pointer, and publishes exact new 32/64-bit sizes/offsets in the D171 layout table; runtime links (control block, input snapshot, per-task state/epoch) live in the separately versioned `odi_runtime` exact-pair struct; headerless v1 ctx is served only by explicit legacy v1 entries, never as a D176 pair; cross-width FFI out of scope (D38, D136, D157, D176, D200) |
| Wide constants (v2) | Image v2 carries a read-only 32-bit little-endian constant table with header descriptor `const_off/const_len/const_count` (alignment 4, len==count*4 overflow-safe, in-bounds/no-overlap, count<=65536, port capacity checked); entries hold raw bit patterns (DINT/TIME/REAL; LTIME uses two adjacent entries lo/hi); `LOADK` is 4 bytes: opcode + rd + idx16 LE (opcode ID in D30 0xC0-0xDF v2 opcode spec), loader checks reg<16 and index<const_count (both words for LTIME pair), plus register-operand compare path; instructions stay 4 bytes, pc/jump 16-bit, D159 cap unchanged; whole-image `image_sum` (D184) covers header/code/constants/variable/task/extensions and is verified before parsing; v1 stays i16-limited with code_sum (D160, D184) |
| Thread synchronization | Core-port seam is the dedicated header `opendiads_sync.h`: port-supplied 32-bit atomic load/store (plus needed RMW), memory barrier, and short critical-section enter/exit; D177 control-state protocol: each task has a packed 32-bit atomic control/status word and the control block has an atomic controller stop/request word; each step does atomic loads with no lock, while multi-field transitions (fault latch, stop cause, breakpoint table), host accessors, task accounting and ring writes take the short critical section (release detail writes before setting status bit; acquire after seeing it), one 32-bit signal slot takes the atomic word; the core calls no OS and never includes `opendiads_plat.h`; `opendiads_sync.h` is the single D24 exception; a normative field-access table (task-private/atomic/short-section, owners, call sites, bit allocation) is owed before core use (D143, D173, D177) |
| Diagnostic ring | One shared ring; every write and snapshot copy takes the port's short critical section (D143); the scheduler, host bus-fault writer and task threads may write; one global order (D144) |
| API ownership / read-only view | `odi_vm_ctx` remains the public read-only execution-state view in the D200 layout (D157 header/fields plus appended `odi_runtime *`; exact new sizes/offsets fixed in the D171 table; D38/D136/D157/D176/D200); host/debugger reads direct offsets or const accessors; all writes (load/step/pass reset/breakpoint/pause/scheduler/control-block/accessor/release) only through core APIs; every entry defensively validates pointers, exact (abi_version,struct_size) pair (legacy headerless v1 structures are served only through explicit legacy v1 entry adapters, never as D176 pairs; D200), bp_count<=8, code_len multiple/range/<=D159 cap/header consistency, pc range, loaded/armed state and task/index/caps, returning D187 errors with no deref/OOB and rejected load un-armed/no partial writes. Caller owns image bytes, signal array, 16-entry register block, ctx/runtime, control block, snapshot buffers, task state/stacks, valid from load through run/stop/reload/D179 join-timeout/teardown; core allocates/frees/copies none (T-2 no heap); bindings encode ownership/borrowing (Rust wrapper owns image/regs/signals); no opaque handle in v2, same-process malicious writes remain D100/D191 trust-domain; direct execution-state writes deprecated/forbidden, debug offset reads kept; tests/API/contracts owed (D38, D125, D157, D179, D190, D198) |
| Control block | Public fixed-layout struct under D176 (leading struct_size/abi_version exact pair): 64-bit `odi_u64` tick (D180), controller stop/request atomic word (D177), stop cause/status, reset_cause + boot_token/boot_epoch (port/init-filled, D197), dropped-write count u32, 256-bit force-mask bitmap (8 x u32 atomic), forced values for 256 signals (1KB; >256 future ABI pair), reserved zero; one host-owned block per controller reachable through the ctx's D200 runtime pointer (control block attached to `odi_runtime`; D145/D176/D200); host allocates/zero-initializes/initializes header/attaches before run, block outlives run/stop/same-power-cycle reload/join-timeout (D179); reload keeps force/tick while per-task counters clear (D111/D168/D180), power cycle/reset clears via init/reset. Core accessor/mutator API in `opendiads_bc.h` (no heap/callbacks/varargs, u8 D187 status): init/reset/validate, tick get/advance, force mask/value/dropped-count set/get/clear, stop request/status/cause set/get, D131 task count/period/priority/instruction count/pause/counters/identity getters, host/port release reporting (D149); every call self-synchronizes via D143/D173 seam (short section/atomic, 64-bit pairs consistent), thread-safe, short section never spans a VM step/pass, no host callback, outputs only on success; NULL allowed only legacy v1 single-program mode not using v2 features, NULL/invalid/unsupported pair rejected with D187 ABI error and never dereferenced (D131, D145, D178, D180, D190) |
| Force filtering | Core `SIG dir=1` write atomically loads the control block's force-mask word via `opendiads_sync.h`: marked bit discards the write and increments dropped-write count (atomic/short section), unmarked writes the live slot atomically; host writes forced value + release barrier before setting mark bit, overlays forced values to all forced slots before input snapshot and before egress/stop, and clears mark on release; every attempted write counts (D118, D130, D153, D174, D178) |
| Stop join deadline | Normal zero/safe-value fill and final port write run only after every task thread has joined; a join-deadline timeout leaves the controller stopped, records a dedicated timeout cause, performs no host safe-value/zero fill, no final port write and no readback, holds runtime memory/control block/stacks until reset/process exit, and hands outputs to the port outer watchdog/safe state hook (port/hardware owns safe state); never kills a thread mid-code; real-output OS ports must provide the hook and declare its safe state/time bound (D148, D179) |
| Task counters | Core task layer owns all per-task counters as `odi_u32` saturating (stop at 0xFFFFFFFF, no wrap): releases, busy skips, pause skips, stuck/no-progress, overrun/starvation, per-pass instruction count, dispatch mark, events_raised/coalesced/discarded (D194); stored in core state/control-block fields per D176/D177/D190, readable only through D190 accessors (latest published snapshot); host never parses image task table. Release-report API (host/port timer/tick, task-index validated, D187 errors) executes under D143/D173 seam: atomically increments releases and applies D84 busy-skip, D95/D111 pause-skip, D116/D129 stuck/starved/overrun and ready/pending updates in dispatch-consistent order; same-boundary releases priority then task-table order D115/D172; duplicate reports ordinary releases; stopped/not-loaded rejected no counter change. Executing task keeps local per-pass instruction count (D80/D132 local bound), publishes delta/absolute under seam at dispatch/slice boundary (bare metal), pass end, pause/fault/stop, each tick boundary while running, and when release/accessor sets publish-request bit (next step boundary); dispatch writes mark; per-pass count/mark reset at pass boundary. Accessor granularity bounded by current step/slice/native-block window (D114). Reload resets all counters/marks/events/publish state via core reset path (D111), stop preserves for post-mortem until reload (D119/D120), power cycle/control-block reset clears (D190/D168); host tick schedule/late-tick/skipped-tick counts stay host-owned (D109/D149/D195) |
| Event input boundary | Input-image boundary snapshot: host finishes input/bus update, takes snapshot and publishes the boundary; event task reads that boundary's snapshot (D150); OS ports publish once per controller tick boundary (D174). Event latch (D194): each event task has one `pending` bit (D177 reserved bit or D176 event-state field) plus events_raised/events_coalesced/events_discarded counters (D149/D190 accessors); raise when not ready/running/paused sets pending or coalesces if set (events_coalesced++), raise while ready/running/paused (incl paused) only increments events_discarded, no payload/no queue; all updates via D143/D173 seam. Boundary order: bus copy+force -> snapshot publish -> atomically consume pending per task-table order: not-ready task clears pending and gets one event release; already ready/running/paused (incl same-boundary period release) clears pending and counts discard; same-boundary period+event yields one ready (dispatch priority then table order D115). Changes detected before snapshot latch to that boundary; raises after snapshot latch to next boundary. Reload clears pending/counters (D111), pause retains nothing/resume no replay, stopped raises rejected/ignored, power cycle/reset clears; event carries no data (D112) |
| Tick count | One controller-wide tick count as 64-bit `odi_u64` in the host-owned control block (start 0 at controller boot; reload does not reset it; power cycle/reset starts 0); a single host/port tick authority increments it under the short critical section per declared tick boundary (per-task OS timers only release tasks, each release stamped with the current tick at report time); all readers (timers/program accessors, release reporter, diagnostic/ring stamp, host accessor) copy the lo/hi pair under the short critical section via `opendiads_sync.h` so no torn read occurs; same-tick releases ordered by priority then task-table order; late/skip/stuck accounting per D84/D109/D116/D149; no tick field in `odi_vm_ctx` (D133 amended, D151, D180) |
| OS-port I/O frame scope | Each task snapshots inputs at its release from the latest published tick input boundary (D174) and writes live outputs (per-task I/O semantics); no default controller-wide input/output frame or global tick barrier; coherent cross-task/bus frames use the D140 program handshake or an explicit sync signal; bare metal keeps one tick snapshot (D152, D174) |
| Privileged operations / security gateway | High-privilege operations (force mark/value set/clear, program variable write, pause/resume/step/breakpoint modification, stop/restart requests, image reload, D165 warm update, D167 boot update/slot switch trigger, security/deployment config changes) are mediated by a host/transport security gateway; core stays security-agnostic (no crypto/OS/accounts) and exposes only D190 accessor/mutator functions. Remote/cross-process entries (DAP over TCP/WebSocket, AMW/zenoh, L4a, deployment/update tools) require authenticated principal (token/mTLS/X.509, no plaintext/hardcoded secrets), least-privilege role matrix (viewer/operator/engineer/admin per deployment config), secure channel/integrity, replay/freshness/session expiry-revocation controls, default-deny exposure; local same-process/stdio may use explicit local-trust profile; unsigned/unauthenticated simulation mode is explicit non-production flag. Every privileged op (allowed or denied) produces append-only host audit record (principal/role/session/source, action, target/before/after, time/tick, result/reason) separated from/correlated with logs; remote privileged write fail-closed if audit fails; secrets never logged; D167 boot verification stays port/bootloader-owned. Gateway interface/config schema/role matrix/audit impl/tests owed (D37/D100/D191). |
| Host I/O and stop order | Per cycle: bus input copy -> force overlay over all forced slots (inputs and outputs; force wins D37/D118/D178) -> snapshot/boundary -> tasks -> host re-checks forced values before bus egress per D140/D152. On OS ports the cycle boundary is the controller tick (D151, D174), with no task barrier: host publishes one tick-indexed input boundary, tasks snapshot latest published boundary at release, host egress reads live outputs at tick end (partial frame possible D100; coherent frames use D140/D154); bus refresh cadence declared by port/persona. At stop: quiesce bus input copy and output egress -> stop/join (D148) -> zero unforced/hold forced (D130) and port writes/holds final state once -> only status/fault records after; protocol persona exposes quiesce hooks (D153). On join-timeout branch (D179): no safe-value/zero fill, no final port write/readback, record timeout, invoke port outer watchdog/safe-state hook, hold runtime memory until reset |
| Multi-slot frame handshake | One 32-bit odd/even sequence slot beside payload (seqlock, D154/D185); init payload->barrier->even seq (0/documented even)->barrier before exposure; writer acquires exclusive logical writer, odd seq (release/barrier), payload writes, barrier, even seq (release); reader loads even (acquire), barrier, copies payload, barrier, re-reads same even else retries finite declared budget and returns explicit unavailable/stale on exhaustion (no infinite spin, never blocks writer); one logical writer per frame, multiple producers serialize whole update under D143 short section/host lock; writer update short/non-blocking; per-frame ABA proof required (<2^31 complete updates between reader's two seq loads), otherwise use optional 64-bit sequence (two slots) or explicit per-bus toggle/ack; host output image remains D140 owed (D154, D185) |
| Bus status slots | Versioned host/deployment manifest (deployment.yaml/platform.yaml or referenced bus-manifest file, not image; schema: bus/device id, persona/protocol, slot indices/direction, mandatory per-bus status/heartbeat word + optional per-slave/group slots, refresh period us/controller ticks, stale threshold ticks/refresh periods, heartbeat encoding, fault/substitute values, ODI_RING_BUS record config; unknown schema rejected). Host validator checks uniqueness/no-overlap/range/direction, image variable table, D192 caps (<=256 slots, LTIME=2), D163 capacity, D189 readback/safe rules, non-forceability, and emits a compact D176 leading-struct_size/abi_version slot/direction table passed as extra v2 load parameter; core never parses YAML/protocol, mechanically validates table range/overlap/direction and rejects program SIG/variable-table writes to read-only status slots with D187 errors (empty/absent table allowed no-bus images). Host/protocol sole writer; program reads snapshot; status/heartbeat/inputs written in bus copy before tick boundary snapshot (D153/D174). u32 heartbeat increments mod 2^32 per successful refresh; liveness via change/modulo-delta/bus refresh sequence, not equality; first refresh stale/not-ready; reset sets initial value/stale; stale threshold in controller ticks (D180 u64 delta, D175 helpers) sets stale/fault bits and persona fault/substitute behavior + ODI_RING_BUS record; recovery per persona declaration. Persona README declares refresh/heartbeat/stale/fault/ring; schema/validator/table/helper/tests owed (D139, D141, D155, D193) |
| Diagnostic ring record v2 | Fixed 32-byte self-describing v2 record, little-endian, 4-byte alignment: seq odi_u64 lo@0/hi@4; tick odi_u64 lo@8/hi@12; task_id u16@16 (0 host/controller/no task, 1.. task); kind u8@18; error_domain u8@19; status u8@20; version u8@21=0x02; record_size u16@22=32; payload_a u32@24; payload_b u32@28; unused bits zero. Ring descriptor carries format_version=2/record_size=32 and counters written/overwritten; overwrite-oldest; snapshot under D144 short section returns chronological newest window (up to max) plus returned count, window oldest_seq/newest_seq, truncated (max omission), overwritten (global capacity evictions); per-reader loss = sequence gap from its last_seq to oldest surviving seq; v1 16-byte record handled by adapter, unknown version/size rejected; kinds append-only (PASS_BEGIN 1/PASS_END 2/FAULT 3/BUS 4 + stop-without-fault kind table), per-kind payload map in header/contract; readers/FFI/logs/MCAP migrate by version (D156, D186) |
| OS priority mapping | Different IEC priorities: lossless strict order, one distinct OS level per IEC priority, no collapse, loader rejects unrepresentable image (D146). Equal IEC priorities: peers share one OS priority level and rotate by OS time slicing/round-robin with OS-defined order (D172, amending D146/D147 for OS ports); bare metal keeps cyclic task-table order at slice ends (D147); ports declare time-slice/peer support, and a port without shared-level time slicing supplies a declared equivalent turn mechanism or rejects equal-priority-peers images with a load error |
| Variable types (v2 image) | BOOL 0x01, INT 0x02, DINT 0x03, REAL 0x04, TIME 0x05, LTIME 0x06 (D188 type codes; 0x00/0x07-0x7F reserved; 0x80-0xEF standard structured/extensions; 0xF0-0xFF vendor); one 4-byte slot each except LTIME two adjacent 4-byte slots / 8-byte variable (lo then hi per D175); TIME unsigned 32-bit ms 0..~49.7 days; LTIME unsigned 64-bit ns 0..~584 years; literals out of range compile errors; LTIME pair/range/alignment/overlap checked at load; shared LTIME signal accesses copy both words under the D143/D173 short critical section via `opendiads_sync.h` (D182); bus transfer uses D154 handshake; 64-bit values are pure C89 two-word `odi_i64`/`odi_u64` with core helpers (D175); rest v3 (D137, D161 amended D181, D182, D188) |
| REAL semantics (v2) | IEEE 754 binary32 bit pattern in one 4-byte slot/existing 32-bit register, no runtime tags/banks; explicit typed opcodes in D30 0xC0-0xDF typed/constants family (exact IDs/encodings in v2 opcode spec); fixed round-to-nearest-even, no traps/exception flags, subnormals and signed zeros per IEEE; +,-,*,/ per IEEE with overflow->±Inf, invalid->canonical qNaN 0x7FC00000, sNaN treated as qNaN without trap; REAL div-by-zero yields IEEE ±Inf/NaN (not ODI_BC_ERR_DIV_ZERO); bit-preserving load/store/MOV/SIG/constant moves (D160 bits); comparisons EQ/LT/LE/GT/GE false with NaN, NE true with NaN, +0==-0; INT/DINT/BOOL↔REAL explicit conversions round-nearest-even, REAL↔BOOL nonzero/0.0/1.0 with NaN range error, REAL→INT/DINT NaN/out-of-range/Inf raises ODI_BC_ERR_REAL_RANGE (0xA5, D158); pure C89 soft-float reference normative, hardware FPU only if bit-identical with nearest-even/no FTZ/no FMA and saved/restored per task; host-float builds disable fast-math/contraction (D162, D183) |
| Capacity and RAM budget | Structural maxima fixed in contract/header: task_count u16 (max 65535), program_count/programs_per_task u16, variable_count u16 (<=256), signal slots u16 (v2 max 256; LTIME=2 slots), constant_count u32 capped <=65536 (D184 idx16), extension_count u32, task/program IDs u16, priority 0-48, ring capacity u32 host/platform-declared. Public `odi_runtime_caps` struct under D176 (leading struct_size/abi_version exact pair; fields max_tasks/max_programs_per_task/max_programs/max_variables/max_constants/max_extensions/max_signal_slots/max_ring_records plus port priority/peer capability declarations) obtained by host from platform/port config and passed to v2 load/init; core calls no port; NULL only legacy v1 load; invalid/unsupported pair or >structural values rejected with D187 ABI/arg error. Loader checks tasks/programs/variables/constants/extensions/signal slots (LTIME=2) and priority/peer rules against structural maxima and caps before arming ctx, distinct D187 zone errors; ring capacity checked by host/port/deploy against max_ring_records. Per-port measured fixed+per-item RAM table published in README/platform: fixed core/static/control block (D190 ~1KB+ forced values), optional output image, per-program ctx 48/64B, per-task (bare-metal ctx+snapshot+shared stack; OS ctx+snapshot+measured thread stack/TCB/TLS/FPU context), per signal slot 4B (LTIME 8B), per constant 4B, per extension byte, per ring record 32B (D186), protocol buffers; measured/tool-derived numbers, no ~1KB stack guess; 20KB board count replaced by formula example; host/deployment tool computes fixed+sum(per-item) from platform.yaml and rejects over-budget separately; core allocates nothing (D163, D192) |
| Runtime caps struct | `odi_runtime_caps` is a pointer-passed public ABI struct (D176 exact-pair header); host fills it from port/platform declarations and passes it to v2 load/init; it is not serialized in the image. Fields include max_tasks, max_programs_per_task, max_programs, max_variables, max_constants, max_extensions, max_signal_slots, max_ring_records and port capability declarations for D146/D172 priority/peer rules; caps values above structural maxima or invalid/NULL v2 caps are rejected with D187 errors; legacy v1 load needs no caps (D192) |
| Format extension mechanism (v2) | Strict TLV section (D164, D188): type codes 0x01-0x06 fixed standard scalars, 0x07-0x7F reserved, 0x80-0xEF standard structured/extension, 0xF0-0xFF vendor; v2 header carries `ext_off u32`, `ext_len u32`, `ext_count u32` (LE; alignment 4, overflow-safe bounds/no-overlap, counted under D184 image_sum, count/length consistent); records 4-byte aligned, strictly ascending unique tags, 8-byte header `tag u16 LE @0, flags u8 @2=0, reserved u8 @3=0, length u32 LE @4` (total bytes incl header, >=8, multiple of 4), tag 0 reserved; unknown tag/type/version and undeclared vendor extensions rejected (vendor accepted only via explicit build/port capability registry + validator; no optional-skip flag in v2); base variable rows referencing extension types require a valid implemented descriptor; payload self-contained/relative offsets only, no pointers; D30 reserved opcode families reject; loader uses D187 zone error identifiers; extension parser/registry/tests owed |
| Online change / warm update | Host/L4a-orchestrated whole-controller update with prepare/commit/abort, never persistent mixed old/new versions across tasks/programs (full cycle-preserving online change remains host/L4a feature, not v2 promise; D165/D199). Prepare while old runs validates D167 signature/version (production), D184 image_sum, D188 extensions, D192 caps, D193 bus slot table, D187 errors, task/variable/type layout compatibility vs running image, and preserve declarations; any failure/auth-audit failure rejects old image untouched (fallback stop+full reload). Commit at one controller tick/input boundary pauses new releases, quiesces/joins in-flight tasks at safe step/pass boundaries within D148 deadline, bus copy/egress/ring/control access quiesced; then swaps the whole image/code/constants/variable/task tables/state-preserve/image version epoch atomically in one short D173 seam critical section; commit boundary runs no task pass (brief pause, not cycle-preserving), new image starts next tick/input boundary, old image retained for explicit rollback/diagnosis, no per-task switch. Preserve only signal array, same-power-cycle force marks/values (D130/D168/D197), applicable control-block fields, and declared retained signal slots in a versioned D176 public struct/extension validated against new variable table (slot/type/width/LTIME pair; unknown/mismatch/overlap/range/cap rejected); all internal execution state resets (pc/regs/flags/err/halted/breakpoints/pause/per-task counters/event pending per D111/D194); no mid-pass migration; safe values/readback are stop/boot only, force/readback follow new manifest (D130/D178/D189). Pre-commit failure aborts old image/state intact; quiesce/join deadline -> D148/D179 stop-safe path, no mixed state; post-commit new-image fault follows D94 stop, no auto-rollback/ping-pong; explicit rollback via prepare/commit old image or stop+full reload authorized/audited D191. Host/bus ensures no egress/input write through switch; D191 audit logs prepare/commit/abort/rollback (principal/role/session/versions/checksum/preserve/quiesce/result, no secrets). Core provides minimal validate/swap/preserve-copy hooks and mechanical checks, no diff/symbol migration/incremental compile; hooks/declaration format/checker/version epoch/host integration/tests owed; no v1 image/opcode change |
| Multi-core reservation | v2 task table keeps core-id field: one task bound to one core at configuration, one scheduler per core, no runtime migration (D77, D79); today loader/implementation accepts core 0 only and rejects non-zero (D82, D166); future shape reserved: per-core counters/clock/ring, cross-core signal writes forbidden unless port protection declared (D78), start/stop/fault coordination/pinning by port/OS, OS owns partitioning (D102, D135, D148, D149, D151); extra descriptors via D164 extension; enabling >0 needs real target/port (D166) |
| Boot integrity / secure boot | Real hardware boots only a signed boot container (image + version/anti-rollback counter + signature) verified by port/bootloader with hardware root of trust (OTP/secure element/TPM key hash); authenticated updates write inactive slot, verify, switch with A/B last-good fallback; boot verification/load failure stays stopped in port safe state, no auto-retry, failure recorded, explicit recovery only; FNV is accidental-corruption only; core does no crypto/OS; unsigned only in explicit non-production simulation mode (D100, D138, D167) |
| Force persistence | Every cold/reset path (power-on/power loss, external/hardware reset, watchdog reset, software reset, brown-out, controller restart) clears force marks/forced values via D190 control-block reset/init and starts with no force; only explicit same-power-cycle image reload without control-block reset keeps force marks/values and continuous tick (D126/D168; per-task counters clear D111); stop holds forced outputs (D130); retained/battery/NOV-RAM ports still zero/reinit force storage on cold/reset (no persistence). Control block/D190 accessors expose port/init-provided reset_cause and boot_token/boot_epoch (unchanged on reload, changed on cold/reset; unknown/mismatch conservative clears force); host/tool compares token/cause/actual force mask on start/reconnect/periodic query, clears cached force UI/lists, requires explicit reapply via D191 gateway/audit, never auto-replays; audit logs reset-induced clear and explicit reapply; no persistent force storage v2; retained/fallback config separate ruling (D168, D197) |
| Per-signal safe value / readback | v2 manifest optional per-signal 4-byte safe value (default 0; typed bit pattern, loader validates type/range) and optional output-readback slot/reference (central slot manifest checks duplicate/overlap/range/direction); LTIME safe value/readback are mandatory 8-byte lo/hi pairs (default {0,0}; single 4-byte rejected, D182). Trusted-manifest-only (D189): host applies manifest safe values only after D167 verification/load + manifest validation (normal joined stop, post-load fault stop, post-manifest boot failure); pre-manifest boot verification/load failure uses port/hardware default safe state (never unverified manifest safe values); join-timeout branch performs no host fill/final write (D179). Normal stop writes unforced safe/zero + forced hold under one short section for LTIME pairs then port final write/hold once (D130/D153); no controller-wide instant-atomic claim, single slots atomic, multi-slot frames D154-coherent. Readback slots are dedicated host/port-written, program-read-only input status slots; excluded from force marks/overlay and safe-value targets (loader rejects such declarations); port samples actual outputs after egress/final write into readback slot/status/ring, visible at the next input boundary (no same-tick feedback); normal stop collects readback after final output write before only status/fault records; program reads readback as read-only typed input; core safety-agnostic, not safety certification (D100, D114, D130, D150, D153, D167, D169, D174, D178, D179, D182, D187, D189) |
| Fitness evidence | D104/D170 acceptance (D196): declared target profile (MCU/board, clock, wait states/cache, compiler/flags, FPU/soft-float, RTOS/bare-metal, task table periods/priorities/quantum/bound, worst interrupt load); per-task/per-program worst-case case matrix covering opcodes/worst loops/DIV, max 8-breakpoint checks, per-step bound/quantum/stop checks, dispatch/switch, declared interrupt entry/exit/nesting, REAL soft-float/conversions when used, LTIME/SIG/constant/frame paths; measure each task's longest pass with DWT_CYCCNT (check NOCYCCNT/CYCCNTENA; optional 32-bit free-running, wrap in u64 via D175/D180 helpers) or port cycle counter, >=100 repetitions/case recording min/max/median, instrumentation overhead calibrated/included; max_worst_case_time * 1.20 <= task_period_time for every task (>=20% engineering floor, stricter allowed never lower), no averaging/masking; any failure => D104 false. Linux host g001/g003 throughput reference only; Renode no timing evidence; no DWT requires port cycle counter or no v2 fitness claim; 20% margin is not formal WCET/safety certification (formal static/hybrid WCET separate). tests/perf report/validator stores commit/profile/case matrix/N/overhead/max time/period/factor/all-pass and is reproducible; target profiles/case matrix/harness/port counter owed (D104, D128 amended, D170, D196) |

Register type is `i32` in Phase 1. `f32`/`f64` registers need a tagged or banked register
file and are Phase 2.

**Signal concurrency (D28, amended by D93, D117, D135, D139 and D140)**: a pass is not an atomic window, and neither is
the set of inputs a pass observes. At tick start (bare metal; on an OS port each task copies its own
at its release, D135) the host copies the signal array into one read-only
snapshot; during a tick `SIG dir=0` reads that snapshot and `SIG dir=1` writes the live array. All
tasks running in one tick therefore see the same input set (on an OS port, a task sees the snapshot
it copied at its release). A pass that spans more than one tick
(a preempted pass may, D84) reads a different snapshot in each tick. A program that needs one input
more than once in a pass reads it once into a register. A task's own writes become visible to the
NEXT tick's snapshot — never to a concurrent pass. This is real-PLC scan sampling: inputs latch at
the tick, mid-pass changes land next tick.
The host finishes copying the bus image into the signal array before the snapshot; the latest value
wins for every signal (D139). A protocol persona reads the live output array: one 32-bit slot is a
single atomic store, a multi-slot value or related group is not; a coherent frame is the program's
handshake flag (D140).
Tasks may preempt each other at a step boundary (D93) on bare metal; on an OS port each IEC task is
an OS thread and the OS preempts (D135). That is why the
consistency lives in the snapshot and not in the pass. The core carries no OS call and no lock
**on this path** beyond the port's single-word atomic primitive accessed through `opendiads_sync.h` (D99, D143, D173); control state and
ring writes use the port's short critical section (D143). The observability ring is one shared
ring: the scheduler, the host's bus-fault writer and task threads may write; every write and every
snapshot takes the short critical section and shares one global order (D144, amending D35's
single-writer sentence).
Controller-wide control state (force marks, dropped-write count, stop request/flag/cause) lives
in one host-owned control block reachable through the D200 runtime pointer in each program
context; the host accessors of D131 stay core functions (D145, D200).
The input-image boundary (D150) is published after the host finishes input/bus updates and takes
the snapshot; an event raised between boundaries latches to the next boundary snapshot, so the
triggering change is seen neither by the already-published snapshot nor as an arbitrary live copy
at OS-port wake.
On an OS port the tasks use per-task I/O semantics (D152): each task's release snapshot contains
the inputs current then, and outputs are written live per task; there is no default
controller-wide input/output frame. A coherent frame across tasks or to a bus uses the D140
handshake or an explicit synchronization signal.
The host I/O order is fixed (D153): bus input copy, force overlay, snapshot/boundary, tasks,
egress; a stop first quiesces bus input copy and egress, then joins tasks, then zeroes unforced /
holds forced signals with one final port write, and forbids normal bus egress or input writes
afterward.
A coherent multi-slot frame uses the D154 sequence handshake: one 32-bit sequence slot odd while
payload is updated and even when stable, ordered by the D143 port seam; one writer per frame,
readers double-check an even equal sequence and retry within their budget (32-bit wrap bound
documented).

**Pass boundary (D32)**: at the start of every pass the host resets `pc=0`, `Z=0`,
`halted=0`. Registers and the signal array persist across passes — re-initialisation is
the program's own `LOAD` prefix. `err` is a latch: a faulted ctx (including the D27
watchdog timeout) executes no further pass; resuming after a fault requires the host to
re-load the image (the cold-restart lifecycle action — distinct from the per-pass
resets above).

**API face and ABI line (D38)**: `opendiads_bc.h` is the one include header — it owns the
struct declarations (`odi_vm_ctx`, `odi_ts`, `odi_signal`, the fixed-width set). The ctx
is a frozen-layout struct (frozen per pointer width: 32-bit and 64-bit tables, D136): the field list above is the ABI the debug primitives touch
directly (FFI reads `ctx->pc` as an offset read). ABI evolution is append-only — new
fields land at the tail, never reordered or removed; a reorder/removal requires a minted
decision plus a mirror-version bump. D176 limits this leading header to pointer-passed public API structs with an exact `(abi_version, struct_size)` table; serialized records and embedded value types (D156/D175) are excluded. D198 defines the frozen ctx layout as a read-only execution-state view: host/debugger read fields by offset/const accessors, but all state mutation (load/step/pass reset/breakpoint/pause/scheduler/control-block/accessor writes) goes through core APIs; every entry validates pointers, exact header pair (legacy v1 pairs accepted), bp_count<=8, code_len multiple/range/<=D159 cap, pc range, loaded/armed state and task/index bounds, returning D187 errors without deref/OOB and leaving a rejected load un-armed with no partial writes. Callers own the image buffer, signal array, register block, control block and task stacks and keep them valid through run/stop/reload/join-timeout/teardown; the core never allocates/frees/copies them and bindings encode ownership/borrowing (D198).

**Arithmetic semantics (D26, v1 baseline)**: ADD/SUB/MUL wrap in two's complement,
bit-exact on every platform (C89 implementations use unsigned intermediates). DIV
truncates toward zero (the C99 rule; closes C89's implementation-defined gap);
`INT_MIN / -1` wraps to `INT_MIN`. Division by zero is a defined fault: the loader
cannot pre-check it, so the VM sets the ctx error code `ODI_BC_ERR_DIV_ZERO` and
halts. Saturate / checked-trap policies are NOT v1: they arrive with v2 typed
operations as ARI sub-selector variants (0x10 / 0x20 segments of the 256-value byte;
4 used today) — domain-scoped per CODESYS/Simulink precedent, never a global switch.

**Time semantics (D27, v1 baseline; amended by D133/D151/D161 below)**: the core tick is **µs, u32, monotonic**,
injected by the platform shim. Timer comparisons use wrap-safe difference arithmetic
— `(i32)(now - start) >= dt` — correct across u32 epoch wrap by construction. A
single-pass watchdog halts with `ODI_BC_ERR_WATCHDOG` (error zone 0xA1+) on timeout. IEC
millisecond-domain literals are stored as milliseconds (D161: T#5s = 5000; the old
`5_000_000` microsecond example is superseded). Absolute
uptime (u64@µs) and wall-clock time are host-persona concerns; the core never sees
them.
**Amendment (D133, D151, D161, 2026-12-15)**: a timer's time is scheduler ticks, not the shim clock;
there is one controller-wide tick count in the host-owned control block, advanced by the single
host/port tick authority and read through the D143 seam by every task and program; no tick field
is appended to `odi_vm_ctx`. TIME is the unsigned 32-bit **millisecond** duration (0..~49.71 days;
`T#5s = 5000`; the earlier `5_000_000` microsecond example is superseded; D161 signed wording
superseded by D181); a literal below 0 or above the type maximum is a compile error and TIME
arithmetic wraps modulo 2^32. LTIME is an unsigned 64-bit **nanosecond** duration (0..~584.5
years; D181) added to v2 as two adjacent 4-byte slots / an 8-byte typed variable, with two
adjacent 32-bit constant-table entries or a defined 64-bit entry; v2 spec fixes alignment/order
and loader checks. Tick length stays a declared whole-microsecond platform tick (`tick_us`
non-zero); timer thresholds are computed with `odi_u64` helpers: TIME threshold
`ceil((preset_ms * 1000) / tick_us)`, LTIME threshold `ceil(preset_ns / (tick_us * 1000))`; a
 timer fires on the first tick where `elapsed_ticks >= threshold`, never early, resolution at most
one tick (preset 0 fires on first evaluated tick); elapsed output conversion uses 64-bit helpers
and keeps the low 32/64 bits of the exact conversion (wrap does not affect firing); no wall clock
enters the core.

**Ruled amendment, not implemented (D80, 2026-12-11)**: the runaway guarantee is moving from
this time budget to an **instruction count supplied by the caller**; exceeding it sets the same
`ODI_BC_ERR_WATCHDOG`. The clock rules above stand for everything else that reads a clock. The
public form was never the budget (`odi_sched_run_pass(ctx, &now, budget)`), so callers see no
signature change; until the code moves, this paragraph is the ruling and the paragraph above is
the implementation.

`shortcut: signal indices are 8-bit (max 256 signals); widen when a real project needs more.`

## 5. Opcode table (v1 base set, family-segmented per D30)


| opcode | name | C identifier | family | operands | meaning |
|---|---|---|---|---|---|
| 0x10 | `LOAD` | `ODI_BC_OP_LOAD` | data movement | `r`, `imm:i16` | `r[dest] <- imm`, sign-extended |
| 0x11 | `SIG` | `ODI_BC_OP_SIG` | data movement | `dir:u8`, `sig:u8`, `r` | `dir=0` read `r <- S[sig]`; `dir=1` write `S[sig] <- r` |
| 0x30 | `ARI` | `ODI_BC_OP_ARI` | arithmetic | `ra`, `rb`, `sub:u8` | `r[ra] <- r[ra] <op> r[rb]`; sub 0=ADD 1=SUB 2=MUL 3=DIV |
| 0x31 | `CMP` | `ODI_BC_OP_CMP` | arithmetic | `ra`, `imm:i16` | `Z <- (r[ra] == imm)`, imm sign-extended (same i16 rule as `LOAD`) |
| 0x50 | `JMP` | `ODI_BC_OP_JMP` | control flow | `target:u16` | `pc <- target` |
| 0x51 | `JZ` | `ODI_BC_OP_JZ` | control flow | `target:u16` | if `Z` then `pc <- target` |
| 0x70 | `HALT` | `ODI_BC_OP_HALT` | system | — | stop the program, mark `halted` |

The C identifier column is the gate's counting anchor (D52): leg-3 counts rows in THIS
table, not any `| 0x.. |` shape anywhere in the file.

Reserved: `0x00`-`0x0F` (the moat) and every unassigned family slot are invalid. A
loader MUST reject an unknown opcode rather than skip it.

**Numbering strategy (D30, superseding D29's map)**: every family — including the v1
seven — sits in its own 32-slot segment; numbers are family-indexed and never move
again. `0x00`-`0x0F` is the permanent moat: reserved, never used — high nibble `0x0`
means "reserved", a real opcode always has high nibble `0x1`+. Family map:
`0x10-0x2F` data movement (LOAD/SIG), `0x30-0x4F` arithmetic (ARI/CMP),
`0x50-0x6F` control flow (JMP/JZ; v2 CALL/RET joins this segment), `0x70-0x7F` system
(HALT), `0x80-0x9F` timers (v2), `0xA0-0xBF` counters/edges (v2), `0xC0-0xDF` typed
ops + constants (v2), `0xE0-0xEF` future (v3 IL carrier), `0xF0-0xFF` escape-prefix
candidate (reserved, never built until needed). Budget language is per-segment
occupancy, not a single count.

Deliberate design notes:

- Four arithmetic operations share one opcode via a sub-selector byte. This keeps the
  contract inside the 8-opcode budget without dropping the ruled "four arithmetic"
  envelope. Dispatch is a nested `switch`, which stays GJB-compliant (no function-pointer
  arrays).
- `CMP` compares against an immediate, not a register. It sets only the ZERO flag, so it
  expresses equality, not ordering: `while i <> 0` and `if x == 0` are covered by one
  opcode; `i > 0` is NOT (see section 8's erratum). Register-to-register compare is not
  needed yet. Ordered comparison waits for v2's typed-op segment (D18/D19); v1 has no
  greater-than or less-than on purpose.

## 6. Instruction encoding (fixed 4 bytes)

Every instruction is exactly 4 bytes. `asm.c` emits them; the VM bounds-checks once against
`code_len` instead of per-instruction.

| opcode | byte 0 | byte 1 | byte 2 | byte 3 |
|---|---|---|---|---|
| `LOAD` | 0x10 | dest reg | `imm` low | `imm` high |
| `SIG` | 0x11 | dir (0/1) | signal index | reg |
| `ARI` | 0x30 | `ra` | `rb` | sub-op |
| `CMP` | 0x31 | `ra` | `imm` low | `imm` high |
| `JMP` | 0x50 | target low | target high | 0x00 |
| `JZ` | 0x51 | target low | target high | 0x00 |
| `HALT` | 0x70 | 0x00 | 0x00 | 0x00 |

Rules the loader MUST enforce:

1. `code_len % 4 == 0`.
2. Every `LOAD`/`SIG`/`ARI`/`CMP` register operand is `< 16`.
3. Every `SIG` direction byte is `0` or `1`; every signal index is `< signal count`.
4. Every `JMP`/`JZ` target is `< code_len / 4`.
5. Reserved / unknown opcode -> reject.
6. Recompute the FNV-1a 32 `code_sum` over the code segment and reject on mismatch
   (D33; offset basis and prime per section 3).

`signal count` is a load API parameter, not an image field (D33): the host passes
`odi_vm_load(code, code_len, signal, signal_count)` -- the count comes from the binding
layer (V5: the deploy artifact declares it). Watchdog budget follows the same parameter
discipline.

Rule violations are load errors, not silent no-ops (no `alloc`/`free` pairing, no bare
pointers across functions; see whitepaper section 4.4). A rejected load leaves the ctx
un-entered into run state.

Error codes (D47; the normative table — previously a design-doc copy):

| Zone | Code | Identifier | Meaning |
|---|---|---|---|
| 0x80 | `ODI_BC_ERR_LOAD_ARG` | host misuse (null ctx/register block/signal) -- not a rule |
| 0x81 | `ODI_BC_ERR_LOAD_LEN` | load rule 1: `code_len` zero, not a multiple of 4, or inconsistent with the header |
| 0x82 | `ODI_BC_ERR_LOAD_REG` | load rule 2: a register operand is `>= 16` |
| 0x83 | `ODI_BC_ERR_LOAD_SIG` | load rule 3: a `SIG` direction byte is not 0/1, or an index is `>= signal_count` |
| 0x84 | `ODI_BC_ERR_LOAD_JMP` | load rule 4: a jump target is `>= code_len / 4` |
| 0x85 | `ODI_BC_ERR_LOAD_OP` | load rule 5: reserved/unknown opcode, ARI selector out of range, or non-zero padding |
| 0x86 | `ODI_BC_ERR_LOAD_SUM` | load rule 6: FNV-1a checksum mismatch (D33) |
| 0x87-0x89 | `ODI_BC_ERR_LOAD_MAGIC` / `_VER` / `_RES` | header guards: magic != "OD", version not implemented, reserved byte non-zero |
| 0x8A | `ODI_BC_ERR_LOAD_SIZE` | D159 code segment over 65535 instructions/262140 bytes or overflowing header/length arithmetic (0x8B-0x8F reserved; D187) |
| 0x90-0x9F | `ODI_BC_ERR_LOAD_TASK_*` | v2 task-table load zone: one code per task-table rule (segment/core/cross-core write/event priority/bound-quantum/OS priority capacity D146; spare) |
| 0xB0-0xBF | `ODI_BC_ERR_LOAD_VAR_*` / `_BUS_*` | v2 variable-table and bus-manifest load zone: name/index/type rules D137, status-slot duplicate/overlap/range/direction D155; spare |
| 0xC0-0xCF | `ODI_BC_ERR_API_*` | exported-ABI/host-API header and misuse errors (struct_size/abi_version D157; spare) |
| 0xD0-0xEF | reserved | future load/configuration categories |
| 0xF0-0xFF | reserved | future system/port errors |
| 0xA1 | `ODI_BC_ERR_DIV_ZERO` | runtime fault: division by zero (D26) |
| 0xA2 | `ODI_BC_ERR_INSN_BOUND` (legacy alias `ODI_BC_ERR_WATCHDOG`) | runtime fault: pass exceeded the D80 instruction-count bound (D80, D187; D27 time-watchdog meaning retired) |
| 0xA3 | `ODI_BC_ERR_OP_UNKNOWN` | runtime fault: unknown opcode at execution |
| 0xA4 | `ODI_BC_ERR_BP_FULL` | host debug API: a 9th breakpoint write is an explicit error, never a silent ignore (D36) |
| 0xA5 | `ODI_BC_ERR_REAL_RANGE` | v2 runtime fault: REAL→integer conversion with NaN/out-of-range result (D162) |

Numeric note: these values sit numerically inside D30's v2 opcode segments — the
separation is C-type-level (distinct enums, distinct operand shapes), not numeric.
Acceptance criterion (LANDED with the T3 header, P0-1 `2ee52c3`): these are the exact
values in `OpenDIADS-RTE/include/opendiads_bc.h`, and the bad-checksum negative golden
(T10b, `tests/golden/gneg_checksum.hex`) is asserted by ctest to reject with `0x86`.
**Error-code zones (D158/D187, 2026-12-15)**: existing 0x80-0x89 v1 load and 0xA1-0xAF runtime codes never change; 0x8A is `ODI_BC_ERR_LOAD_SIZE` and 0x8B-0x8F stay reserved; 0xA2 canonical `ODI_BC_ERR_INSN_BOUND` keeps `ODI_BC_ERR_WATCHDOG` as same-value alias; v2 task-table rules use 0x90-0x9F, variable/bus-manifest 0xB0-0xBF, ABI/host-API 0xC0-0xCF, reserved load/config 0xD0-0xEF, system/port 0xF0-0xFF. Every ruled v2/port rule (task/variable/bus/API/constant/extension/image_sum/capacity/safe-value/readback/join-timeout/boot) gets its own explicit identifier and value in its zone before implementation; no shared generic code; one byte remains; unknown in-zone codes are forward-compatible and reserved values are never emitted.

Load rules owed with image format v2 (not yet normative; no code is assigned). Each becomes a load
rule with its own error code when the format that carries it lands:

| Owed rule | Source | Carried by |
|---|---|---|
| Every program reference of every task names a code segment that exists; every task's CPU core is one the machine has; no signal is written from two CPU cores | D79 item 3 | the task table |
| An event-triggered task carries a priority; an empty one is refused | D113 item 2 | the task table |
| An instruction bound that is not larger than the quantum is refused | D108 item 7, D121 item 5 | the task table |
| A global variable's name is declared once; one signal index belongs to one variable; its type is supported (the v2 list: BOOL, INT, DINT, REAL, TIME, LTIME — D137 amended by D161); its index is below the signal count | D123 item 3 | the variable table |


## 7. Golden frame format

A golden case is four files sharing a stem:

| File | Contents |
|---|---|
| `<stem>.asm` | assembler source, human-readable (the true source) |
| `<stem>.hex` | the bytes, checked in, regenerated by `asm.c` in the gate and diffed |
| `<stem>.in` | initial signal array, one `i32` per line, index order |
| `<stem>.expected` | final signal array, one `i32` per line, index order |

The `.hex` file is ASCII hex, one instruction per line, 4 bytes per line, no `0x` prefix:

```
4f 44 01 00 LL LL LL LL <code_sum 4 bytes>   <- header line (LL = code_len, little-endian; 0x20 in section 8)
01 00 05 00                                  <- instruction 0
...
```

Checking in both `.asm` and `.hex` is what makes the assembler testable: the gate
regenerates `.hex` from `.asm` and diffs, so a drifted assembler or a stale checked-in
image both go red. The VM is then tested against `.hex` -> `.expected`.

## 8. Worked example — the first golden (R-3: if/while)

Structured Text:

```
i := 5;              (* out = 0 at the end *)
while i <> 0 do
    i := i - 1;
end_while;
S[0] := i;
```

> **Erratum (2026-12-10).** An earlier revision wrote `while i > 0`. That is NOT what the
> assembly implements: `CMP` sets only the zero flag, so the loop exits when `i` reaches 0
> and would re-enter for a negative `i`. The assembly bytes are unchanged; only the ST text
> was wrong. Ordered comparison arrives with v2's typed ops (D18/D19).

Assembly:

```
0  LOAD r0, 5            ; counter
1  LOAD r1, 1            ; decrement step
2  CMP  r0, 0            ; Z <- (r0 == 0)
3  JZ   6                ; leave the loop when the counter hits zero
4  ARI  r0, r1, SUB      ; r0 <- r0 - 1
5  JMP  2                ; back to the test
6  SIG  1, 0, r0         ; S[0] <- r0   (write)
7  HALT
```

Bytes:

```
10 00 05 00
10 01 01 00
31 00 00 00
51 06 00 00
30 00 01 01
50 02 00 00
11 01 00 00
70 00 00 00
```

`code_len` is 32 (0x20), so the header line is `4f 44 01 00 20 00 00 00 <sum>`.
Trace: `r0` goes 5 -> 4 -> 3 -> 2 -> 1 -> 0, `Z` sets at the sixth test, `pc` jumps to 6,
`S[0] <- 0`, halt. `.expected` is `0`.

This case covers `LOAD`, `CMP`, `JZ`, `ARI(SUB)`, `JMP`, `SIG(write)`, `HALT`. Signal
**read** is the second golden required by R-10, deliberately not folded in here.

## 8a. Assembly grammar (the `.asm` source, normative for `asm.c`)

One instruction per line:

```
[idx] MNEMONIC operand, operand [, operand] [; comment]
```

- `idx` — optional decimal line number; when present it MUST equal the instruction's
  index (0-based, the pc's unit). Numbers are consecutive by file order; a gap is a
  load error in the assembler's strict mode, a warning otherwise.
- MNEMONIC — uppercase, case-sensitive (`LOAD`, `SIG`, `ARI`, `CMP`, `JMP`, `JZ`,
  `HALT`).
- Operands, comma-separated; extra whitespace tolerated:
  - registers: `r0`..`r15` (lowercase, case-sensitive)
  - immediates: signed decimal by default (`-5`), hex accepted for bit-pattern work
    (`0xFFFB`) — the assembler sign-extends to i16 (V3 discipline)
  - jump targets: decimal instruction index (same unit as `idx`)
  - `ARI` fourth operand: the arithmetic family symbol name (`ADD`/`SUB`/`MUL`/`DIV`
    -> sub-op 0/1/2/3), never the raw number
  - `SIG` operand triple: `dir, sig, reg` (`SIG 1, 0, r0`)
- `;` starts a comment to end of line. Blank lines and comment-only lines are ignored
  and do NOT consume indices.
- Section 8's worked example is the grammar's living sample; the regen-diff gate leg
  judges against this grammar (C0: the check needs a rule to check against).

## 9. Not in this contract (v1)

- No signal table, no channel table, no function table: host-owned, Phase 2. (Ruled by D21:
  when 61499 lands, the object-model tables — FB type / instance / event & data connections /
  ECC / resource — join the image as normative sections; v1 keeps them out. ECC execution is
  D25: compiled into the instruction stream, host routes events — no ECC machinery ever
  enters the VM.)
- No floating point registers, no arrays, no timers/counters/edge detection. (Timers,
  counters, edges enter as VM native ops in v2, per D18/D19.)
- No version compatibility matrix: version 1 or reject.
- No cross-endian execution proof: the assembler is host-only, the VM reads by contract.
  Cross-target golden (x86 vs STM32) is a Phase 2 todo (R-5).