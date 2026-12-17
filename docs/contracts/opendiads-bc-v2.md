# The OpenDIADS bytecode contract v2

> Status: **normative home established (D201); D229 fixes this contract as the sole v2 normative spec; direction bodies D202-D226 recorded; D157-D201 direction bodies consolidation owed; D227-D257 related governance/runtime rulings recorded by pointer below.**
> This file is the sole authoritative home for the complete version-2 byte-level and
> runtime contract (D157-D251; the bytecode/runtime ruling index is D157-D226 plus the
> related-ruling pointer section below). It is intentionally a scaffold now: no v2 values
> are invented here, and unsettled fields are never guessed (D171).
>
> Version map (D201): image/runtime version 1 uses the frozen v1 contract
> [`opendiads-bc.md`](opendiads-bc.md); version 2 uses this file. A v3 opens another
> versioned file; v2 rules are not appended to the v1 contract.
>
> Authority chain (D229): this v2 contract -> `OpenDIADS-RTE/include/opendiads_bc.h` v2
> declarations (after the D171 alignment slice) -> generated bindings; the header and
> bindings are projections checked against the contract, decisions record rationale/
> history, and architecture is informative. Never two hand-written copies (T-1). Until
> v2 content and header are synced under D171, no v2 implementation slice lands.
>
> Scope to consolidate here (owed, from adjudicated D-entries; section bodies and exact
> byte layouts are to be written without inventing unsettled values):
> - v2 image header, section descriptors, `image_sum`, constant table and LOADK;
> - v2 opcodes, encodings, types and typed operations (BOOL/INT/DINT/REAL/TIME/LTIME);
> - task/program/variable tables, core-id reservation, capacities and runtime caps;
> - strict TLV extensions and vendor registry rules;
> - context/runtime ABI layout and exact-pair tables (D171/D176/D200);
> - control block, accessors, force, counters, events, tick, stop/join hooks;
> - bus manifest slot/direction table, heartbeat/stale rules, safe values and readback;
> - ring v2 record/descriptor, seqlock payload protocols, error-code identifiers and zones;
> - warm update, automatic preservation/layout/roles, version epoch, boot/security boundaries;
> - host/port duties and test/acceptance evidence required by this contract;
> - standard function blocks, bounded CALL/RET, native-block ABI/registry/admission,
>   61499/CNC host/L5 layering (D223);
> - numeric fault policy, type-safety boundaries and C89 representation helpers (D222/D224);
> - diagnostic observability kinds, timeline/clock mapping and loss APIs (D225);
> - ruling-to-implementation/test traceability ledger and gate (D226, extended to D1-D251 by D251);
> - post-D226 governance/security/safety/NFR/verification/docs/delivery boundaries recorded
>   by pointer (D227-D257; see related-rulings section below).
>
> ## Ruling index (bytecode/runtime rulings D157-D226)
>
> This index identifies every v2 ruling; the direction bodies for D202-D226 are written
> below, while D157-D201 section bodies remain to be consolidated from the accepted
> decisions/architecture notes without inventing unsettled values (D171 alignment first).
> Section-body references are given where present. Pending consolidation (D229), the
> corresponding accepted `decisions.md D<n>` entries are incorporated by reference as
> normative direction; architecture notes are informative only, and every implementation
> slice lands its corresponding normative contract section first.
>
> | Ruling | Subject | Contract location |
> |---|---|---|
> | D157 | ABI struct_size/abi_version header on exported structs | direction recorded; body consolidation owed |
> | D158 | categorized v2 load/error-code zones | direction recorded; body consolidation owed |
> | D159 | 65535-instruction code-segment cap | direction recorded; body consolidation owed |
> | D160 | read-only constant table and LOADK instruction | direction recorded; body consolidation owed |
> | D161 | v2 scalar types incl. LTIME two-slot nanoseconds | direction recorded; body consolidation owed |
> | D162 | IEEE 754 binary32 REAL and typed conversions | direction recorded; body consolidation owed |
> | D163 | per-port capacities and RAM budget table | direction recorded; body consolidation owed |
> | D164 | extensible partitioned type/extension mechanism | direction recorded; body consolidation owed |
> | D165 | v2 reserves host-orchestrated warm-update hooks | direction recorded; body consolidation owed |
> | D166 | v2 task-table core-id multi-core reservation | direction recorded; body consolidation owed |
> | D167 | signed boot container, anti-rollback, dual-slot fallback | direction recorded; body consolidation owed |
> | D168 | force cleared on power cycle, same-cycle reload keeps | direction recorded; body consolidation owed |
> | D169 | manifest safe values and output readback slots | direction recorded; body consolidation owed |
> | D170 | on-target worst-case measurement as D104 evidence | direction recorded; body consolidation owed |
> | D171 | minimal settled-ABI alignment-first implementation order | direction recorded; body consolidation owed |
> | D172 | OS-port equal-priority peer time slicing; strict distinct levels | direction recorded; body consolidation owed |
> | D173 | dedicated opendiads_sync.h seam and field-access table | direction recorded; body consolidation owed |
> | D174 | host I/O cycle at tick boundary; per-task snapshots | direction recorded; body consolidation owed |
> | D175 | pure C89 two-word 64-bit types and helpers | direction recorded; body consolidation owed |
> | D176 | exact ABI version/size compatibility table | direction recorded; body consolidation owed |
> | D177 | packed atomic control words plus short critical sections | direction recorded; body consolidation owed |
> | D178 | core SIG force filter and dropped-write count | direction recorded; body consolidation owed |
> | D179 | join-timeout stop branch; no host fill/final write | direction recorded; body consolidation owed |
> | D180 | 64-bit controller tick in control block and read protocol | direction recorded; body consolidation owed |
> | D181 | unsigned TIME (u32 ms) and LTIME (u64 ns) semantics | direction recorded; body consolidation owed |
> | D182 | LTIME two-slot shared pair access and safe pairs | direction recorded; body consolidation owed |
> | D183 | fixed IEEE binary32 REAL/soft-float reference | direction recorded; body consolidation owed |
> | D184 | whole-image FNV-1a checksum and constant-table layout | direction recorded; body consolidation owed |
> | D185 | completed 32-bit odd/even seqlock protocol | direction recorded; body consolidation owed |
> | D186 | ring v2 32-byte self-describing record and loss accounting | direction recorded; body consolidation owed |
> | D187 | complete one-byte error-code identifiers/zone mapping | direction recorded; body consolidation owed |
> | D188 | strict TLV extension section and vendor registry | direction recorded; body consolidation owed |
> | D189 | trusted-manifest-only safe values and readback timing | direction recorded; body consolidation owed |
> | D190 | public control-block layout and accessor/mutator API | direction recorded; body consolidation owed |
> | D191 | high-privilege gateway, authentication, roles and audit boundary | direction recorded; body consolidation owed |
> | D192 | public runtime caps and measured RAM budget | direction recorded; body consolidation owed |
> | D193 | central bus/device manifest and slot/direction table | direction recorded; body consolidation owed |
> | D194 | event pending latch, coalescing and boundary consumption | direction recorded; body consolidation owed |
> | D195 | u32 saturating per-task counters and release-report API | direction recorded; body consolidation owed |
> | D196 | WCET acceptance profile, repetitions and 20% margin | direction recorded; body consolidation owed |
> | D197 | every reset clears force; reset cause and boot token | direction recorded; body consolidation owed |
> | D198 | read-only ctx view, API-only mutation and caller ownership | direction recorded; body consolidation owed |
> | D199 | whole-controller tick-boundary warm update prepare/commit/abort | direction recorded; body consolidation owed |
> | D200 | ctx appends odi_runtime link; explicit legacy v1 boundary | preamble/version map |
> | D201 | v1 frozen; v2 contract sole normative home and version map | preamble/version map |
> | D202 | canonical 32-bit v2 errors with low-byte ctx->err projection | section below |
> | D203 | mandatory fixed-priority response-time acceptance | section below |
> | D204 | separately signed deployment manifest bound to image identity | section below |
> | D205 | independent security-version floor and trial-window rollback | section below |
> | D206 | single-use prepared commit capability, fencing and durable audit | section below |
> | D207 | synchronous durable privileged audit vs droppable diagnostics | section below |
> | D208 | compatible-layout warm update, resources, epoch and rollback | section below |
> | D209 | automatic warm-update preservation and manifest slot roles | section below |
> | D210 | OS-port stop phases and atomic cause arbitration | section below |
> | D211 | independent hardware safety supervisor for real outputs | section below |
> | D212 | protected boot token/epoch and reset-cause fencing | section below |
> | D213 | bounded input-snapshot pool, pins and loss policy | section below |
> | D214 | force observation points and raw-live non-authority | section below |
> | D215 | bounded-blocking sync seam, memory model and field table | section below |
> | D216 | single tick-boundary coordinator and boundary transaction | section below |
> | D217 | LTIME force pair storage and atomic pair operations | section below |
> | D218 | caller/host-owned task-state array and authoritative STUCK | section below |
> | D219 | debug views, PAUSED/STOPPED snapshots and API-only mutation | section below |
> | D220 | one-shot stop-readback status capture after final write | section below |
> | D221 | authoritative lifecycle state-transition matrix and core zeroing | section below |
> | D222 | C89 two's-complement no-trap representation contract and helpers | section below |
> | D223 | standard FBs, bounded CALL/RET, native ABI/registry, 61499/CNC layers | section below |
> | D224 | strict fail-fast numeric faults and type-safety boundaries | section below |
> | D225 | diagnostic kinds, timeline/host-clock mapping and loss APIs | section below |
> | D226 | ruling-to-implementation/test traceability ledger and gate | section below |
>
> ### Related post-index rulings (D227-D257; normative by reference, no byte layout here)
>
> D227-D257 govern authority, licensing, implementation order, security/safety/privacy,
> interoperability, NFR/verification, docs/community and slice delivery around the v2
> contract. They do not add byte-level values in this pass; unsettled fields stay unguessed
> (D171) and any implementation slice still lands its normative section first (D229/D251).
>
> | Ruling | Subject | Contract relevance |
> |---|---|---|
> | D227 | present-state single source + docs-currency gate | status/owed views; no competing status copies |
> | D228 | main Apache-2.0 + RTE/vendored C89 MIT | contract artifacts' license/attribution chain |
> | D229 | contract-sole authority chain; header/bindings projections | this file is sole v2 normative text; D200 amends D198 |
> | D230 | JSON traceability ledger/gate | row linkage for every v2 ruling/slice |
> | D231 | v2 sole mainline; v1 prototype reference | v1 contract remains v1-only, cleanup trigger backlog R |
> | D232 | one C89 core for simulator and steel | product execution path is the same core; Rust Interp test oracle |
> | D233 | steel/Renode first-class gate leg | same-image cross-target evidence for v2 |
> | D234 | core-owned lifecycle zeroing; host storage ownership | v1/v2 load/init/reload/reset tests and D221 order |
> | D235 | gate tri-state/strict CI | required legs/fail-closed evidence for contract slices |
> | D236 | C4 full generation + committed .mcp.json | generated projections/checks |
> | D237 | cross-repo lockstep slices | contract/header/vendored/bindings/pin coupling |
> | D238 | versioned threat model | assets/trust boundaries/STRIDE+ICS/OT controls |
> | D239 | key/session/auth/replay contract | production key storage vs explicit simulation; host gateway |
> | D240 | safety-stop priority vs gateway/audit | local/supervisor/timeout stop always enters D210 stop/safe outputs |
> | D241 | diagnostic privacy/retention + secure endpoints | no secrets/PII in ring/log/exports; default-off/loopback listeners |
> | D242 | untrusted inputs/path confinement/resource limits | project/config/image/DAP/CLI parsing, C/Rust parity, fuzz/negative tests |
> | D243 | donor/reference scope, REF-D IDs and archive | provenance banners/manifest for reference docs/plans |
> | D244 | layered standards/interoperability | standards-neutral core; L1/host adapters; subset profiles/no conformance claim |
> | D245 | safety supervisor acceptance + OTA policy | supervisor active/enforcing through updates/OTA; self-tests/fault injection |
> | D246 | NFR baseline and per-target profiles | stack/CPU/boot/update/storage/availability evidence; sim reference only |
> | D247 | layered verification baseline | PR/nightly verification tiers, fuzz/sanitizer/Miri/32-bit/hermetic/artifacts/C0 |
> | D248 | documentation/context scale governance | budgets, generated indexes, decision archive chunks, pruning |
> | D249 | community/release/supply-chain baseline | governance files, SemVer/CHANGELOG, signed tags, SBOM/provenance/CI hardening |
> | D250 | user docs + public status surface | Diataxis docs, tested examples, generated public status; no planned-as-shipped |
> | D251 | v2 slice DAG + walking-skeleton first slice | enablers precede/gate slices; owner/DoD/acceptance/rollback/ledger linkage |
>
> | D252 | single-maintainer boundary + production key/release dual control | Phase 0-2 review model; named human backup/key deputy + dual-control before D2-5 production keys and R1-6 publication |
> | D253 | production release hard no-waiver gate + non-production preview channel | R1-5/R1-6 require all T4/G3-1/G3-2/G3-3 evidence green, no production waiver; labeled R1-7 preview cannot satisfy production gates/use production keys |
> | D254 | execution profile model U/P | U unified core scheduler mainline; P explicit preemptive-OS D135 shape; profile-neutral image/task table; profile declared per VM |
> | D255 | Profile U multi-VM composition 4a/4b; 4c deferred | dedicated thread per VM/core + shared cooperative thread; worker-pool leases deferred with explicit unlock |
> | D256 | Profile U native-block admission | trusted bounded/non-blocking or cooperative-checkpoint metadata validated + RTA; violations fail closed; unbounded only P/non-hard-RT |
> | D257 | scheduling/profile schema owner + D204 manifest profile | platform.yaml/deployment.yaml owner (backlog L/H); no parallel scheduling YAML schema; D204 manifest carries per-VM profile |
>

>
> ## Error model direction (D202, normative direction; bit layout/registry owed)
>
> - v2 error identity is a canonical **32-bit unsigned extended error code**; one
>   machine-checkable registry defines every ruled v2/port/API/load/runtime rule with a
>   unique 32-bit value, C identifier/name, rule/owner, domain/class, meaning and version.
> - Low 8 bits are the compatibility projection carried by the frozen one-byte `ctx->err`
>   view; v1 error values map to canonical codes with high bits zero and unchanged low
>   byte. Upper 24 bits carry domain/class/severity, rule detail and reserved expansion
>   space (including future port/vendor categories); exact bit allocation, projection
>   policy, typedef/API signatures and registry format are to be fixed here before use.
> - New v2 codes must not silently change, alias or overload existing v1 identifiers;
>   no wildcard/shared generic codes and no fixed 16-slot per-category rationing.
> - Full 32-bit codes are returned/stored by v2 APIs, runtime/control-block/accessor
>   surfaces, ring v2, logs/audit and bindings where applicable; legacy v1 entries keep
>   one-byte behavior. First-fault latch/stop semantics use the canonical code.
>
> ## Fitness acceptance direction (D203, normative direction; RTA tool/report/port inputs owed)
>
> - Keep D196 on-target measurement as input: declared target profile, per-task/per-program
>   worst-case case matrix, on-target DWT/port cycle counter, longest pass >=100 repetitions
>   (min/max/median), calibrated/included overhead, measured worst-case execution time `C_i`.
> - Acceptance adds mandatory system-level fixed-priority response-time analysis per core:
>   compute each task's worst-case response time `R_i` including its own `C_i`, interference
>   from higher-priority tasks, equal-priority OS peer turn-slice wait per declared quantum
>   (D172), and declared interrupt/short-critical-section/ring/accessor/native-block blocking
>   budgets; priority overrides/OS mapping use the declared configuration.
> - Require `R_i * 1.20 <= T_i` for every task (20% response-time margin floor; stricter
>   allowed, never lower); total utilization is reported sanity only. Native blocks without a
>   declared accepted hard execution/blocking bound make the task not v2-fit (cannot be ignored).
> - Perf report/validator records profile, case matrix, raw repetition stats, all model
>   parameters, C_i, interference/blocking breakdown, R_i, period/deadline, utilization,
>   margin and pass/fail; reproducible commit/profile. Linux host throughput-only, Renode no
>   timing; 20% margin is engineering evidence not formal WCET/safety certification.
>
> ## Signed deployment manifest (D204, normative direction; schema/verifier/keys owed)
>
> - The v2 deployment manifest (safe values, readback declarations, bus/device slot/direction
>   and deployment-level declarations) stays outside the image (D193) but is a signed
>   artifact: versioned schema, canonical signed bytes/signature with signer/key identity,
>   optional separate firmware vs deployment/integrator signing roles, and cryptographic
>   binding to the exact image identity (image hash/`image_sum`, image version/epoch, and
>   the D167 anti-rollback/version fields coordinated with the rollback ruling).
> - Production boot/load verifies the D167 signed boot container and then the manifest's
>   signature, image binding, schema/semantic validity and freshness/anti-rollback status
>   through the hardware-root-anchored trust chain before any manifest declaration is
>   applied. Port/bootloader verifies on real hardware; host/deployment tools verify before
>   deploy; D191 gateway auth/audit controls who deploys but never replaces manifest
>   integrity. The core stays crypto-free; verification/keys are port/bootloader/host-tool
>   owned. Production Linux/edge without a hardware/platform trust anchor must declare its
>   trust configuration or run only in an explicit non-production/local-trust mode;
>   unsigned/unverified manifests only under an explicit non-production simulation flag.
> - Missing manifest, bad signature/key, image hash/version mismatch, unsupported schema,
>   semantic/range failure, expired/rollback-rejected version or unverifiable path rejects
>   the manifest and applies none of its declarations; pre-manifest boot/load failure stays
>   stopped with port/hardware default safe state (D189), normal stop uses only previously
>   verified state, failure is recorded/audited (D191/D202). No fallback to unverified
>   safe values. Audit logs manifest deploy/change/verification result (version/hash/key id,
>   bound image identity, result/reason, no secrets); key lifecycle belongs to host tooling
>   and device provisioning (D167/N22); tests cover tamper/wrong key/wrong image/replay/
>   unsigned simulation flag/failure safe state.
>
> ## Anti-rollback trial window (D205, normative direction; trial/counter hooks owed)
>
> - Every production image carries an independent monotonic security version
>   (anti-rollback counter). The device stores the current minimum allowed security version
>   (floor) in port/hardware-protected monotonic storage; floor never decreases.
> - Update/commit activates the new image in a declared trial window and does NOT advance
>   the floor. Persisted trial state records candidate slot/image/security version, previous
>   known-good image and confirmation policy/deadline. Before confirmation, explicit rollback
>   to the previous known-good slot/image is allowed (D199 warm rollback or stop+full reload;
>   D191 auth/audit; signed image and matching D204 manifest verified).
> - Health confirmation uses a port/profile/host-declared criterion within the deadline;
>   only after confirmation does the port/bootloader advance the floor to the new image's
>   security version and record/audit it. Power loss/boot failure during trial uses D167
>   dual-slot/known-good fallback or stopped port/hardware safe state with trial state
>   preserved and no premature floor advance.
> - After floor advance, lower-security-version images are rejected even if signed; old
>   image is diagnostic/reclaim only unless the vendor re-signs the old code as a new image
>   with security version >= floor. No signed override/maintenance path bypasses the floor.
>   D199 explicit rollback/diagnosis is scoped to the trial window or a re-signed higher
>   security-version image. D204 manifest must match the active/rolled-back image; failures
>   use D202 error codes and D191 audit.
>
> ## Warm-update commit capability and durable audit (D206, normative direction; schema/hooks owed)
>
> - Prepare returns a short-lived single-use prepared-update ID/capability bound to canonical
>   image identity (hash/image_sum/signature/key, version/epoch/security version, D204
>   manifest hash), old image/version/epoch and boot_token/reset_cause observed at prepare,
>   principal/role/session/source, preserve declaration and expiry/nonce. Commit requires a
>   valid unused capability; abort consumes/releases it.
> - Commit is a separate privileged request through D191 gateway: re-check principal/role/
>   session freshness/revocation, nonce/replay/single-use/expiry, and that boot_token/
>   reset_cause, old image/version/epoch and active manifest are unchanged since prepare;
>   mismatch/expiry/revocation/reset rejects commit with old state untouched and requires
>   re-prepare (or follows D148/D179/D167 safe-stop). Host/port provides immutable staging
>   or commit re-verifies/recomputes canonical hash/signature on the same buffer/handle/path
>   against the prepared digest before swap; active manifest matches exact new image; no
>   mixed image/table/manifest.
> - Gateway serializes privileged operations across prepare/commit/abort; concurrent
>   force/write/pause/step/breakpoint/DAP/stop/reload/other updates/privileged reads are
>   blocked/rejected during commit, and host readers/control/ring/bus are quiesced per D199.
> - Privileged commit requires synchronous durable append-only audit `commit-intent` before
>   swap (principal/role/session/source, prepared ID/nonce, old/new image+manifest identity/
>   hash/version/epoch, preserve list, quiesce/join result, decision intent; no secrets).
>   Failure rejects commit old-untouched; only after durable intent may swap run; a durable
>   `commit-result` is appended after swap; if that append fails, controller enters stopped/
>   port safe state with durable failure marker and does not continue normal operation.
>   Audit records never dropped/overwritten. This durable privileged-audit path overrides
>   best-effort async diagnostic logs for privileged ops (D191); other privileged ops use
>   the same durable/fail-closed path. Schema/capability store/revocation/fencing/staging/
>   audit backend/tests owed.
>
> ## Audit channels (D207, normative direction; schema/backend/hooks owed)
>
> - Privileged-audit channel: every D191 privileged operation (force/clear, variable write,
>   pause/resume/step/breakpoints, stop/restart, reload, warm-update prepare/commit/abort/
>   rollback, boot update/slot switch trigger, security/deployment config change) produces a
>   synchronous durable append-only audit record before the operation takes effect/completes
>   (D206 commit-intent/result ordering is the reference); durability failure rejects the
>   operation fail-closed with state unchanged (or applicable D148/D179/D167 safe stop).
>   Records are never overwritten/dropped/truncated while unarchived, tamper-evident
>   (hash chain/Merkle/WORM or equivalent with verification/optional external anchor/remote
>   replication), readable read-only by authorized auditors, timestamped with host time and
>   controller tick (D180/D186), include principal/role/session/source/action/target/before/
>   after/result/reason, cover denied operations, and contain no secrets; disk-full/write/
>   fsync/retention failure blocks new privileged operations and alarms. Diagnostic/
>   telemetry logs remain asynchronous RT-safe (ring/log/MCAP), may drop oldest with
>   explicit loss counters/alerts and batched fsync, and never serve as privileged-audit
>   evidence. An explicit local-trust/unsigned non-production simulation profile may declare
>   a non-durable mode only when visibly non-production. Core stays crypto-free; audit
>   storage/tamper-evidence/read-only/retention are host/gateway/deployment-owned (D191);
>   failures map to D202 codes. This supersedes the privileged-audit/async-fsync parts of
>   the ported audit-logging design while keeping its generic diagnostic-logging ideas as
>   reference input; schema/backend/anchor/retention/tests owed.
>
> ## Warm-update layout, resources and rollback (D208, normative direction; tables/tests owed)
>
> - Warm update only for layout-compatible images: same task count/IDs/periods/priorities/
>   core-ids, same program count/list and task-program binding, same ctx/stack slot and
>   task-state layout, same variable table names/types/slot layout, same signal array shape/
>   type/LTIME pair layout, compatible D193/D204 bus slot/direction table; code/constants/
>   TLV extensions/layout-conforming safe-value/readback declarations/signed manifest/image
>   and security versions may change. Incompatible topology/layout rejects prepare with
>   D202 canonical error and falls back to stop+full reload (D165/D199).
> - Resource ownership: all buffers caller/host-owned (D198), core no alloc/free/copy;
>   task slots/ctx/task state/counters/event latches/register blocks/OS stacks/TCBs/TLS/FPU
>   contexts preallocated for strict layout and retained/reused across warm update; no task/
>   thread/stack/priority creation/deletion/allocation after commit quiesce begins (OS port
>   join/recreate resources preallocated during prepare; prepare failure old untouched).
>   D192 RAM budget/deployment validator adds warm-update peak: old image+tables + new
>   image+tables + preserve/staging/validation buffers + declared port overhead (task
>   stacks/threads not doubled because layout compatible); over-budget rejects. Old image/
>   tables pinned read-only by host through D205 trial/rollback decision; reclaimed only on
>   explicit trial end/cleanup/re-sign; core never frees them implicitly.
> - Failure/timeout: prepare/validation/auth/signature/layout/budget failure or abort before
>   commit quiesce -> old image/state continues untouched, discard shadow; commit quiesce/
>   join deadline timeout -> D148/D179 stop-safe (controller stops, no host safe-value/zero
>   fill, no final port write/readback, port/hardware watchdog owns outputs, memory/control
>   block/stacks held until reset; not abort-to-old; old does not resume; failure/timeout
>   recorded/audited; no mixed state); successful swap -> new image next tick, old image/
>   tables pinned read-only, new-image fault D94 stop no auto rollback; explicit rollback
>   (D205 trial window or authorized re-signed higher-security version) is another validated/
>   fenced/audited whole-controller switch, NOT snapshot rewind: whole signal array/force/
>   tick/control fields are auto-preserved per D209 (no per-slot preserve declaration);
>   task/program internals/counters/event latches reset per D111/D194 (prior side effects
>   remain); obeys D204/D205/D206/D148/D179; no auto rollback.
> - Add explicit image/version epoch field to D190 control block/D200 runtime layout (exact
>   type/offset/API in D171/v2 layout table), updated in the same short seam critical section
>   as successful swap/rollback; host/port/tools/readers compare it (with D204 manifest hash,
>   D205 trial state, D206 prepared capability/old-image fencing) to detect mixed views/stale
>   capabilities. Task/thread park/reuse and preallocated join/recreate protocol, layout
>   compatibility table, peak RAM formula, epoch/API and full test matrix owed.
>
> ## Warm-update automatic preservation and manifest roles (D209, normative direction; checks/tests owed)
>
> - D208 layout compatibility additionally requires the same per-slot forceability,
>   direction, readback/status and safe-value target roles as the running image/manifest;
>   code/constants/TLV extensions/layout-conforming values/safe-value contents may change
>   only while those roles stay compatible. A forceable -> readback/status/non-forceable
>   change, direction/readback/status role change, or type/width/LTIME pair layout change
>   rejects prepare with a D202 canonical error and falls back to stop+full reload (or a
>   compatible manifest).
> - On a compatible update, preservation is automatic: no per-slot preserve declaration is
>   needed; whole signal array values, all same-power-cycle force marks/values (validated
>   against matching role/type/width and complete LTIME lo/hi pairs), controller tick,
>   boot_token/reset_cause and applicable control-block fields are preserved (D180/D182/
>   D197/D208/D209); task/program internals (pc/registers/flags/err/halted/breakpoints/
>   pause/counters/event latches) reset per D111/D194. Rollback uses the same automatic
>   preservation of current signals/force/tick/control fields (D205/D208), not snapshot rewind.
> - Never silently drop/remap/coerce force state and never force readback/read-only/status
>   slots (D189) or write past the new signal array; operator force clear must be an explicit
>   D191/D206 gateway privileged operation durably audited (D207), then re-prepare.
> - Retire D199 per-slot declared-retained-slots / D176-struct-in-TLV for v2 warm update:
>   D176 applies to pointer-passed public API structs, D188 TLV applies to serialized image
>   extensions; v2 warm update carries neither preserve declaration because compatible layout
>   + compatible manifest roles auto-preserve the whole signal array/force state. Retained
>   variables beyond signal slots remain D90 deferred; future layout-changing/state-migration
>   online update requires a separate ruling with a proper D188 TLV or D176 API schema.
> - Compatibility checklist update, manifest/loader role validation, automatic preserve
>   implementation, D202 slot-role errors, retirement of D199 preserve wording and full
>   test matrix are owed.
>
> ## OS-port stop phases and cause arbitration (D210, normative direction; fields/APIs/tests owed)
>
> - Every controller stop (task fault, instruction bound, stuck task, host stop request) has
>   explicit phases: stop-initiated (atomic CAS on controller stop/request word D177 records
>   primary cause + trigger task/error/tick before any stop output action; no new release/
>   dispatch); in-flight window (OS task threads check atomic stop word at every step
>   boundary D177 and exit before next instruction; native blocks cannot be interrupted D114
>   and are waited for return; host immediately quiesces bus input copy/egress per D153/D148
>   so in-flight writes never reach physical outputs; in-flight writes may update live
>   signals/counters/ring and are tagged as in-flight events, not final outputs; no thread
>   kill D148/D179); stopped (after all thread join: D130/D153/D169/D189 unforced safe/zero
>   fill, forced hold, one final port write/readback; on D148 deadline D179 branch: no host
>   fill, no final port write/readback, port outer watchdog/hardware safe-state hook owns
>   outputs, memory/control block/stacks held until reset; only status/fault/audit records
>   after stopped).
> - Primary stop cause/status is atomically won by the first CAS; later concurrent faults/
>   requests do not overwrite it and are recorded as secondary causes/counters/trigger task+
>   error+tick (control-block fields, D119 stop-without-fault record kind/D186, D202 codes,
>   audit/status); simultaneous reports serialize via seam, no cause silently lost; cause
>   recorded before final stop state; one D119 stop path.
> - D110/README "nothing else runs" is scoped: no new task dispatch and no task executes a
>   next instruction once it observes the stop word; OS ports acknowledge bounded in-flight
>   window (one step boundary or native-block return, bounded by D148/D179) with bus egress
>   quiesced and in-flight effects tagged; deterministic final stopped state only after join/
>   D148 deadline per D153/D179; bare-metal step-boundary semantics unchanged.
> - Stop phase/primary+secondary cause fields/APIs in D190/D200, CAS transitions, D119
>   stop record kind/payload map, egress-quiesce ordering/test hooks, fake-seam/OS-fixture
>   tests for concurrent faults/fault-vs-host-stop/native delay/in-flight writes/no egress
>   leakage/D179 timeout/primary-not-overwritten/no thread kill are owed.
>
> ## Independent port/hardware safety supervisor (D211, normative direction; port schema/tests owed)
>
> - Every real-output port must provide a safety supervisor independent of the main CPU/
>   host clock and power domain (external watchdog IC/SBC/FPGA/hardware safe output stage/
>   safety relay with independent clock/supply monitoring). Healthy path refreshes within a
>   declared window/heartbeat; loss of refresh from host hang/crash/suspension, OS lockup,
>   CPU fault, clock failure, brown-out/power loss or native-block hang (D114/D148) must cause
>   the supervisor itself to drive physical outputs to the declared safe state without any
>   host function call. Host D148/D179 hook is an early/graceful idempotent trigger of the
>   same safe-state path (usable from constrained/interrupt context independent of stopped
>   threads), not the sole dependency; hook failure is covered by supervisor timeout.
> - Port/platform declares per output/class hardware-achievable safe state (safe value/
>   de-energized/high-Z/relay release/active-low etc.), maximum time bound from last
>   heartbeat/stop deadline to physical safe state (watchdog timeout + output stage/driver/
>   relay release/discharge), hardware-safeable output list, watchdog/window/heartbeat/
>   refresh policy and self-test strategy. Deployment/platform validation checks these; a
>   real-output port lacking compliant supervisor/failing self-test/uncovered outputs must
>   refuse to drive real outputs or be explicitly simulation/non-safety-only with no safety
>   claim. Bare-metal real-output ports must satisfy the same supervisor requirement (no
>   D114 native-block exception); OS/non-output/simulation ports may explicitly declare no
>   supervisor/non-production mode.
> - Normal join-complete stop follows D153/D169/D189 safe/zero fill + forced hold + one
>   final port write/readback while supervisor is armed/monitored and transitions to
>   stopped-safe/disabled-output without fighting the final write; D148/D179 join timeout
>   host hook early-triggers same safe state with independent supervisor backup; D189/D167
>   pre-manifest/boot/signature/load failure uses same port/hardware default safe state.
> - Safety-trigger/timeout cause, reset cause and boot token (D197) persist in reset/power-
>   surviving port status/retained register storage, read on next boot/host and recorded/
>   audited (D207/D202), never only volatile control block; hook/supervisor reset/power
>   cycle must not erase why safe state was entered; outputs stay disabled until explicit
>   reset/recovery/authorization (D167/D189/D197/D191), no automatic re-enable.
> - This is a port/hardware safety-supervisor contract, not functional-safety certification;
>   core remains OS/hardware/crypto-free (D24/D102/D191); port schema/validator/normal-stop
>   coordination/nonvolatile cause storage/recovery flow/bare-metal+OS implementations/tests
>   owed.
>
> ## Protected boot token and reset cause (D212, normative direction; port contract/tests owed)
>
> - Every port provides a reset-surviving, application-software-unwritable (or tamper-
>   evident/detectable-tamper) boot token/epoch source (protected monotonic boot counter/
>   secure element/TPM NV counter/tamper-protected backup domain/trusted RTC/OTP lifecycle
>   information or equivalent). Every cold/reset path (power-on/loss, external/hardware,
>   watchdog, software, brown-out, clock/lockup, controller restart) produces a different
>   token/epoch from the previous one (monotonic increment or fresh unpredictable nonce);
>   only explicit same-power-cycle reload without control-block reset/reinit keeps it
>   unchanged. Software reload/init APIs must not reset/preserve the token to fake a reload.
>   If hardware cannot guarantee changed/unique token, report unavailable/unknown and host
>   conservatively clears force (D197).
> - Reset cause: port reads/snapshots hardware reset-cause registers/PMIC/watchdog/software
>   reset records, clears/records prior flags per chip requirements before they contaminate
>   the next reset, and classifies causes as far as hardware reliably distinguishes
>   (power-on, brown-out, external/hardware, watchdog, software reset, clock/lockup,
>   controller restart, unknown/ambiguous). If hardware cannot distinguish (e.g., no reset
>   flag may mean power-on or brown-out), report unknown/ambiguous with raw register/
>   auxiliary info (supply measurement etc. where available) and never guess; unknown/
>   ambiguous follows conservative force-clear/UI-clear.
> - Boot token/epoch, reset cause and D211 safety-trigger causes live in the same class of
>   reset/power-surviving protected port storage; next boot/host reads and records/audits
>   them (D207/D202), then safely clears/updates before next reset. Storage loss/corruption/
>   unverifiable state reports unknown/new token and forces conservative clear. Token/epoch
>   participates in D204 signed-manifest image binding, D205 trial/anti-rollback state and
>   D206 prepared-update old-state fencing; a reset after prepare invalidates stale
>   capability/update; reset/clear/reapply events are audited.
> - Host/DAP/UI cached force lists are untrusted UI only: on start/reconnect/periodic query
>   compare boot token/epoch, reset cause, actual control-block force mask/values and old-
>   image epoch; change/unknown/ambiguous/storage fault clears cached force UI/lists, disables
>   old-force display/actions and requires explicit re-application via D191/D206 gateway with
>   durable D207 privilege audit; never auto-replay/restore force. Explicit same-power-cycle
>   reload with unchanged token keeps force UI valid per D126/D168/D130/D197. Audit records
>   reset clear, cause (incl unknown/ambiguous), explicit re-application (principal/role/
>   session/source), no secrets.
> - Software-only token/no-token mode only under explicit non-production simulation flag with
>   visible warning; never for production/real outputs/safety claims. Core stays OS/hardware/
>   crypto-free (D24/D102/D191); port/trusted element owns token storage/reset capture/D211
>   supervision/D167 key provisioning (N22 details owed). Port declarations/schema/host-DAP-UI
>   integration/D204-D205-D206 field binding/tests owed.
>
> ## Input-boundary snapshot pool and reader pins (D213, normative direction; layout/APIs/tests owed)
>
> - Host/caller owns a fixed bounded snapshot buffer pool (D198; core no alloc/free/copy).
>   Each buffer holds a complete signal snapshot of declared slot shape/types (full LTIME
>   lo/hi pairs) plus tick index, generation/epoch, ownership/valid/loss metadata. Pool size
>   is bounded and declared: maximum concurrent pinned task readers (each task holds at most
>   one pin at a time; <= task_count) + publisher working/latest/spare buffers; exact sizing
>   formula fixed in v2/D171 layout and added to D192/platform RAM tables/deployment
>   validation (over-budget rejects). Bare-metal keeps its one shared read-only tick
>   snapshot semantics (D93/D117) unchanged (may use the same pool with one shared reader or
>   equivalent immutable snapshot).
> - Publication: after bus input copy and force overlay (D153/D178), host fills a free
>   buffer and atomically publishes latest buffer index/generation/tick via D143/D173 seam
>   with release/acquire barriers; ordered with D150/D194 event boundary consumption and
>   D189/D174 readback next-boundary visibility. Host publication never blocks waiting for
>   readers and never overwrites/reuses a buffer with non-zero reader pin; only unpinned
>   retired buffers are reused. Host I/O order bus copy -> force overlay -> snapshot
>   publication -> tasks -> egress remains D153/D174.
> - Reader lifetime: at release/declared acquisition (D152/D174/D150/D194) task atomically
>   reads latest published index/generation and pins that buffer via seam; reads/copies
>   complete consistent immutable snapshot; releases pin at end of pass/declared lifetime,
>   at next required tick boundary snapshot switch (D117 pass-spanning rule declared per
>   port; max one pin per task at a time), and on every fault/pause/stop/teardown/reload
>   path. D210 stop-initiated/gateway action quiesces further publication; in-flight readers
>   finish/release safely; D208 layout-compatible warm update reuses pool shape, incompatible
>   topology uses stop+full reload. Pin/release/publication use D143/D173 atomics/seam with
>   barriers; D196/D203 measurement/interference includes their overhead.
> - Overflow/coalesce: if no free buffer exists when host needs to publish (all buffers pinned
>   by slow/hung readers), host must not block real-time path and must not overwrite pinned
>   buffers; it skips/coalesces that boundary publication per declared policy, increments
>   lost/coalesced-boundary counters/status/alarm/ring diagnostic (D186/D202); already pinned
>   snapshots remain valid; latest published boundary remains previous; D194 event pending
>   latch stays pending for next successfully published boundary (events not lost solely due
>   to dropped boundary); tasks detect tick/generation gap/stale boundary. A dropped boundary
>   alone does not fabricate a task fault/controller stop unless port/profile declares it;
>   publication resumes when pins release. Exact counters/status/errors/ring records owed.
> - Event/readback/stop: D194 boundary consumption happens after successful publication; a
>   skipped boundary does not consume pending; D189 readback publishes at next successful
>   input boundary; D153/D174/D178 force overlay and D210 stop phases unchanged; D117
>   per-tick refresh for a pass spanning ticks releases old pin and acquires next boundary at
>   each declared tick boundary (max one pin per task at a time; a task not at a boundary
>   keeps prior pinned snapshot until next acquisition); D150 event tasks read next
>   successfully published boundary after the change. Pool/buffer layout, pin/refcount/
>   generation APIs, sizing formula, overflow counters/ring/error codes, D194 interaction,
>   all-path pin release, hosts/ports/tests and D196/D203 overhead measurement owed.
>
> ## Force observation points and authority (D214, normative direction; helpers/tests owed)
>
> - The signal array written by SIG dir=1 is the task working buffer, not the
>   authoritative value view for forced slots. A marked (forced) slot is authoritative only
>   at force observation points: (a) input-boundary snapshot publication (D213/D153/D174/
>   D150), host applies forced values to all marked slots before publication; (b) bus
>   egress/one final port write/readback (D153/D174/D178/D189), host re-applies forced
>   values immediately before egress/final write and readback samples resulting output;
>   (c) stop safe/forced-hold fill and final write (D130/D169/D178/D189); (d) debug/
>   monitor/host/audit/diagnostic reads of a marked slot must return forced value or mark
>   live stale/non-authoritative, never present raw live as valid; (e) D213 snapshot readers
>   read only force-overlaid published snapshot.
> - Host writes forced value (complete LTIME lo/hi pair under D182 short section/seam),
>   release barrier, then sets mark; clear/update follows reverse safe ordering so readers
>   never see inconsistent mark/value. All force set/clear/change operations go through
>   D191/D206 gateway, serialized with snapshot publication/bus egress/final write/stop/
>   warm-update commit so no force change races those points; host applies forced values to
>   every marked slot (incl complete LTIME pairs) before each observation point, no marked
>   slot skipped. Per-SIG write path remains lock-free per D178/D143/D173 (atomic mask test
>   then atomic slot write; LTIME pair short section); D196/D203 measurement includes it.
> - dropped-write counts every SIG dir=1 write that observed its mask bit set and was
>   discarded; a write that read mask=0 before mark was set and wrote live is not counted
>   (allowed at its check time); optional race-attempt/secondary counters/status may exist
>   but never replace dropped-write semantics; correctness does not depend on undoing that
>   racing write because the next observation point overlay overwrites it and raw live is
>   non-authoritative.
> - Raw direct reads must not be used as authoritative value of marked slots; DAP/monitor/
>   ring/log/audit/FFI/direct-host readers use forced overlay view or consult mark+forced
>   value and tag stale/forced source; contract/runtime docs/API state observation-point
>   rule; new authoritative readers/protocols use overlay/API. Caller-owned raw arrays stay
>   (D198); same-process malicious tampering remains D100/D191 trust boundary.
> - D209 preserves force only after role/width/LTIME-pair validation; D210 in-flight writes
>   never egress because bus egress is quiesced and stopped/final output is force-overlaid;
>   D213 snapshots are force-overlaid before publication; D189 readback slots remain
>   separate non-forceable input slots; no forced writeback to readback/status; v1 image/
>   opcode and D178 lock-free path unchanged. Overlay helper/no-skip check, gateway
>   serialization, debug/monitor API source tags, raw-array docs, counters and interleaving
>   tests/D196-D203 overhead measurement are owed.
>
> ## Sync seam, bounded blocking and C89 memory model (D215, normative direction; field table/port mappings/tests owed)
>
> - `opendiads_sync.h` normatively supplies: 32-bit aligned single-copy atomic
>   load/store, atomic RMW/test-and-set/CAS where required, release/acquire/full memory
>   barriers containing compiler and hardware barriers, and short-critical-section
>   enter/exit with pairing/nesting/interrupt-or-task-context rules. Atomics are 32-bit
>   single-copy/alignment-declared; barriers prevent compiler+hardware reorder; sections
>   never block, allocate, call OS/host callbacks, or span a VM step/pass. Ports declare
>   primitives/capabilities; a port unable to provide bounded-blocking sections/required
>   atomics rejects multi-thread/OS images needing them or explicitly runs declared
>   single-task/non-production mode (D202 error).
> - OS port short critical sections require provably bounded blocking: priority-inheritance
>   mutex, immediate/priority-ceiling protocol, or port-declared bounded preemption-control
>   mechanism (bounded preemption/scheduler lock or interrupt masking with declared window);
>   plain unprotected blocking mutex/semaphore forbidden. Ports declare (measure/analyze)
>   each section's worst-case hold duration, worst-case blocking bound including PI chains/
>   ceiling blocking/preemption-disabled windows/IRQ masking and nesting depth.
>   D196/D203 case matrix/RTA includes these blocking budgets and seam/atomic/barrier/section
>   overhead for every task; if bounds cannot satisfy R_i*1.20<=T_i the image/port is not
>   v2-fit.
> - Mandatory D173 field-access table: every shared structure/field (control/stop words,
>   tick, force mask/values, counters, event latch, control block, accessors, ring
>   descriptor/records, seqlock payload, LTIME pairs, etc.) classified task-private/atomic-
>   word/short-critical-section with owners/writers/readers/task-or-IRQ context/alignment/
>   width/call sites/order; all cross-task/interrupt accesses follow the table via seam;
>   raw plain shared reads/writes forbidden in core/ports; 64-bit/LTIME pairs use declared
>   pair/short-section rules (D180/D182); core never calls OS/includes opendiads_plat.h
>   (D173 single D24 exception).
> - Seqlock/multi-word memory model: every shared payload 32-bit word uses seam atomic
>   load/store (or entire copy inside a short section); version RMW/odd-even transitions use
>   atomic RMW; writer order version-odd/claims/atomic payload stores/release barrier/even;
>   reader acquire version/atomic load copy/barrier/re-check equal/finite retry/explicit
>   stale; no memcpy/plain struct assignment/ordinary shared payload reads/writes; ABA/2^31
>   proof or 64-bit seq/toggle-ack (D185); LTIME pairs D182 short section; ring v2/shared
>   ring D144/D186 rules; explicit barrier/atomic evidence required.
> - Fake seam test double + bare-metal/OS mappings; barrier/ordering sabotage tests, OS
>   priority-inversion fixture (low task in section preempted by medium task, high task
>   wait bounded by ceiling/inheritance/budget), nested/IRQ-context rules, seqlock
>   concurrency/retry exhaustion/ABA/toggle-ack, LTIME/ring/accessor/control consistency,
>   D196/D203 report inclusion of blocking/overhead terms are owed; C0/C5 require
>   executable named tests; no timing flake without capture.
>
> ## Tick-boundary coordinator and boundary transaction (D216, normative direction; state machine/queues/APIs/tests owed)
>
> - Each controller (and each core when multi-core is enabled) has one tick-boundary
>   coordinator (bare metal: host tick authority/pacing; OS ports: port tick authority/
>   dispatcher thread/hook) exclusively owning tick advance (D180), input snapshot
>   publication (D213), event pending consumption (D194), period release collection/
>   ordering/coalescing (D195/D115/D172) and boundary counters.
> - Boundary transaction order: (a) determine/advance boundary tick/generation (single
>   64-bit tick authority; D213 generation/tick tag); (b) ensure host bus input copy and
>   force overlay for the boundary are complete before publication (D153/D178/D214; data
>   preparation may be outside short section but ordered before publish); (c) atomically
>   publish D213 snapshot buffer/generation/tick (readers pin/read per D213); (d) in the
>   same indivisible boundary transaction under D215 bounded-blocking short-section/seam
>   rules (processing only per-task flags/bitmaps/queues/counters, not copying the signal
>   snapshot): consume D194 event pending in task-table order (not-ready task: clear pending
>   and get one event release; already ready/running/paused or same-boundary period release:
>   clear pending and count discard; same-boundary period+event for same task coalesces to
>   one ready), collect period release reports for this boundary, order by priority then
>   task-table order (D115/D172), apply D84 busy-skip/D95/D111 pause-skip/D116/D129 stuck/
>   starved/overrun and D194/D195 counters in dispatch-consistent order, record releases/
>   ready/coalesced/discarded/overflow counters; (e) after transaction tasks become ready/
>   dispatched per normal scheduling. Event/timer reports arriving after snapshot publish or
>   during transaction belong to next boundary generation; report linearization point is
>   atomically defined so no report is double-attributed or lost between snapshot publish
>   and pending consume.
> - OS per-task timers/external event sources/persona producers do not directly mutate
>   ready/pending/counters; via D215 seam they register a release/event request (atomic
>   pending bit/sequence/bounded queue entry with captured tick/generation or next-
>   generation marker) that coordinator drains/applies at boundary. Repeated/duplicate
>   reports follow D195 ordinary-release semantics; bounded queue/bitmap/coalescing
>   capacity/overflow counters/errors/ring records declared. If D213 cannot publish (no
>   free snapshot buffer), coordinator skips/coalesces boundary publication and D194 pending/
>   timer requests persist to next successfully published boundary with lost/coalesced
>   counters/alerts (no silent loss); D213 overflow and D194 pending/discard rules align.
> - Determinism/ordering: boundary transaction is sole linearization point; same-boundary
>   period+event coalescing and same-tick priority/task-table ordering are guaranteed by
>   coordinator processing order, not wall-clock race order. Tick remains single 64-bit
>   controller tick (D180) advanced only by authority; timer jitter/drift/late/skip/stuck
>   per D84/D109/D116/D195; OS equal-priority peer time slicing/round-robin remains
>   dispatch policy D172. Skipped boundary (D213 pool exhaustion) does not consume pending/
>   period requests and leaves latest published boundary/tick-gap detectable; later
>   successful boundary consumes requests with generation attribution.
> - Stop/real-time/tests: D210 stop-initiated prevents new boundary publication/dispatch;
>   pending/ready after stop follows D194 raises rejected/ignored and D111/D120/D210; D202
>   errors for invalid report/status; D208 compatible warm update reuses coordinator/buffers;
>   D213 reset/stop/reload releases pins; no task barrier for ordinary execution (only
>   short boundary/state transaction; D174 stands). Coordinator dispatch latency, timer
>   report enqueue/drain time, boundary transaction worst-case duration, queue/bitmap
>   capacity, interrupt masking/blocking bounds (D215/D203) are declared and included in
>   D196/D203 case matrix/RTA for tasks incl event tasks; D192 RAM includes queue/bitmap/
>   coordinator metadata; bare-metal host-paced ticks implement same transaction order
>   synchronously. Tests for concurrent timers/events before-after-during boundary/same-
>   boundary period+event/tick wrap/D213 skipped boundary/queue overflow/priority+table
>   order/stop/no duplicate-lost attribution/no task barrier/OS fixture priority inversion
>   and APIs/state machine/queue/generation capture-clear/error IDs/ring records are owed.
>
> ## LTIME force pair storage and operations (D217, normative direction; helpers/tests owed)
>
> - D190 control block stays 1KB forced values (256 x 4-byte words indexed by 4-byte
>   signal slot) + 256-bit force mask (one bit per slot); no size/ABI pair growth. LTIME
>   occupies two adjacent signal slots (lo at base, hi at base+1; D175/D181/D182/D192);
>   loader validates both slots exist/adjacent/non-overlapping/within signal_count/caps and
>   typed LTIME; maximum 128 LTIME variables with 256 slots (mixed layout bounded by slot
>   count). D192 RAM budget per slot stays 4B (LTIME 8B across two slots).
> - LTIME force set/clear/read/overlay operates on the complete 8-byte pair in one
>   D182/D215 bounded short critical section/seam transaction: both force-mask bits and both
>   4-byte value words atomic as a pair; never one bit/word alone. Host writes forced lo/hi
>   with release ordering then sets both mark bits (or updates complete pair inside short
>   section); clear/update reverse safe order so no reader sees inconsistent mark/value.
>   Core LTIME SIG write filter checks both mask bits in same short section and treats pair
>   as forced (drops whole LTIME write; dropped-write count increments once per attempted
>   pair write) if either/pair marked; half-marked/half-valued pair is invalid state that
>   API/loader/overlay/accessor reject or fail-closed protect (never produce; diagnostics
>   flag).
> - Force APIs target either 4-byte scalar slot or typed LTIME variable/base slot with pair
>   width; invalid width/pair/adjacency/misalignment/half-pair returns D202 canonical error;
>   loader/variable table identifies LTIME variables/pair slots. Debug/monitor/FFI/UI on a
>   marked LTIME return complete 64-bit lo/hi value or stale/non-authoritative marker
>   (D214), never torn half; UI pair force/clear uses pair op. Safe values/readback remain
>   8-byte lo/hi pairs (D182/D189) with same slot mapping; D213 snapshots/D214 observation
>   overlays copy complete LTIME pairs atomically; D209 warm-update preservation checks LTIME
>   type/width/pair adjacency/role and both mask/value words, rejecting/requiring explicit
>   clear on mismatch.
> - dropped-write increments once per discarded LTIME SIG write pair (not per word);
>   optional per-slot/race counters may exist but never replace pair semantics. Concurrent
>   host force set/clear, task LTIME write, snapshot publication, egress/stop overlay, debug/
>   readback and warm-update role validation serialized/atomic per D214/D215/D182; tests
>   with fake seam interleavings prove no half-marked pair observable, no half-lo/hi mixed
>   read on marked LTIME, API/loader reject half targets, pair clear/set ordering, 128-LTIME
>   capacity/mixed layout, warm-update rejection/retention, debug stale/forced marker,
>   D196/D203 overhead. Pair-index/alignment rules, helper prototypes, loader/UI/debug
>   integration, D202 error IDs, filter/overlay/accessor pair semantics and tests owed.
>
> ## Per-task state storage and authoritative STUCK judgment (D218, normative direction; layout/APIs/tests owed)
>
> - Public `odi_task_state` layout (D176 exact pair/version table; exact fields/offsets/
>   alignment/static assertions in v2/D171 table) is host/caller-owned as an array of
>   `task_count` entries (loaded task count <= D192 caps.max_tasks/structural limit;
>   loader/deployment validates), attached via D200 `odi_runtime` task-state pointer/
>   task_count/ctx-task mapping. Core allocates/frees nothing and has no file-scope mutable
>   state; host zero-initializes/keeps array valid through load/run/stop/reload/D179 join-
>   timeout/teardown (D198/D179). D192 RAM/per-task size/platform tables include
>   `odi_task_state`; caps/size mismatch rejects load/deploy (D202 error). Reload resets
>   all counters/pending/progress/state via core reset path (D111/D195); stop preserves
>   for post-mortem (D119/D120); power cycle/control-block reset clears (D190/D168/D197).
> - Fields: D177 packed 32-bit atomic control/status word (pause/halted/fault-latched/
>   breakpoint/resume-skip/execution-state bits; exact allocation in D173/D215 field table);
>   task identity/index/task_id; D195 saturating u32 counters (releases,busy_skips,pause_skips,
>   stuck_window,overrun_starved,published instruction count,dispatch_mark,events_raised/
>   coalesced/discarded,publish_request,optional race/overflow); D194 pending event bit;
>   execution state (at least READY/RUNNING/IN_NATIVE_BLOCK/PAUSED/STOPPED/UNSCHEDULED);
>   task-private local per-pass instruction count/dispatch mark (owning task only, no lock)
>   plus authoritative progress generation/last-published-progress and publish-request/ack
>   fields. Task-private fields not read/written by other threads without seam; shared
>   control/counters/pending/published/state transitions only per D173/D215 field table via
>   bounded short section/atomic seam operations.
> - Progress publication/confirmation: owning task updates local instruction count/dispatch
>   mark per instruction/pass; at dispatch, slice boundary, pass end, pause/fault/stop,
>   each controller tick boundary while running, and when release/accessor/coordinator sets
>   publish_request (serviced at next step boundary), publishes progress/count/state to
>   shared task-state under seam release/acquire order. D190 accessors return consistent
>   latest published snapshot without task running; D216 coordinator boundary/release uses
>   shared state plus publish-request/ack handshake.
> - STUCK/STARVED decision: D216 coordinator performs stuck/starved/overrun/busy/pause
>   accounting in boundary transaction from authoritative progress/execution state, not
>   old shared count. D129 paused never stuck/reads nothing; first pass exempt (D108/D116);
>   if task RUNNING/IN_NATIVE_BLOCK or unserviced publish_request, coordinator sets request
>   and waits up to declared bounded window for publication/ack before judging progress
>   (never STUCK from old snapshot); task inside native block (D114/D148/D179) is not
>   declared stuck on interpreted-instruction no-progress—handled by D148/D179 join-deadline
>   and D211 supervisor paths. READY-but-not-dispatched/starved accounted busy/starved/
>   unscheduled per D116/D195 distinct from no-progress stuck; STUCK declared only when task
>   had interpreted execution opportunity/state confirmation and across ten consecutive own
>   period releases (non-paused/non-first-pass) authoritative progress did not increase,
>   then follows single D119/D94 stop path. If progress cannot be confirmed within declared
>   bound (missing ack outside declared native-block state), record cause and follow
>   declared fault/safe-stop path (D148/D179/D211/D202), never guess.
> - Coordinator/boundary/diagnostics: D195 release API applies D84/D95/D111/D116/D129/
>   D194/D216 accounting in dispatch-consistent order; D208 compatible warm update keeps
>   same task/state layout (incompatible stop+full reload); D210 stop phases/cause
>   arbitration; D190 accessor consistent snapshots; core no callbacks/OS. Exact layout/
>   offsets/static assertions/bindings/D192 table/progress-state machine/APIs/loader/error
>   codes/ring records/native-block enter-exit hooks/coordinator logic/D116-D195 text/
>   tests (slow slice/native block/OS preemption/paused/unscheduled/first pass/true infinite
>   loop/ten releases/publish-request/ack timeout/native-hang D148-D179/D211 safe stop/
>   accessor consistency/concurrent query-release/D203 RTA overhead) are owed.
>
> ## Debug access model: published views, paused snapshots and API-only mutation (D219, normative direction; APIs/tests owed)
>
> - RUNNING tasks: debugger/DAP/monitor reads only published views/API snapshots, never raw ctx
>   fields/raw live signal array: D190 accessors + D218 `odi_task_state` consistent snapshots
>   (state/control/progress/counters/generation/tick/stale tags), D213 published input
>   snapshot views, and D214 force-overlaid authoritative signal views (marked slots return
>   forced value with source/stale tags, never raw live as valid). Core read/snapshot API
>   returns consistent copies with tick/generation/task state/source/staleness markers;
>   cross-task/multi-slot strong consistency requires D140/D154 handshake or explicit pause/
>   stop as documented.
> - PAUSED/STOPPED authoritative snapshot: pause/resume/step/stop requests go through D191/
>   D207 gateway and core APIs; pause/step takes effect at safe step boundary (D96/D111/
>   D142; native blocks wait return/D148/D179; D89 pause affects owning task only unless
>   controller stop D119/D210). After pause/stop ack/quiesce, debug snapshot API returns
>   consistent copy of pc, flags, err, halted, 16-register block, breakpoint table/count,
>   pause/state, task/ctx identity, tick/epoch and D218 task state/progress. Raw
>   `odi_vm_ctx` offset reads are authoritative only when task suspended/stopped or
>   controller stopped (D38/D198 offset view for that case); while running direct offset
>   reads of ctx fields/raw signal slots are documented non-authoritative/prohibited
>   (debugger/DAP/bindings use snapshot/published-view APIs). Step executes one instruction
>   then pauses with D142 resume-skip; breakpoint add/remove/clear/list applies under
>   D215 field-access/seam rules visible next step boundary; all privileged debug requests
>   (allowed/denied) produce D207 durable audit (principal/role/session/source, target/
>   result/reason, no secrets).
> - API-only mutation: public core APIs + regenerated bindings/DAP for pause request,
>   resume, single-step, controller stop request/status/cause (D119/D210), breakpoint
>   add/remove/clear/list, consistent debug snapshot/read view, register/pc write, variable/
>   signal write, required control/state accessors. Every API validates pointers, D176 exact
>   pair, loaded/armed/task/index/bounds/state, returns D202 canonical errors, outputs only
>   on success (D198). Register/pc/execution-state writes only while task PAUSED/STOPPED or
>   declared safe quiescent point; signal/variable writes while running use D191/D214/D215
>   privileged write/force observation rules (force overlay authority/audit), never direct
>   raw memory writes by debugger/binding; D125 direct host control-face writes remain API-
>   only. Warm-update/reset/epoch changes invalidate stale debug session snapshots/requests
>   (D208/D206/D212): debugger refreshes epoch/state and re-acks; no blind write across
>   epoch change.
> - Concurrency/memory model: shared debug/accessor/snapshot fields follow D173/D215 field-
>   access table (task-private never read directly by debugger; shared via seam atomic/
>   short section; snapshots copied only under safe/paused state or from published atomic/
>   seqlock-consistent copies with explicit staleness); debug APIs never race task execution/
>   stop/warm-update; D216 coordinator supplies consistent tick/state; D213/D214/D218 are
>   only running read paths; D196/D203 includes debug snapshot/API overhead if enabled in
>   target profile; DAP/FFI/Rust/C bindings expose only safe APIs (no direct field writes;
>   const reads only for suspended/stopped snapshots). API prototypes/coherence/source tags/
>   pause-step ack/native-block wait/breakpoint atomic rules/write validation/epoch checks/
>   gateway roles/audit/negative+concurrency tests owed.
>
> ## Stop-readback status capture (D220, normative direction; API/record/hooks/tests owed)
>
> - Normal joined stop order: quiesce bus input copy/output egress -> stop/join tasks
>   (D148/D179) -> unforced safe/zero values + forced hold -> one final port output write
>   -> port samples actual output/readback after final write within declared max readback
>   time/port time bound (if no readback declarations record no-readback status) -> write
>   one-shot stop-readback status capture -> thereafter only status/fault/audit records;
>   no program execution, normal bus egress or normal input writes after stopped.
> - Dedicated stop-readback status API/record (not normal input snapshot/D213 generation):
>   contains at least stop cause/primary+secondary causes (D210), tick/epoch, per readback
>   slot/target output identity, sampled actual output/readback value (LTIME complete lo/hi
>   pair; D182/D217), safe/forced/actual status, validity/success/timeout/failure/stale
>   reason, max-readback-time/no-readback-configured status, port passivation/safety-
>   supervisor status where applicable (D211). Not written into program-visible input
>   snapshot as a running input boundary; programs stopped/cannot read; D110/D210 input
>   snapshot zeroing and D213 running pool uncontaminated. Host/tool/DAP/MCAP/log read via
>   stopped-status/debug snapshot API (D219) or ring/status/log record.
> - D153 after-final-write status-only rule explicitly includes this single final stop-
>   readback status capture as status/diagnostic record, not normal input update/bus write;
>   no other input writes/egress/program steps; one-shot (no periodic updates while stopped;
>   new stop/reset cycle may replace per declared rules).
> - Failure/timeout/no-readback/join timeout: readback not reaching expected/safe/forced
>   within declared max readback time or sampling/driver failure -> record failed/timeout/
>   stale reason/status/ring/alarm (D202 error where applicable; port may passivate/trigger
>   hardware safety supervisor per D211/declaration), remain stopped, no automatic restart/
>   retry loop beyond declared one-shot sampling; D179 join timeout performs no readback
>   (timeout cause/port watchdog/hardware safe state/status only); D167/pre-manifest boot
>   failure uses port/hardware default safe state no manifest readback; running-cycle
>   readback stays D189/D174 next-boundary behavior.
> - Consistency/ownership: stop/readback status writes/reads use D143/D215 seam/bounded
>   short section/field table; readback slots remain dedicated program-read-only/non-
>   forceable input status slots (D189); LTIME/readback pairs complete atomic D182/D217;
>   privileged stop/readback requests/authorization via D191/D207 gateway/audit; readback
>   API returns consistent snapshot with validity/tick/epoch; D190/D218 task state remains
>   post-mortem preserved (D119/D120/D195); D208 warm-update stop/rollback paths follow
>   D210/D199; core no OS/crypto calls. Public API/record schema/D176 pair if pointer struct,
>   port hooks/max-readback-time/passivation, D153/D110/D189/D210/D219 text updates, ring/
>   MCAP/DAP/UI/audit integration and tests (normal/failure/timeout/no-readback/join-timeout/
>   pre-manifest/LTIME pair/force/readback slot/port hardware interaction/D202 errors/D196-
>   D203 if profile includes stop-readback) owed.
>
> ## Lifecycle state-transition matrix and core-enforced initialization (D221, normative direction; matrix/APIs/tests owed)
>
> - Normative lifecycle matrix: rows = state elements (signal array incl all declared slots/LTIME
>   two-slot pairs, input snapshot/D213 pool entries/pins/validity, force mask/forced values/
>   dropped-write, 64-bit tick, control block stop/request/status/cause/reset cause/boot token/
>   epoch/image epoch, D218 task_state/control word/counters/event pending/local progress/
>   publish request/execution state, ctx register block/pc/flags/err/halted/breakpoints/pause,
>   image/old image/tables/epoch, running readback slots/validity, D220 stop-readback status
>   record, diagnostic ring/log/audit, debug session/epoch, D90 retained vars deferred);
>   columns = cold power-on, external/hardware reset, watchdog/brown-out/clock/software reset,
>   same-power-cycle reload, normal joined stop, D179 join-timeout stop, D94 post-commit fault
>   stop, D199/D208/D209 warm-update commit, D205/D208 explicit rollback, pause/resume/fault/
>   restart, load/init/teardown; each cell names action zero/reset/keep/overlay/pin/read-only/
>   clear/record and ruling reference.
> - Core-enforced v2 load/init/reload/reset initialization: before arming/resuming, v2 API
>   zeroes caller-provided valid storage: 16-entry register block, signal array for declared
>   signal_count/layout (incl complete LTIME two-slot pairs bounded by caps), input snapshot/
>   D213 pool entries/pins/validity, running readback/stop-readback status validity, ctx
>   execution state (pc/flags/err/halted/breakpoints/pause), D218 task_state execution/
>   counters/event pending/progress/state/control bits per operation, declared baseline
>   values; core does not allocate/free/copy buffers (zeroing is explicit API write to valid
>   caller-owned storage allowed by D198); host/caller provides valid storage/lifetime and
>   no longer must pre-zero v2 load buffers; host.h/D87/D99 docs/headers updated; frozen v1
>   contract/legacy v1 load keep v1 behavior (host-zero obligation documented there);
>   rejected load leaves un-armed/no partial mutation (D198).
> - Operation semantics: cold/power-on/reset clears force mask/values/dropped-write, tick=0,
>   new boot token/epoch, reset cause from protected port storage, signals/registers/input
>   snapshot/readback/stop-readback validity/task counters/event pending/progress/breakpoints/
>   pause/fault latch, retains ring/log/audit per policy, invalidates debug sessions, D211
>   hardware safe state until explicit reset/recovery, no auto restart D120. Same-power-cycle
>   reload: zero/reset signals/registers/execution state/counters/event pending/progress/
>   breakpoints/pause/fault latch/input snapshot/readback validity/stop-readback status per
>   matrix; preserve force marks/values, continuous tick, boot token, reset cause (not a
>   reset), control force fields; after zero baseline host overlays forced values onto all
>   marked slots (complete LTIME pairs) before first input snapshot/egress D130/D153/D178/
>   D214/D217; retain ring/stop record/audit per D120/D207; epoch/image updated, old buffers
>   released per lifecycle/warm-update rules; host/tool force UI remains valid token unchanged
>   D212. Normal joined stop: D153/D169/D189/D220 safe/zero/forced final write + one-shot
>   stop-readback status; input snapshot/D110/D210 stopped state/readback validity per matrix;
>   preserve fault/stop cause/primary+secondary causes/per-task counters/event/task status
>   post-mortem D119/D120/D195; breakpoints/pause per matrix (not silently carried into next
>   run); no execution/egress/input writes after stopped; explicit reload/power cycle to run.
>   D179 join-timeout stop: no host fill/final write/readback; timeout cause; port outer
>   watchdog/D211 supervisor owns outputs; hold memory/control block/stacks until reset;
>   input snapshot/program stopped per matrix; force/marks persist until reset/reload per
>   D197/D168; no mixed state. D94 fault stop: err latch preserved until reload; signals
>   safe/zero/forced final write + stop-readback D220; counters/post-mortem preserved; stopped
>   until explicit reload/power cycle; no auto rollback. Warm update/rollback D199/D205/
>   D208/D209: compatible commit preserves signal array/force/tick/boot token/applicable
>   control fields/declared slots, resets internals/counters/event pending/progress/input
>   snapshot pool/D213 generation/epoch/readback validity/stop-readback status per matrix;
>   old image/tables pinned read-only; rollback controlled switch preserving current signals/
>   force/tick/control fields, resetting internals/counters/events, not snapshot rewind; epoch
>   increments; incompatible topology/role fallback stop+full reload.
> - Ordering/evidence: reload zeroing before any new pass/input snapshot/egress; preserved
>   force values/marks never lost (stored control block and re-applied after baseline clear
>   before first snapshot/egress; forced slots return forced value, unforced baseline zero/
>   initial); LTIME pairs complete D217; readback/status/stop-readback validity cleared until
>   sampled; readback slots read-only non-forceable; D212 token/cause/UI/reapply + D207
>   audit; D220 stop-readback valid only stopped/cleared/overwritten per matrix. Table-driven
>   tests with dirty buffers (register/signal/LTIME/task_state/readback/stop-readback/
>   control/ring/audit), cold/reset variants, reload force preserve/overlay order, normal
>   stop/D220, D179 timeout, fault stop, warm commit/rollback, incompatible fallback,
>   rejected load un-armed/no partial mutation, Rust/C binding tests, load/reload/reset
>   zeroing cost measurement in startup/load and D196/D203 if profile includes, docs/header/
>   comment consistency and D87 deterministic load enforced by v2 APIs are owed; v1 old
>   entry unchanged. Matrix/API prototypes/header/bindings/zeroing implementation/host.h-D87-
>   D99-D220 sync/tests are owed.
>
> ## Representation contract and bit-pattern helpers (D222, normative direction; assertions/helpers/tests owed)
>
> - Supported C89 targets must satisfy: `CHAR_BIT == 8`; exact-width `odi_i8`/`odi_u8`,
>   `odi_i16`/`odi_u16`, `odi_i32`/`odi_u32`; binary two's-complement signed representation
>   with no trap representations for `odi_i16`/`odi_i32`/`odi_i8`; sign extension/negation/bit
>   patterns matching two's complement; little-endian image/ring serialization independent of
>   host byte order; no reliance on arithmetic right shift of negative signed values;
>   supported compiler/target matrix documented (all current GCC/Clang/ARM/x86 and
>   C23-conforming compilers expected); non-two's-complement hosts unsupported (no "every
>   C89 host" promise).
> - C89-compatible compile-time static assertions (typedef char/negative array-size constant
>   expressions, no C11 `_Static_assert`) check widths and two's-complement representation
>   (e.g., `-1 & 3 == 3` vs ones' complement/sign-magnitude) and constant-expressible bounds/
>   trap assumptions; failing targets fail the build. A port/init runtime self-check helper
>   returns a D202 canonical error/refuses initialization if assumptions fail; negative
>   build/test cases simulate non-two's-complement checks and prove the C0 gate red.
> - Centralized bit-pattern helpers provide unsigned<->signed reinterpretation, sign
>   extension/narrowing, `ODI_I32_MIN`/mask constants, negation/division edge handling, and
>   D175 two-word 64-bit arithmetic/compare/shift/convert with exact documented bit semantics.
>   Replace implementation-defined conversions/assumptions in vm.c/sched.c/hal.c/ring.c/
>   asm.c and tests with helpers: `ari_wrap`/`ari_add`/`ari_sub`/`ari_mul`/`ari_div` INT_MIN
>   constant, `rd_i16`, comparisons/sign extension, REAL/typed ops D183/D162, constant-table
>   decode D160/D184, tick/LTIME pair conversions D180/D182; no signed overflow/negative
>   signed shift/out-of-range signed casts outside helpers.
> - D26 wording is scoped to "every supported two's-complement C89 host satisfying this
>   representation contract" (not every C89 host); v1 image/opcode/API/ABI remain frozen
>   (clarification/helpers land in v2 spec/shared header/docs as applicable). Table-driven
>   boundary/negative tests cover i8/i16/i32/u32 INT_MIN/0x80000000/-1/0xFFFF/0xFFFFFFFF,
>   sign extension/narrowing, unsigned wrap, INT_MIN/-1 division, compare/order, 64-bit
>   two-word carry/borrow/compare/shift/convert, REAL bit patterns/typed conversions, ring/
>   image/constant decoding, helper optimization, compile-time non-two's-complement negative
>   proof; D196/D203 measures helper overhead if not optimized away. Assembly literal
>   parsing/emission/strtol range assumptions and C library/char-width assumptions audited;
>   future non-two's-complement targets require a separately ruled bit-pattern API/
>   implementation; header helpers/assertions/port-init check/error ID/rewrites/matrix/tests/
>   docs owed.
>
> ## Standard function blocks, bounded CALL/RET, native blocks and host layers (D223, normative direction; tables/opcodes/ABIs/tests owed)
>
> - Standard function blocks in v2 core: v2 defines SR, RS, R_TRIG, F_TRIG, CTU, CTD, CTUD, TP,
>   TON, TOF and needed timer/counter/edge operations with explicit per-instance state layout
>   (state bits/elapsed/edge/counter/output/status) held in the image variable/instance/state
>   table or declared caller/host-owned instance-state region via signal slots (no hidden
>   static mutable state; T-2/multi-instance); compiler declares instances/state slots;
>   loader validates layout/types/caps; exact opcode/instruction IDs/encodings/operands/
>   semantics and D202 error IDs fixed in v2 before implementation. Timer semantics use single
>   controller tick and D180/D181 64-bit ceil/never-early helpers (threshold in ticks, preset
>   0 first evaluated tick, elapsed low bits/wrap, TIME/LTIME/REAL D181/D183); input uses
>   released/input-boundary snapshot D150/D213/D216 with deterministic update/edge per
>   controller tick/task release; FB instance state visible to D219 debug snapshots/
>   monitoring, reset/preserved per D221/D208/D209 lifecycle, counted in D192 RAM/D196/D203
>   measurement; FB semantics separate from D194 task-event latch and D216 boundary event
>   consumption.
> - CALL/RET bounded image-local calls: v2 CALL/RET support only calls within validated
>   image/code segments with explicit calling convention: static call graph acyclic/non-
>   recursive (loader/compiler rejects recursion/calls to missing/out-of-range targets),
>   bounded max depth/stack size/frame layout declared in v2/caps; call stack/frames caller/
>   host-owned task/runtime/ctx storage (no core heap/global state; validated pointers/state
>   D198/D176); parameters/results use defined registers/signal/constant/stack layout fixed
>   by v2; every callee instruction counts toward task D80/D108/D121 instruction bound and
>   D132 step check; CALL/RET never synchronously invoke host/native block/network/CNC motion/
>   slow-ring function tables inside a VM pass; invalid/overflow/recursive/unloaded targets
>   return D202 errors; exact opcode encodings/frame format/error IDs/stack caps fixed before
>   implementation.
> - Native function blocks: v2 defines a versioned C ABI (D176 pointer-passed structs/
>   signatures for instance state, declared inputs/outputs, tick/context/error returns;
>   instance state caller/host-owned or image-declared; reentrancy/thread/task/FPU context/
>   save-restore per D135/D183/D198/D192) and a build-time static block registry mapping
>   block ID/version/type/signature to linked C implementations (no runtime dynamic loading;
>   loader rejects missing/incompatible/version-mismatched/unregistered block IDs and D41
>   linked-build absence with D202 errors). Native blocks remain trusted code per D106 (may
>   reach any memory) and have no default time bound D114: hard-real-time task admission
>   requires target profile/case matrix declaring the block and measuring/analysing its
>   worst-case execution/blocking contribution within D196/D203 C_i/response-time analysis
>   (D215 bounded critical-section/blocking rules; D148/D179/D211 safety paths on hang/
>   error); without declared/measured bound the block is not admitted to tasks requiring v2
>   D196 fitness claim (explicit non-fitness/declared-risk profile only). Errors/returns stop/
>   route via D94/D119/D202; interpreted and native implementation of same block share v2
>   interface/state contract so build swaps implementation without program change; native
>   block state/layout participates D221 lifecycle/D208 layout compatibility/D209/D219.
> - 61499 layer: core never implements ECC execution/event routing/object tables. D25 ECC/
>   algorithms compile via L1 into ordinary v2 bytecode/instruction stream; host/L5 (D21/D22
>   event tier) owns event queues/routing and interacts with D194 task events through an
>   explicit host adapter (no shared hidden state; D194 latches task events for D216 boundary
>   consumption; 61499 event buffers/queues stay host/L5). 61499 FB type/instance/event/data-
>   connection/ECC object tables are not v2 core tables; when concrete 61499 lands they are
>   carried in separately ruled v3/extension schema (D188 TLV/extension or host/L5 config;
>   not mixed into v1/v2 standard-FB variable-table rows) with own version/layout/validation/
>   tests.
> - CNC/G-code layer: D42 G-code motion-FB service calls are host/L5 hard-real-time thread/
>   pass-external service calls (host function table/D43 slow-ring/event-ring rules or host-
>   side service API), not VM synchronous CALLs inside a task pass; G-code compilation to
>   bytecode + signal/service boundaries belongs to L1 opendiads-gcode/P3 CNC design with its
>   own versioned service interface/table, unlocked with P3 CNC demand (currently deferred);
>   core gains no CNC/network/motion opcodes or hidden host callback; CALL/RET remain image-
>   local only; D43 external function tables remain host-side slow-ring/event-ring never
>   inside hard-RT pass.
> - Lifecycle/caps/evidence: all standard-FB/native/CALL state included in D221 state-
>   transition matrix, D192 per-instance/per-block/call-stack RAM/caps tables, D208/D209 warm-
>   update layout compatibility/preserve (FB instance counts/state layout/native table changes
>   -> stop+full reload; compatible resets/preserves per matrix), D219 debug snapshots, D202
>   errors and D196/D203 case matrix/RTA/measurement. FB state layouts/opcodes/semantics/
>   tests; CALL/RET frame/stack/call-graph/cycle/depth/instruction-bound/compiler support;
>   native ABI/registry/version/signature/state/thread-FPU/error/admission/WCET tests; 61499
>   host adapter/extension deferral boundary; CNC service boundary/P3 unlock spec; compiler/
>   bindings/toolchain/D192/D221/D208/D209/D219 docs/tests owed.
>
> ## Numeric fault policy and type-safety boundaries (D224, normative direction; tables/validators/tests owed)
>
> - Numeric faults remain strict fail-fast: integer division by zero latches
>   ODI_BC_ERR_DIV_ZERO (0xA1) and follows D94/D119 controller stop; REAL->INT/DINT
>   conversion of NaN, +/-Inf or out-of-range latches ODI_BC_ERR_REAL_RANGE (0xA5) and
>   follows D94/D119 controller stop; no silent saturation, clamping, zero-substitution or
>   truncation-to-sentinel. Integer ADD/SUB/MUL wrap modulo 2^32 two's complement and
>   INT_MIN/-1 wraps to INT_MIN per D26/D222; REAL arithmetic/div-by-zero, NaN/Inf/sNaN/
>   compare/rounding/canonical qNaN 0x7FC00000/conversions follow D183 IEEE binary32
>   (REAL div-by-zero yields IEEE +/-Inf/NaN, no DIV_ZERO fault); TIME u32 ms/LTIME u64 ns
>   two-slot pair wrap D181/D217; structural/memory/task/bound/stop/native safety faults
>   follow D94/D119/D148/D179/D211; programs check range/NaN/compare before conversion to
>   avoid stopping the controller (D105 visible IEC behavior, no conformance claim).
> - Type/bit-pattern/conversion contract: exact per-type valid values/conversions/display
>   rules for v2 variable/native/FB/debug/manifest surfaces: BOOL canonical 0/1 with
>   non-0/1 handling fixed per operation (typed conversions/logical/standard-FB/force/safe/
>   readback/debug APIs reject or canonicalize per table; untyped raw SIG does not silently
>   reinterpret as BOOL without a defined rule); INT/DINT any two's-complement bit pattern
>   in declared width; TIME any unsigned 32-bit value; LTIME complete 8-byte lo/hi pair
>   only (half-pair rejected D182/D217); REAL any binary32 bit pattern incl NaN/Inf/sNaN
>   (copies/load/store/constant preserve bits; arithmetic canonicalizes NaN per D183; no
>   trap/exception flags); extension types validated by extension descriptors D188; safe
>   values/readback/force targets loader/API validate type/width/LTIME-pair/range/role per
>   D189/D182/D214/D217; typed conversion opcodes round nearest-even/range-check per D183;
>   exact integer/REAL/BOOL/TIME/LTIME conversion table and D202 error IDs fixed in v2
>   contract.
> - Type-safety layers/trust boundary: compiler/L1 emits type-correct v2 typed opcode
>   sequences/type references (no runtime type tags D137); loader validates variable table
>   names/types/slot widths/LTIME pair layout, constant table type descriptors, extension
>   type references D188, standard-FB/native block interface/instance-state declarations
>   D223, safe/readback/force-target type rules, signal-slot caps/overlap, and all loadable
>   typed-opcode operands referencing typed descriptors/widths; VM remains untagged and raw
>   SIG/register operations trust the loaded image/compiler for type correctness (memory
>   safety/bounds still enforced; malformed images that pass loader but mix raw bits cannot
>   be fully detected by untagged VM). Production real-hardware/security-gateway deployments
>   rely on D167/D204 signed/verified images and trusted toolchain; unsigned/manual/debug-
>   modified images are allowed only in explicit non-production simulation mode
>   (D167/D191/D204/D100); raw scripts/FFI must use typed APIs. Debug/force/safe/readback/
>   API surfaces (D189/D214/D219/D190/D218) are typed boundaries: validate target variable
>   type/value/pair/range/BOOL/NaN rules, reject illegal values with D202 errors, never
>   silently coerce; register/pc writes via D219 paused/stopped API are raw-bit except where
>   a typed variable rule applies; D219 debug snapshots/display interpret values by variable
>   type; D223 native/FB inputs/outputs use the same type contract.
> - Error/audit/measurement: every numeric/type fault or rejected typed access produces its
>   D202 canonical identifier/cause/task/program/tick; controller stop records fault through
>   D119/D210/D220/D207/D186 as applicable; denied/illegal debug/force/write requests audited
>   per D207/D191; D196/D203 case matrix/measurement includes loader/typed-access/bounds
>   check overhead; D221 lifecycle matrix includes error-latch/typed-state reset/preserve;
>   future recoverable/saturating numeric policies or explicit safe-conversion error-handling
>   opcodes require separate rulings/APIs and never change default semantics retroactively.
> - Owed: complete per-type tables and opcode/error IDs; loader typed-table/descriptor/
>   typed-opcode/FB-native/safe-readback-force validation; typed debug/force/write/read/safe/
>   readback API validation and D219/D214 integration; unsigned non-production mode/trust-
>   boundary docs; tests for DIV0/REAL_RANGE faults/stop/audit, integer wrap/INT_MIN/-1,
>   REAL NaN/Inf/sNaN/rounding/div-zero, BOOL noncanonical, TIME/LTIME pairs, extension
>   types, malformed/manual image untagged limitations, force/safe/readback/debug illegal
>   value rejection, signed/unsigned mode, D196/D203 overhead.

>
> ## Diagnostic observability record kinds, timeline and loss APIs (D225, normative direction; tables/APIs/tests owed)
>
> - Canonical append-only kind/domain/status/payload registry fixed in v2 contract/header before implementation: stable numeric IDs with reserved ownership partitions (core runtime reserved, host/system, vendor/experimental extension, reserved) covering existing PASS_BEGIN 0x01/PASS_END 0x02/FAULT 0x03/BUS 0x04, owed D119 no-fault stop kind, timeline/lifecycle marker kind, and diagnostic events (stop-readback success/failure/timeout D220, safety supervisor/watchdog D211/D179, dropped force writes D214/D178, event latch/coalescing/discard D194, snapshot-pool exhaustion/coalescing D213, coordinator late/skipped boundary D216, bus/protocol faults D141/D193, performance samples D170/D196, readback failures D189). Each kind defines error_domain namespace, status bits/values, payload_a/b meanings, task_id=0 host/controller rule, unused-field zeroing; D186 32-byte layout/version/record_size unchanged; unknown kinds passed through/ignored by layer never reinterpreted; structured details in fixed payload mappings or host-export schemas (MCAP/DAP/log schema/channel), never variable-length/pointer data in the RT ring record.
> - Timeline/epoch identity and host-side clock correlation: controller tick remains sole authoritative core logical time (core never reads wall clock D133/D180); timeline segment identity = D212 boot token/epoch + D208 image epoch + reset cause; host/coordinator writes reserved timeline/lifecycle marker record(s) (task_id=0, payload carrying epoch/version/cause; exact encoding fixed in v2) and/or snapshot metadata exposes current timeline identity so records surviving cold reset (tick zeroed), reload, warm commit, rollback or image epoch change are attributed to correct segment. Snapshot/export APIs return clock-mapping metadata: controller tick at snapshot, host monotonic-clock sample, optional wall-clock sample with source/monotonicity/calibration/skew/NTP-jump flags; host maps tick to host monotonic/wall time for display/MCAP/logs while preserving original tick/seq/timeline/epoch and recording mapping method; wall time never written as core time; privileged audit host-time+controller-tick correlation D207 uses same timeline identity and deployment-declared method.
> - Layered loss/drop accounting and API: keep D186 ring definitions (written, overwritten, surviving window oldest/newest seq, truncated, per-reader gap from reader-owned last_seq, never shared unconsumed counter). Add D176 exact-pair snapshot metadata/status structures and accessors (D190/D218 style) exposing ring window/overwrite/truncation/seq range/current timeline identity/epoch and per-source/per-channel/per-reason pre-ring drops and adapter drops (disabled/zero-capacity ring, source queue full, coalescing/discard, snapshot-pool exhaustion, rate-limit/write-failure, host/OS/export/MCAP/DAP queue loss), with monotonic/saturating counter rules, lifecycle reset/retain per D221 and explicit diagnostic reset only (normal snapshots never mutate counters). Writes remain nonblocking, allocation-free, overwrite-oldest under D144/D215 short critical section; diagnostic loss counters/alerts/status queryable by host/tools/DAP/metrics, loss classes distinct (no double counting). Adapters preserve seq gaps/loss counters/timeline/epoch in exported data and report own drops back to diagnostic counters/status. Diagnostic channel remains droppable per D207 and never serves as privileged-audit evidence; privileged-audit loss/failure stays fail-closed per D207.
> - Evidence/owed: tables/structures for kind/domain/status/payload/partitions, timeline marker encoding/ring descriptor/snapshot metadata/version rules, clock-correlation API and MCAP/DAP/log/FFI mapping, loss-counter/status/alarm/reset APIs; tests for exact record layout/LE/version/size, unknown-kind pass-through, assigned kind payload/domain/status, timeline markers across cold reset/reload/warm commit/rollback/image epoch/tick reset, clock mapping sample/monotonicity/NTP-jump/uncalibrated flags, ring overwrite/truncation/per-reader-gap/pre-ring drops/disabled-ring/multi-source multi-reason counters, counter saturation/retention/reset, D207 diagnostic-vs-audit isolation, D215 seam multi-producer/snapshot concurrency, adapter gap/epoch/loss preservation, D170/D196/D203 overhead measurement.

>
> ## Ruling-to-implementation/test traceability (D226, normative direction; ledger/gate/backfill owed)
>
> - Single repository-owned machine-readable ledger keyed by ruling ID: every `## Dnnn`
>   entry in `.agents/memorys/decisions.md` maps to exactly one row/group keyed by the
>   stable ruling ID (sub-items only under that ID; no second numbering system). Fields:
>   ruling ID, title/summary pointer, status enum (`ruled-not-built`, `deferred`,
>   `implemented`, `verified`, `superseded`), layer/slice, implementation pointers
>   (files + symbols/APIs/headers; empty only where status allows), test pointers (test
>   file/case names and/or command/gate leg), evidence (how verified/last gate/command
>   identifier; never secrets/large outputs), doc pointers (contract/architecture/README/
>   plan), deferred unlock condition/reason (required for `deferred`), supersedes/amends
>   links where applicable. Plain text YAML/TSV/JSON in the repo's Python-gate style, no
>   external service/tool account.
> - Status discipline/bidirectional consistency: `ruled-not-built` may omit impl/tests
>   but retains owed/decision/plan pointer and cannot disappear; `deferred` must name its
>   unlock condition; `implemented` requires an existing implementation path/symbol and
>   non-empty test pointer; `verified` requires existing named test/command/evidence and
>   a named verification path; any document/plan/decision claim of done/tested/implemented/
>   verified must match a `verified` (or applicable implemented) ledger row with real
>   evidence (extends C5 wording checks). Every `## D` entry has exactly one ledger row;
>   every ledger ruling ID resolves to an existing D entry; `superseded` links to an
>   existing successor; duplicates/orphans/unknown status values fail the gate.
> - Generated views/document reconciliation: ledger is the source for a generated/
>   bot-checked traceability matrix and owed/deferred/defect summary view (e.g.
>   `docs/traceability.md` and/or generated PLAN/README regions), never hand-edited (C4);
>   traceability gate reconciles PLAN/status/README owed/defect/deferred summaries with
>   the ledger-generated view while `status.md` keeps its <8000-byte resident cap and links
>   details to the ledger/plan; `gate-ruling-evidence`, `gate-doc-recon`, `gate-memory-
>   digest` remain complementary.
> - Gate/workflow: add `scripts/gate-traceability.sh` (plus checker helper) wired into
>   `scripts/check.sh` and CI; first backfill classifies D1-D257 honestly (`ruled-not-
>   built` for v2 docs-only rules, `deferred` with unlock condition where applicable,
>   existing v1 implemented behavior/tests/code pointers where real, never pretending v2
>   obligations are done); sabotage/negative fixtures observed red per C0 (missing row,
>   orphan ID, fake impl/test path, implemented/verified without test/command, deferred
>   without unlock, contradictory done claim, duplicate row, generated view drift). Every
>   new ruling lands with its ledger row; implementation slices update the row and
>   reference the ruling ID in commit/plan/test links; docs-only commits run affected fast
>   gates, code/test verification still runs real check.sh/CI test legs (a static ledger
>   check does not replace test execution or certification-grade coverage); no external
>   requirements SaaS/ReqIF tooling now; ledger is the export source if a real
>   certification/audit need appears later.
> - Owed with explicit code/script approval: ledger schema/location, D1-D257 backfill,
>   checker/gate script, CI/check.sh wiring, generated matrix/summary view, C5 extension/
>   documentation, negative-proof fixtures/tests, plan/status/README generated region/link
>   reconciliation, process note for implementation commits.

>
> ## Execution profiles, scheduling and native-block admission (D254-D257, N0/M0 contract freeze; normative; header/bindings/layout/gates/tests owed)
>
> Normative freeze: D254-D257, 2026-12-17. This section states the profile/scheduling rules
> and required matrices for the v2 contract. Exact C types/struct offsets/field encodings,
> header identifiers/values, generated bindings, D202 canonical 32-bit registry upper-bit
> encoding, native-block metadata/checkpoint ABI byte layout, D242 numbered limit values,
> D204 manifest schema/verifier fields, validators and tests remain owed to an explicit
> D171-aligned header/contract/code slice; no code, header, binding, script or CI change is
> made by this N0/M0 documentation freeze.
>
> ### Execution profile model (D254)
>
> - One logical model: per VM/controller one logical VM/core scheduling domain (one logical
>   scheduler per core, tick-boundary coordinator, task table/task contexts/task state,
>   snapshots, control block) plus a replaceable execution provider. Image, instruction and
>   task-table formats stay profile-neutral.
> - Every VM declares exactly one profile at deployment/load: `U` or `P` (D254). No default
>   profile, no implicit switch, no silent fallback between profiles. The signed D204
>   deployment manifest carries the per-VM profile declaration and validated config/image
>   binding (D257); profile/config/manifest mismatches reject fail-closed.
> - Profile `U` is the semantic mainline: scheduler decisions, tick/release/event collection,
>   snapshot publication, instruction bound/quantum and fault/stop decisions live in the
>   logical VM/core layer; preemption occurs at interpreted instruction-step boundaries;
>   one read-only input snapshot per tick is shared by tasks (D117); equal-priority ready
>   tasks rotate in cyclic task-table order (D147); instruction bound is checked at every
>   step boundary (D132); execution providers carry execution and report time/preempt/release
>   requests through the port seam (D143/D173/D215). U OS ports run one pinned OS thread per
>   VM/core (not per IEC task); bare metal runs one CPU context per core; future multi-core
>   (D166) has one scheduler/executor per core with task bound to core-id, no runtime
>   migration, subject to explicit D166 activation and a real multi-core port.
> - Profile `P` explicitly preserves D135: one fixed pinned OS thread per IEC task with own
>   ctx/register block; OS priority mapping (D146/D172); OS preemption at arbitrary OS
>   scheduling points; per-task input snapshot at release (D152); port-declared
>   equal-priority turn or load rejection (D172); per-task timers/dispatchers; thread
>   join/stop timeout handoff (D148/D179); D135 item 10 native-block OS preemption/priority
>   policy. P is selected only by explicit profile declaration.
> - Multi-VM host composition for U: 4a one dedicated pinned OS thread per VM/core and 4b
>   several VMs cooperatively time-sliced on one shared OS thread are in scope (D255). Rules:
>   one execution owner per VM/core at a time; acquire/release at step/tick boundary with
>   barriers; handoff/queueing jitter included in D196/D203 RTA; no VM/port mutable state in
>   thread-local storage (all state in instance objects); blocking/native calls never migrate
>   mid-call; shared signals across VMs require explicit D140 handshake/D154 seqlock/D213
>   snapshot or declared handoff protocol; VM moves between groups/threads only at
>   stop/reload quiescent boundary (no hot migration); shared-thread lease-loss/stall and
>   sibling-VM fault/stop isolation matrices are defined in the N0 profile matrix below under
>   D94/D148/D179/D210/D240 fail-closed defaults. 4c worker-pool leases with per-VM/core
>   leases are explicitly deferred (D255): no implementation, ordering or claim before an
>   explicit new ruling defines lease state machine, ownership fencing, no-TLS rule,
>   jitter/RTA budget, fault/stall isolation matrix and test plan for a concrete high-density
>   host/simulator workload.
>
> ### Profile validation and error identifiers (D254/D257 N0 freeze)
>
> Canonical errors use D202 identity with the following unique low-byte compatibility
> identifiers in the D158 reserved load/config zone `0xD0-0xEF`; `0xDA-0xEF` remain reserved
> for later explicit assignments. No existing v1/v2 value moves; the D202 registry carries
> these low-byte projections with upper-bit class/severity encoding fixed in the registry
> table before implementation.
>
> | Low byte | Identifier | Rule |
> |---|---|---|
> | 0xD0 | `ODI_BC_ERR_PROFILE_MISSING` | required per-VM profile absent |
> | 0xD1 | `ODI_BC_ERR_PROFILE_UNSUPPORTED` | profile/feature unsupported by port/platform capability |
> | 0xD2 | `ODI_BC_ERR_PROFILE_MISMATCH` | config vs signed manifest vs port capability/build registry/profile placement mismatch |
> | 0xD3 | `ODI_BC_ERR_PROFILE_CONFIG_INVALID` | malformed/unknown schema field, invalid core/affinity/group/mode/path/range/limit or unknown/worker_pool mode |
> | 0xD4 | `ODI_BC_ERR_PROFILE_WARM_UPDATE` | profile change/incompatible execution ownership during warm update/rollback |
> | 0xD5 | `ODI_BC_ERR_NATIVE_BLOCK_DECL_MISSING` | U native block lacks required trusted admission metadata declaration |
> | 0xD6 | `ODI_BC_ERR_NATIVE_BLOCK_METADATA_INVALID` | malformed/unknown/mismatched native-block/checkpoint metadata |
> | 0xD7 | `ODI_BC_ERR_NATIVE_BLOCK_BOUND_VIOLATION` | U native block exceeds declared bound/step/checkpoint budget |
> | 0xD8 | `ODI_BC_ERR_NATIVE_BLOCK_CHECKPOINT_MISSED` | U checkpointed native block misses a checkpoint within bound |
> | 0xD9 | `ODI_BC_ERR_NATIVE_BLOCK_NOT_ADMITTED` | unbounded/unrecognized native block attempted under U hard-RT without explicit allowed mode |
>
> Validation order is fail-closed: parse/validate platform allowlist/schema/limits/path
> confinement (D242) -> parse/validate deployment allowlist/schema/limits/references ->
> verify signed D204 manifest signature/hash/version/epoch/profile/config binding ->
> validate profile vs port capabilities/image/build registry/runtime caps -> pass validated
> declarations/native admission table to loader/runtime. Any failure rejects with the
> canonical error, no partial load/arming, no profile fallback and no silent hard-RT claim.
> Platform.yaml/deployment.yaml scheduling/profile fields, schema ownership and invariants
> are normative in [`deployment-config-v1.md`](deployment-config-v1.md); no parallel
> scheduling YAML schema exists (D257).
>
> ### Native-block admission (D256)
>
> - Profile U hard-RT execution accepts a native block only when trusted build/port metadata
>   declares it bounded/non-blocking or provides explicit cooperative checkpoints; the
>   loader/port validates the declaration/version/identity against the image/build registry
>   and port capability. The declared execution bound/checkpoint cost is included in
>   D196/D203 response-time analysis (20% margin). Missing/invalid declaration, exceeded
>   bound or missed checkpoint follows controller stop/safety-supervisor fail-closed and
>   records cause with errors 0xD5-0xD9. Unbounded or non-checkpointed native blocks never
>   enter U hard-RT admission.
> - Profile P keeps D135 item 10 OS preemption/priority protection for native blocks;
>   blocking/OS-preempted native behavior remains subject to D94/D148/D179/D210/D245.
> - Unbounded/non-checkpointed native blocks run only under explicit Profile P or an
>   explicitly declared non-hard-RT mode with the outer-watchdog dependency named; non-hard-
>   RT status must be truthful in profile/manifest/ledger and cannot claim hard-RT
>   eligibility. No silent U->P fallback or watchdog-only hard-RT mode.
> - Required trusted declaration content (normative fields; exact struct/TLV/ABI byte layout
>   fixed in D171-aligned header/contract slice): declaration version/exact pair; native
>   block identity/ABI version/build identity; admission kind (`bounded`, `non_blocking`,
>   `cooperative_checkpoint`); declared bound (steps/instructions and/or declared time domain
>   matching D196/D203 measurement profile); checkpoint interval/maximum gap when
>   checkpointed; trusted provenance/build-port binding; no variable-length/pointer data in
>   runtime admission records. Missing/unknown/duplicate/invalid declarations reject
>   fail-closed; runtime violation stops safely.
>
> ### Profile-by-profile lifecycle, debug, safety and native-block matrix (N0)
>
> | Concern | Profile U | Profile P | Shared/multi-VM/deferred notes |
> |---|---|---|---|
> | Pause/breakpoint/single-step | task pauses/steps at interpreted instruction-step boundary (D111/D142/D219); logical scheduler owns task state | per-task OS thread pause/step coordinated at port-defined safe points; OS may preempt between instructions | 4b shared cooperative thread can pause/step only at lease/step boundary with ownership barrier; no cross-VM state in TLS |
> | Fault/stop/cause arbitration | controller stop D94/D119/D210; single-winner cause; step-boundary end | controller stop plus thread join/D148/D179 timeout; no final write/fill on join timeout | 4a sibling VMs isolate per controller boundary; 4b lease-loss/stall/sibling isolation fail-closed matrix in N0; D240 safety-stop always drives safe outputs bypassing auth/audit |
> | Stop/join/readback | slice/step deadline, bus quiesce, D220 final readback status after joined stop; D212 hooks consumed | per-task thread join deadline/timeout handoff D148/D179; D220; D212 hooks consumed | 4b lease revocation at boundary; stop cancels pending work per D240; D2-1 owns D212 source |
> | Task state STUCK/STARVED | logical scheduler progress/publication authority; D218/D216 boundary order | per-task release/progress authority with coordinator/observer ordering; D218 | 4b lease/slice progress counted under N0 matrix; paused/unscheduled/native-block not false-stuck |
> | Debug views/snapshots | running views at tick/handoff boundary; authoritative snapshots only PAUSED/STOPPED via public API; no raw ctx mutation | same debug API; per-task threads snapshot at coordinated safe points; no direct raw write | D219/D198/D207 gateway/audit; 4b ownership fencing prevents cross-VM mutation |
> | Late tick/events/equal-priority order | one logical tick authority per VM/core; shared snapshot per tick; cyclic table order D147; event coalescing D194/D150 | per-task release snapshot D152; port turn or load rejection D172; D109 host late tick | 4b one authoritative tick per VM/core, barrier handoff/jitter accounted; N5 multi-core deferred D166 activation |
> | Native block handling | D256: trusted bounded/non-blocking/checkpoint declaration + loader validation + RTA + fail-closed 0xD5-0xD9; unbounded not admitted hard-RT | D135 item 10 OS preemption/priority policy; blocking native subject to stop/timeout/D245 watchdog path | Unbounded requires explicit P or declared non-hard-RT mode with outer-watchdog dependency named; no fallback |
> | Warm update/rollback | same profile preserved; profile/execution ownership change requires stop+full reload/ruled transition D206/D208/D209/D257 | same profile preserved; thread/priority join/restart rules per D148/D179/D208/D209 | 4a/4b group ownership preserved or stop/reload; 4c deferred until unlock; 0xD4 rejects incompatible warm update |
> | Tick/coordinator/ownership | logical coordinator per VM/core; tick advance/snapshot/pending/release/counters ordering (D216) | coordinator observes per-task releases/counters under safe-point ordering | 4b one owner at a time; explicit shared-signal D140/D154/D213 handoff |
> | Configuration/manifest validation | profile U required in D204 manifest + deployment config; core 0 until D166; U provider capability | profile P required; priority_levels>=1/turn_support truthful; load-reject when port cannot provide turn/priority | platform.yaml/deployment.yaml owner backlog L/H; D242 allowlist/limits/parity; errors 0xD0-0xD4 |
>
> ### N0/M0 status and owed work
>
> This section and [`deployment-config-v1.md`](deployment-config-v1.md) constitute the
> N0/M0 contract-text freeze for D254-D257 (2026-12-17). The P1-3 consistency gate
> (`scripts/gate-scheduling-contract.sh`) and C0 negative fixtures enforce this section;
> D242 numbered limit values are fixed in
> [`runtime-limits-v1.md`](runtime-limits-v1.md) (`LIM-001..LIM-039`). Owed with explicit
> approval before any implementation claim: D171-aligned exact header/binding/layout/struct/
> TLV/checkpoint ABI and D202 32-bit registry upper-bit encoding; D204 manifest
> schema/verifier fields; validators/projections; profile-by-profile test matrices/fixtures
> and D230 rows. No code, header, binding, vendor or CI change is made by this documentation
> freeze.
> ## Phase 1 v2 contract sections (E0-6; consolidated from accepted rulings, D157-D226)
>
> Contract extension rule (D229): this file is the sole v2 normative authority; header, bindings
> and vendored C89 files are checked projections, never a second hand-written authority. Later
> slices extend these sections only by landing accepted-ruling normative text here first and
> syncing projections in the same change; unsettled fields stay explicitly owed and are never
> guessed (D171).
>
> ### ABI/context exact-pair contract (D157/D171/D176/D198/D200)
>
> - Every public ABI struct passed by pointer into an exported entry API begins with
>   `u32 struct_size` at offset 0 followed by `u32 abi_version` at offset 4; the caller
>   initializes both fields before the call; zero/missing/unknown values are rejected.
> - Each public API struct publishes an exact `(abi_version, struct_size)` compatibility table;
>   a newer library accepts previously published exact pairs only (prefix read backward, absent
>   optional fields use documented defaults, missing required fields reject). Any pair not in
>   the table -- unknown version, too small, larger than any listed pair, misaligned/odd size --
>   is rejected with a dedicated ABI error from the 0xC0-0xCF zone, leaving output/ctx unarmed.
> - Scope excludes serialized/storage/embedded/helper structures: `odi_ring_record`, ring
>   storage arrays, `odi_u64`/`odi_i64` fixed value types, plain arrays, callbacks and internal
>   structs keep their own format version.
> - `odi_vm_ctx` remains a public frozen-layout read-only execution-state view (D198); all
>   writes go through core APIs; caller owns image, signal, register, control-block, runtime,
>   snapshot and task-state storage through run/stop/reload/join-timeout/teardown.
> - The D157 48/64-byte ctx sizes are historical and superseded by the D200 v2 shape: ctx keeps
>   the leading exact-pair header and appends exactly one `odi_runtime *runtime` pointer after
>   the D157 fields. `odi_runtime` is its own pointer-passed public ABI struct with a leading
>   exact pair and compatibility table; it carries the control-block pointer (D145/D190),
>   input-snapshot pointer/boundary view (D93/D117/D150/D174), per-task state/control
>   word/counters/event latch/task identity (D177/D194/D195), and image/version/epoch/warm-update
>   link (D199). Legacy v1 ctx pairs remain reachable only through explicit legacy v1 adapters.
>   Exact v2 ctx/runtime field offsets, sizes and static assertions are owed to the P1-1 D171
>   layout table and are not invented here.
>
> ### Control block and accessor API contract (D145/D177/D178/D190)
>
> - The controller control block is a public pointer-passed fixed-layout ABI struct with the
>   leading exact-pair header at offsets 0/4 under D176. Fixed contents: `odi_u64 tick` (8
>   bytes, 4-byte aligned; D180), controller stop/request atomic word u32 (D177), stop
>   cause/status fields (D145/D179), dropped-write count u32 (D178), 256-bit force-mark bitmap
>   as 8 x u32 atomic words (D178), and 256 forced values as 256 x 4-byte entries (1024 bytes);
>   reserved/alignment bytes are zero. Exact field offset/width table and static assertions are
>   owed before implementation. Each program context appends the control-block pointer (D145).
> - The core accessor/mutator API lives in `opendiads_bc.h` with no heap, callbacks or varargs:
>   control-block init/reset/validate (power-cycle reset clears tick/force/stop/dropped);
>   tick get and single-authority advance; force mask/value set/read/clear and dropped-write
>   count read; controller stop request/status/cause; D131 task getters (task count, period,
>   priority, instruction count, pause state, release/skip/starved/stuck counters, identity)
>   sourced from loaded task structures; and host/port task-release reporting (D149). Every
>   accessor validates the D176 header and uses the D143/D173/D215 seam/short critical section.
>
> ### Image header, image_sum, load and error contract (D158/D159/D184/D187/D202)
>
> - v2 image integrity: header field `image_sum` is u32 little-endian FNV-1a 32 with offset
>   basis 2166136261 and prime 16777619, computed over all image bytes from the header through
>   the image end (header, code, constant table, variable/task tables, extension records) with
>   the `image_sum` field itself excluded/treated as a fixed placeholder; the loader verifies
>   `image_sum` before decoding any section and rejects mismatch with a dedicated v2 load error
>   (not the v1 0x86 code). v1 images keep `code_sum` over the code segment only.
> - v2 constant table descriptor: header fields `const_off u32`, `const_len u32`,
>   `const_count u32` little-endian; loader checks 4-byte alignment, `const_len == const_count *
>   4` with overflow-safe `odi_u64` arithmetic, table entirely within image and non-overlapping
>   with header/code/variable/task/extension sections, `const_count <= 65536`, and port constant
>   capacity. Entries are read-only 32-bit little-endian raw bit patterns; no runtime write
>   path; LTIME uses two adjacent entries low word then high word (D175/D182).
> - Code segment cap: 65535 instructions = 262140 code bytes; `pc` and jump targets stay
>   `odi_u16`; over-cap or overflowing header/length arithmetic is rejected before checksum walk
>   with `ODI_BC_ERR_LOAD_SIZE` at 0x8A (0x8B-0x8F reserved; D159/D187).
> - Error-code zones (D158/D187): 0x80-0x89 v1 load/header, 0xA1-0xAF runtime faults,
>   0x90-0x9F task-table load, 0xB0-0xBF variable-table/bus-manifest load, 0xC0-0xCF
>   exported-ABI/host-API, 0xD0-0xEF load/config reserved (the N0 profile/native-block subset
>   0xD0-0xD9 is listed in the D254-D257 section), 0xF0-0xFF system/port reserved. Unknown
>   in-zone codes are forward-compatible; the contract table is the single source for header
>   identifiers and zone overlap is forbidden.
> - v2 canonical errors (D202): one 32-bit unsigned extended code is the single identity; low
>   8 bits are the compatibility projection carried by frozen `ctx->err`; v1 error values map
>   with high bits zero and unchanged low byte; upper 24 bits carry domain/class/severity, rule
>   detail and reserved expansion space. Exact bit allocation, C typedef/API shape and the
>   machine-checkable registry table are owed before any code uses them.
> - `LOADK` shape: 4-byte instruction, opcode byte + destination register byte + `idx16`
>   little-endian immediate; loader checks destination < 16 and index < `const_count` (both
>   words for an LTIME pair); the numeric opcode ID is allocated in segment 0xC0-0xDF with the
>   v2 opcode spec (owed). Exact v2 header byte offsets for `image_sum`/constant/extension
>   descriptors and section ordering are settled by the P1-1/P1-2 header slice; unsettled
>   offsets are not guessed here.
>
> ### Typed/constant subset contract (D160/D161/D174/D175/D184)
>
> - v2 scalar types are BOOL, INT, DINT, REAL, TIME, each one 4-byte slot; LTIME occupies two
>   adjacent 4-byte slots (8-byte typed variable) with type code; no LREAL/STRING or other
>   types (v3). Type codes, slot-reserve rules and LTIME base-index alignment are fixed in the
>   v2 typed-format slice.
> - TIME is signed 32-bit milliseconds in its 4-byte slot: range -2^31..2^31-1 ms (about
>   +/-24.8 days), `T#5s` = 5000, wrap as signed 32-bit two's complement, out-of-range literal
>   is a compile error. LTIME is signed 64-bit nanoseconds (about +/-292 years). Timers compare
>   preset `ms * 1000` against `elapsed_ticks * tick_us` with overflow-safe arithmetic and fire
>   at the first tick where elapsed >= preset, never early.
> - `odi_u64`/`odi_i64` are pure C89 two-word types: two `odi_u32` fields `lo` then `hi`
>   (low word first, little-endian word order), 8 bytes, 4-byte alignment, compile-time size and
>   offset assertions; no `long long`, no `<stdint.h>`, no compiler extensions in header/core.
>   Wherever a 64-bit value is serialized (image constant table, ring record, typed variable)
>   it is stored low word then high word. Two-word representation is not atomicity; shared
>   cross-thread access follows the D143/D173 seam/short critical section or D154 handshake.
> - The constant table holds read-only raw 32-bit words usable as DINT, TIME tick and REAL bit
>   patterns; LTIME constants use two adjacent entries `lo` then `hi`; loader validates bounds,
>   alignment, `idx16` bounds and LTIME pair words; constants are immutable at runtime. v1
>   remains i16-immediate-limited and unchanged.
>
> ### Runtime caps and bus-manifest load-parameter contracts (D192/D193/D155/D163)
>
> - Structural maxima: `task_count` u16 (max 65535; port capacity may be lower),
>   `program_count` u16, `programs_per_task` u16, `variable_count` u16, signal slots u16 (v2
>   max 256; LTIME counts as 2 slots), `constant_count` u32 with loader cap <= 65536,
>   `extension_count` u32 bounded by image/port, task/program IDs u16, priority range 0-48,
>   ring capacity u32 host/platform-declared (not an image field).
> - `odi_runtime_caps` is a pointer-passed public ABI struct with the leading exact pair
>   (D176) carrying `max_tasks`, `max_programs_per_task`, `max_programs`, `max_variables`,
>   `max_constants`, `max_extensions`, `max_signal_slots` (<= 256), `max_ring_records`, plus
>   port capability declarations (usable OS priority levels and peer-support declaration for
>   D146/D172). The host obtains caps from platform/port declaration and passes the pointer to
>   v2 load/init; NULL caps are allowed only for legacy v1 load; v2 load with NULL/invalid caps
>   or caps above structural maxima is rejected with a D187 zone ABI/argument error. The core
>   never calls a port for caps; v2 load checks every count, pair/overlap (LTIME = 2 slots) and
>   priority capability against caps before arming the ctx.
> - The central bus/device manifest is versioned host/deployment configuration
>   (`deployment.yaml`/`platform.yaml` or a referenced bus-manifest section/file), not part of
>   the bytecode image: bus/device id, persona/protocol id, slot indices and direction,
>   status/heartbeat and optional per-slave/group status slots, refresh period (whole
>   microseconds or controller ticks), stale threshold, heartbeat encoding, fault/substitute
>   values and `ODI_RING_BUS` record settings; unknown/malformed schema version is rejected by
>   the host validator.
> - The host validator emits a compact resolved slot/direction table (pointer-passed public ABI
>   struct/array with leading `struct_size`/`abi_version` exact pair under D176) passed as an
>   additional v2 load parameter alongside D192 caps. The core never parses YAML/protocol
>   metadata; it mechanically validates entries in range, no overlap, valid direction/owner and
>   rejects program `SIG` writes or writable mappings targeting read-only status/heartbeat slots
>   at load with D187 zone errors (ctx un-armed). An absent/empty table (count 0) is allowed;
>   host/protocol is sole writer of status/heartbeat slots; force/safe/readback declarations on
>   status slots are rejected; publishing order follows D153/D174 and status-slot layout D155.
>
> ### Minimal ring v2 record/kind subset (D186/D225)
>
> - Ring v2 record is exactly 32 bytes, little-endian, 4-byte aligned, no implicit padding:
>   bytes 0-3 `seq_lo` u32; 4-7 `seq_hi` u32 (combined `odi_u64` sequence monotonic from 1,
>   D175); 8-11 `tick_lo` u32; 12-15 `tick_hi` u32 (`odi_u64` controller tick, D180); 16-17
>   `task_id` u16 (0 = host/controller, 1.. task identifier); 18 `kind` u8; 19 `error_domain`
>   u8; 20 `status` u8; 21 `version` u8 = 0x02; 22-23 `record_size` u16 little-endian = 32;
>   24-27 `payload_a` u32; 28-31 `payload_b` u32. Unused status bits are zero on write; static
>   assertions verify size/offsets; the v1 16-byte record is not this layout.
> - Ring descriptor (`odi_ring`) sets `format_version = 2` and `record_size = 32`; fields are
>   records pointer, capacity, head, `written`, `overwritten`; storage cost is capacity x 32
>   bytes. `written` counts total records since init; `overwritten` counts overwrite-oldest
>   evictions; record sequences are 1..written; window size min(written, capacity); surviving
>   oldest_seq = written - window + 1, newest_seq = written; snapshot returns returned count,
>   window oldest_seq/newest_seq, `truncated`, `overwritten`; a reader's lost count is the
>   sequence gap from its last_seq to the oldest surviving seq.
> - D225 kind registry: append-only stable numeric IDs with reserved ownership partitions
>   (core runtime, host/system, vendor/experimental, reserved); existing kinds PASS_BEGIN 0x01,
>   PASS_END 0x02, FAULT 0x03, BUS 0x04; each kind defines error_domain namespace, status
>   bits/values, payload_a/payload_b meanings, task_id=0 host/controller rule and unused-field
>   zeroing; unknown kinds pass through/ignored and are never reinterpreted. The no-fault stop,
>   timeline/lifecycle marker and diagnostic-event kind IDs/payload mappings are fixed before
>   implementation; structured detail lives in fixed payload mappings or host-export schemas,
>   never variable-length/pointer data inside the RT ring record.
