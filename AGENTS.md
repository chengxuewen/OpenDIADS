# AGENTS.md — OpenDIADS Project Knowledge Hub

**Project**: OpenDIADS — Open Distributed Industrial Automation Development System
**Tagline**: *One program. Simulator and steel.*
**Repo role**: main repo = Rust toolchain + host extensions (five IEC 61131-3 compilers + G-code (six frontends), dap-adapter, agent,
runtime-client, amw-zenoh, modbus, hart, diag). The C89 runtime core is the independent `OpenDIADS-RTE` repo.

## STRUCTURE

```text
OpenDIADS/
├── .agents/            # agent governance single source (rules / skills / memorys / mcp)
├── .opencode/          # OpenCode config (instructions[], mcp{}, plugins)
├── 3rdparty/           # family submodules (ModuKit / OmniLet / MediaServo / RTE-lineage) - manual wiring
├── crates/             # Rust workspace (product; not started yet)
├── docs/              # architecture / plans / reference
├── scripts/
│   ├── agents/         # generator: agents-cli, mcp-links, skills-links, gate-mcp, mcp-launch
│   ├── hooks/          # pre-commit, commit-msg
│   └── check.sh        # local gate registry (--list)
└── .github/workflows/  # CI mirrors scripts/check.sh (single gate source)
```

## WHERE TO LOOK

| Task | Location |
|---|---|
| Current status / phase | `.agents/memorys/status.md` (loaded every turn) |
| Conventions + executable checks | `.agents/memorys/conventions.md` |
| Architecture decisions | `.agents/memorys/decisions.md` |
| Pitfalls | `.agents/memorys/pitfalls.md` |
| Agent-system backlog | `.agents/memorys/backlog.md` |
| Plan of record (this port) | `docs/plans/agent-governance-port/PLAN.md` |
| Positioning whitepaper | `.refinfo/OpenDIADS-whitepaper.md` (read-only) |
| Governance subtree | `.agents/AGENTS.md` |
| Tool routing (grep vs LSP vs codegraph) | `.agents/rules/common/tool-routing.md` |

## CONVENTIONS

- **C1**: all artifacts English; only agent chat may be Chinese.
- **C0**: every constraint carries a runnable check, observed red once before trusted.
- **C2**: land on `master`; `3rdparty/*` submodules pin exact commits (manual integration).
- **C4**: never hand-edit a generated layer; edit `.agents/`, then `agents sync`.
- Memory ids: `C{n}` / `D{n}` / `PIT-{n}`; fresh for OpenDIADS (donors stay under `.refinfo/`).

## ANTI-PATTERNS

- Editing or `git add`-ing `.refinfo/**` (read-only donor reference).
- Treating `3rdparty/*` as auto-integrated (manual by maintainer, R10).
- Hand-editing `AGENTS.md` generated regions, `CONSTRAINTS.md`, `SKILL.md`, `.mcp.json`, `mcp{}`.
- Workspace-wide `cargo fmt`; `pgrep -f`/`pkill -f` on your own command line.

<!-- BEGIN:agents-skills -->
## SKILL DIRECTORY (33 skills; triggers in .agents/skills/TRIGGERS.md)

| Skill | Purpose |
|---|---|
| `adjudication-walkthrough` | One-at-a-time adjudication: present exactly one decision, its options, and a recommendatio |
| `api-interface-design` | Contract-first design: define traits, protocol messages, and API boundaries BEFORE impleme |
| `code-review-and-quality` | Five-axis review of a change (correctness, safety, clarity, tests, gate health); label fin |
| `code-simplification` | Reduce complexity without changing behaviour: Chesterton's Fence (understand before deleti |
| `context-engineering` | Feed agents the right context for a polyglot Rust+contract workspace: what to mount, what  |
| `debugging-and-error-recovery` | Systematic debugging: reproduce, capture evidence, localize the layer, narrow with bisect  |
| `deprecation-and-migration` | Deprecate and migrate a surface safely: mark the old, publish a migration path, keep an al |
| `doc-audit` | Document and architecture audit: parallel checks of self-consistency, completeness, gaps,  |
| `documentation-and-adrs` | Record decisions and keep docs consistent: D-series entries, architecture/module updates,  |
| `expert-panel-review` | Multi-role expert panel reviewing ONE artifact (a plan, a decision, a conclusion, a design |
| `incremental-implementation` | Thin vertical slices: implement -> test -> verify -> commit per slice, each leaving the wo |
| `lesson-review` | Batch session review: systematically extract lessons learned and write them to project mem |
| `mechanism-porting` | Execute a user-ruled adoption of an external mechanism: verify the source, extract the mec |
| `observability-and-instrumentation` | Instrument with useful logs, metrics, and traces: structured fields, RED metrics, spans ac |
| `parallel-subagent-delivery` | Dispatch a multi-task plan to subagents: one fresh implementer per task, a spec-and-qualit |
| `plan-brief` | Compress one plan document into a browsable brief: status card, condensed ruling ledger, A |
| `repo-audit` | Whole-repo engineering audit across domains (skills, rules, MCP, scripts, docs, tests, str |
| `repo-triage` | Triage an ambiguous task into the right layer and files before editing: Rust crates, agent |
| `reuse-first` | Borrow before build: prove the existing supplier face (a script verb, crate, helper, confi |
| `rust-engineering` | Rust workspace workflow: fmt/clippy/test gates, unsafe and C ABI review, MSRV/edition awar |
| `rust-patterns` | Idiomatic Rust: ownership/borrowing, error handling (thiserror/anyhow), traits vs enums, c |
| `rust-testing` | Rust testing patterns: unit/integration tests, async testing, property-based testing, mock |
| `security-hardening` | Security audit and hardening: OWASP top 10, hardcoded secrets/ports/URLs, auth flow, unsaf |
| `shipping-and-launch` | Release checklist: full gates green, version/tag policy, changelog decision, artifact and  |
| `skill-authoring` | Add, revise, or retire a project skill in .agents/skills: SKILL.md frontmatter, TRIGGERS.m |
| `skill-router` | Analyze user intent and recommend a skill list. Auto-activates when intent is ambiguous or |
| `source-driven-development` | Ground every external dependency decision in official docs/source/examples before using it |
| `test-driven-development` | Red-green-refactor: write the failing test first, make it pass minimally, then refactor un |
| `think-before-act` | Meta-constraint: investigate before acting, list options for user approval, never brute-fo |
<!-- END:agents-skills -->

<!-- BEGIN:agents-memory -->
## MEMORY DIGEST (titles only; full text in .agents/memorys/)

### decisions (last)
- D257: scheduling/profile fields belong to existing planned platform.yaml/deployment.yaml schema owner (backlog L/H); D204 signed manifest carries per-VM profile; no parallel schema; N0 freezes fields/version/error IDs/validation (2026-12-17)
- D256: Profile U native-block admission requires trusted bounded/non-blocking or cooperative-checkpoint metadata validated against image and in D196/D203 RTA; unbounded blocks require explicit P or declared non-hard-RT with outer-watchdog dependency; violations stop/supervisor fail-closed (2026-12-17)
- D255: Profile U multi-VM host composition adopts 4a dedicated thread per VM/core and 4b shared cooperative thread; 4c worker-pool leases deferred with explicit unlock; provider keeps extension point (2026-12-17)
- D254: adopt one logical execution model with explicit per-VM profiles U (unified core scheduler mainline) and P (preemptive OS preserving D135); image/task table profile-neutral; N0 contract freeze/plan revision owed (2026-12-17)
- D253: production/public release has hard no-waiver gate for T4/G3-1/G3-2/G3-3 heavy/target/safety evidence; separate labeled non-production preview channel R1-7 cannot satisfy production gates or use production keys (2026-12-17)
- D252: single-maintainer P0-2 review model allowed; D2-5 production keys and R1-6 release require named human backup/key deputy + dual-control approval/recovery; plan updated (2026-12-17)
- D251: v2 implementation uses dependency DAG + walking-skeleton first slice + small owner-assigned self-contained slices with DoD/acceptance/rollback/D230 ledger; enablers precede/gate slices; standards/hardware/cert parallel/deferred; DAG/plan/backlog owed (2026-12-17)
- D250: user/contributor product docs (concise README, Diataxis tutorials/how-to/reference/explanation, docs index) + runnable CI-tested examples + public status from D227 source; no stale/donor/planned-as-done claims; migration/content owed (2026-12-17)
- D249: community/release/supply-chain baseline: README/CONTRIBUTING/CoC/SECURITY/SUPPORT/templates/CODEOWNERS/DCO; SemVer+CHANGELOG+signed tags/release checklist; SBOM/signing/provenance/CI SHA pin+least privilege/Scorecard; actual release separately approved (2026-12-17)
- D248: doc/context scale governance: instructions hard budget 64KiB, status <8KiB, generated indexes, decisions chunked verbatim archive+master index, docs dedup/split, skills/rules pruning, size/freshness gates; migration/tooling owed (2026-12-17)
- D247: layered verification baseline (per-change strict/differential/ASan/UBSan/static/Miri/32-bit/fuzz-smoke/hermetic/artifacts/C0; nightly fuzz/mutation/HIL/NFR/platform matrix); coverage ratchet/judged; no certification claim; tooling/jobs/tests owed (2026-12-17)
- D246: centralized NFR baseline (stack headroom/overflow guard, CPU utilization ceiling, boot/update latency, storage wear/endurance, availability/recovery) with per-target profiles/evidence and admission gates; sim/reference and certification separate; NFR tooling/tests owed (2026-12-17)
- D245: D211 supervisor acceptance contract (heartbeat/timeout/response, safe-output truth table, startup/periodic self-tests, fault injection); stays active through all updates/OTA never disabled/weakened; recovery/tests/ports owed (2026-12-17)
- D244: standards/interoperability layered: core standards-neutral, L1 IEC/PLCopen/CNC, host/L5 OPC UA/fieldbus adapters, D223 61499 host/L5; explicit subset profiles/interop tests; no unsupported conformance claims; profiles/docs/tests owed (2026-12-17)
- D243: donor/reference docs non-normative scoped with mandatory provenance banners and prefixed donor IDs; tracked clean-clone provenance; historical plans archived with status; collision mapping/erratum/gates owed (2026-12-17)
- D242: project/config/image/DAP/CLI inputs untrusted; allowlist schemas, cross-platform canonical path confinement, numbered resource limits, fail-closed errors, C/Rust loader parity, fuzz/negative tests owed (2026-12-17)
- D241: classify/minimize/redact diagnostic-telemetry-audit data, protect access/retention, no secrets/PII in ring/log/export; endpoints default off/loopback with auth+TLS+limits outside loopback; explicit non-prod override; scrubbers/endpoints/tests owed (2026-12-17)
- D240: safety-stop paths (local physical/stop-only, D211 supervisor, D148/D179 timeout) always enter D210 stop and bypass gateway auth/fail-closed audit availability; restart/mutation and remote stop remain authenticated/audited fail-closed; tests/contracts owed (2026-12-17)
- D239: one versioned security key/session contract covers key hierarchy/lifecycle, authn, replay/freshness, binding, rotation/revocation/zeroization; standard primitives, core security-agnostic, production hardware storage vs explicit sim; contract/tests owed (2026-12-17)
- D238: maintain versioned threat model (assets, trust boundaries/data flows, STRIDE+ICS/OT threats, controls/gaps/residual risk, review triggers); certification-grade IEC/ISO assessment deferred; doc/checklist owed (2026-12-17)
- D237: keep main/RTE repos separate; coordinated slices + machine-readable lockstep manifest + contract/header/vendored/bindings/pin gates; maintainer manual submodule integration; RTE standalone decoupling; manifest/helpers/gates owed (2026-12-17)
- D236: C4 full generation from .agents for hub regions/files + committed deterministic .mcp.json; local overlays gitignored; check passes fresh clone without sync; CI drift fails before sync; generators/hook/CI/tests owed (2026-12-17)
- D235: gate legs expose explicit ok/skip/fail; skips never ok; zero-test/missing required checks fail; CI runs same check.sh strict with provisioned pinned tools, drift/commit-shape checks, artifacts and C0 negative self-tests; script/CI changes owed (2026-12-17)
- D234: core owns lifecycle zeroing of caller/host-owned arrays/state after full validation; host owns storage; v1 load zeroes reg+signal and fails closed; D221 v2 matrix; fixes/tests/header sync owed (2026-12-17)
- D233: steel/Renode cross-target gate is a first-class check.sh leg (visible skip locally, never ok) with required provisioned CI/release job; reusable for v2; gate/corpus/CI/ledger owed (2026-12-17)
- D232: shipped simulator runs same C89 core as steel via safe wrapper; Rust Interp is test-only reference oracle, not product engine; differential tests and simulator refactor owed (2026-12-17)
- D231: v2 is sole mainline; early-stage v1 is unsupported prototype reference; no dual support/translator; cleanup prompt tracked as backlog R triggers at first v2 end-to-end mainline gate or before first public release (2026-12-17)
- D230: traceability ledger is versioned JSON at docs/traceability/ledger.json with Python stdlib gate, generated Markdown views and honest D1-D230 backfill; ledger/schema/helper/gate/backfill/fixtures owed (2026-12-17)
- D229: versioned contracts are sole normative spec; decisions rationale/history, architecture informative, header/bindings checked projections; D200 amends D198; v1 cleanup/v2 consolidation/contract-sync gate/D171 alignment owed (2026-12-17)
- D228: keep main repo Apache-2.0 and RTE/vendored C89 MIT; ship MIT text/attribution/SPDX combined expression/NOTICE; fail-closed license/deps/provenance gates and release artifact checks owed; no relicense (2026-12-17)
- D227: present-state facts use one machine-readable status source with generated/validated views and a documentation-currency gate (owed); no hand-maintained status copies; no code/script today (2026-12-17)
- D226: ruling-to-implementation/test traceability uses one machine-readable ledger keyed by ruling IDs plus gate-traceability consistency gate (status/implementation/tests/evidence/docs/deferred unlock/generated views) integrated with C0/C5, check.sh/CI; formal requirements tooling deferred until certification/audit need (2026-12-16)
- D225: diagnostic observability fixes append-only kind/domain/status/payload registry, timeline/epoch identity + host tick-to-clock correlation, layered loss/drop accounting APIs; keeps D186 32-byte record and D207 audit/diagnostic split (2026-12-16)
- D224: numeric faults stay strict fail-fast (DIV0/REAL_RANGE follow D94/D119 controller stop; no silent saturation/clamp) with a complete type/bit-pattern/conversion/force/safe/readback/debug validation contract across loader/compiler trust boundary/untagged VM/typed APIs; signed trusted production vs explicit non-production unsigned mode (2026-12-16)
- D223: v2 core defines explicit standard-FB instance state/opcodes, bounded image-local non-recursive CALL/RET, versioned native-block C ABI/build registry/hard-RT admission, and host/L5 layering for 61499/CNC; FB/native/CALL state integrates lifecycle/RAM/warm/debug/error rules (2026-12-16)
- D222: supported C89 targets require explicit 32-bit binary two's-complement no-trap representation contract enforced by compile-time/init assertions; central bit-pattern/sign-extension/INT_MIN/64-bit helpers; D26 bit-exact scoped to supported two's-complement C89 hosts with boundary/negative tests (2026-12-16)
- D221: normative lifecycle state-transition matrix; v2 load/init/reload/reset APIs zero caller-owned register/signal arrays (incl LTIME), snapshots/readback status and execution/task state before arming with force-preserve/overlay ordering and cold/reset/stop/timeout/warm/rollback/fault semantics (2026-12-16)
- D220: normal joined stop performs one final stop-readback status capture after final output write via dedicated stopped-status API/record (not normal input/boundary); D153 status exception; D179 timeout no readback; failures/timeouts/passivation recorded (2026-12-16)
- D219: debug access splits into running online monitor via published views/snapshots, PAUSED/STOPPED authoritative snapshot via API, and API-only mutation via D191/D207 gateway/audit; raw ctx/live offsets authoritative only suspended/stopped; full debug API set defined (2026-12-16)
- D218: per-task state lives in caller/host-owned `odi_task_state` array via D200 runtime (D176 exact pair, caps/task_count bound); authoritative progress + shared control/counters/pending/state/publish-request-ack; D216 coordinator judges STUCK/STARVED from authoritative progress/state/confirmation, not stale snapshots; native-block/paused/unscheduled not false-stuck (2026-12-16)
- D217: LTIME force uses two adjacent 4-byte signal slots with both mask bits/both value words atomic as complete 8-byte lo/hi pair under D182/D215 short section; loader/API/debug/UI reject or flag half-pairs; control block stays 1KB/256-slot mask (2026-12-16)
- D216: single tick-boundary coordinator performs indivisible boundary transaction (tick advance, D213 snapshot publish, D194 pending consume task-table order, D195 release collect/order/coalesce, counters); OS timers/events report via seam, later arrivals next generation (2026-12-16)
- D215: port short critical sections require bounded blocking (priority inheritance/ceiling/bounded preemption) with hold/block budgets in D196/D203 RTA; seam atomics/barriers and D173 field-access table normative; seqlock/multi-word payload uses seam atomics or short sections (2026-12-16)
- D214: per-SIG force filtering stays lock-free; live array is task working buffer and force authoritative at defined observation points with host overlay/gateway serialization; raw-live non-authority and dropped-write semantics fixed (2026-12-16)
- D213: input-boundary snapshots use host-owned bounded pool with tick/generation-tagged immutable buffers, atomic latest publication, reader pin/release lifetime, never-overwrite-pinned reuse and bounded loss/coalesce policy; bare-metal single snapshot unchanged (2026-12-16)
- D212: boot token/epoch and reset cause come from reset-surviving protected hardware/trusted-element storage; token changes every cold/reset and stays only explicit same-power-cycle reload; ambiguous reset cause reported unknown; host/tool clear stale force/cache and token fences D204/D205/D206 (2026-12-16)
- D211: real-output ports require independent clock/power-domain hardware safety supervisor driving declared safe outputs on heartbeat/host/CPU/clock/power/native-block loss; host hook early trigger only; missing/failed supervision refuses real outputs; causes persist across reset (2026-12-16)
- D210: OS-port stop has stop-initiated/in-flight-window/stopped phases, atomic single-winner cause arbitration, D153 bus quiesce preventing in-flight egress, next-step thread exit/native-block return and join-then-final-state or D179 timeout; "nothing else runs" scoped (2026-12-16)
- D209: warm update auto-preserves whole signal array/force/control fields when layout and manifest slot roles match; incompatible force/readback/status roles reject and require stop+reload or explicit authorized force clear; D199 per-slot preserve declaration retired (2026-12-16)
- D208: warm update restricted to layout-compatible layouts; incompatible topology falls back to stop+full reload; preallocated reusable resources, warm-update peak RAM budget, image/version epoch and staged failure/timeout/rollback semantics (2026-12-15)
- D207: audit splits into synchronous durable append-only tamper-evident fail-closed privileged audit and asynchronous RT-safe droppable diagnostic/telemetry logs; diagnostic records never serve as privileged-audit evidence (2026-12-15)
- D206: warm-update commit uses single-use prepared capability, commit-time revalidation/fencing, immutable/rehashed staging, serialized gateway and durable write-ahead audit with fail-closed post-swap handling (2026-12-15)
- D205: anti-rollback security version/floor advances only after trial health confirmation; explicit rollback only in trial window to previous known-good; post-floor old images rejected unless re-signed higher (2026-12-15)
- D204: v2 deployment manifest is a separate signed artifact bound to image hash/version and verified through D167 trust chain before use; unsigned only explicit non-production simulation mode (2026-12-15)
- D203: D196 keeps on-target per-task WCET measurement and adds mandatory fixed-priority response-time analysis with interference/peer-turn/blocking/native-block budgets and 20% response-time margin per task (2026-12-15)
- D202: v2 errors use canonical 32-bit extended code as single identity from one registry; frozen one-byte ctx->err is low-byte compatibility projection; no fixed one-byte zone rationing (2026-12-15)
- D201: v1 contract frozen as v1-only; docs/contracts/opendiads-bc-v2.md is sole complete normative v2 contract home with v1/v2 version map; embedded v2 rows migrate (2026-12-15)
- D200: ctx appends one odi_runtime* link to a separately versioned odi_runtime exact-pair struct (control block/snapshot/per-task state/epoch); headerless v1 ctx only through explicit legacy v1 entries (2026-12-15)
- D199: v2 warm update is a host-orchestrated whole-controller tick-boundary atomic prepare/commit/abort with explicit state-preserve declarations and no mixed-version running (2026-12-15)
- D198: odi_vm_ctx stays public frozen layout as read-only execution-state view; all mutation via core APIs with defensive validation; callers own image/signal/reg/control-block lifetime (2026-12-15)
- D197: every controller reset restarts with no force; only explicit same-power-cycle reload keeps force; ports provide reset cause and boot token/epoch so host/tools clear stale force UI and require explicit reapply (2026-12-15)
- D196: D104/D170 acceptance needs declared target profile/case matrix, on-target cycle-counter measure each task's longest pass >=100 runs, overhead accounting, 20% margin vs every task period; formal WCET separate (2026-12-15)
- D195: core per-task counters are u32 saturating, updated under seam via release-report API and local step-delta publication; reload resets, stop preserves, host keeps tick/late-tick counts (2026-12-15)
- D194: event tasks use one pending latch plus arrival/coalesced/discarded counters; consumed atomically at input-image boundary; same-boundary period+event coalesce into one ready; reload/stop/power-cycle clear (2026-12-15)
- D193: bus/device manifest is versioned host/deploy config validated by host validator emitting compact slot/direction table passed to v2 load; u32 heartbeat wrap via change/modulo-delta; stale thresholds in controller ticks; first refresh starts stale (2026-12-15)
- D192: runtime capacity is a public odi_runtime_caps struct (D176 exact pair) passed by host to v2 load/init; ports publish measured RAM budget tables; loader enforces capacity, host/deployment tool enforces RAM budget (2026-12-15)
- D191: high-privilege ops (force/write/pause-job/stop/restart/reload/warm-update/boot-update) behind a host/transport gateway with authn/authz/replay/freshness/fail-closed audit; core stays security-agnostic (2026-12-15)
- D190: control block has public fixed layout under D176 with core accessor/mutator API in opendiads_bc.h; host initializes/owns it, shared access through functions under seam, NULL/invalid headers rejected (2026-12-15)
- D189: safe values/readback are trusted-manifest-only; pre-manifest boot failure uses port/hardware safe state; readback slots are dedicated write-protected input slots (not forceable) visible at next input boundary (2026-12-15)
- D188: v2 extension mechanism is a strict TLV section; standard type codes 0x01-0x06 fixed; header descriptor validated under image_sum; fixed tag/length rules with unknown/undeclared-vendor rejected (2026-12-15)
- D187: error codes stay one byte in D158 zones; 0x8A=ODI_BC_ERR_LOAD_SIZE; 0xA2 canonical ODI_BC_ERR_INSN_BOUND with legacy WATCHDOG alias; every ruled v2/port rule gets a unique identifier/value before implementation (2026-12-15)
- D186: ring v2 records are fixed 32-byte self-describing records with exact layout, per-record version/size, ring descriptor version, and explicit overwrite/truncation/per-reader-gap loss accounting (2026-12-15)
- D185: 32-bit odd/even seqlock stays default and is completed with init/barrier/single-logical-writer/retry-budget-failure/per-frame ABA-bound rules; unprovable frames use optional 64-bit seq or toggle/ack (2026-12-15)
- D184: v2 images use a whole-image FNV-1a checksum (image_sum) covering header, code, constant table, variable/task tables and extension records; v1 keeps code_sum; constant-table descriptor, LOADK shape and bounds fixed (2026-12-15)
- D183: REAL uses fixed IEEE 754 binary32 semantics (round-to-nearest-even, no traps, canonical qNaN, explicit typed opcodes) with pure C89 soft-float reference; hardware FPU ports must be bit-identical and save/restore context (2026-12-15)
- D182: shared LTIME values are read/written as two-slot pairs under the D143/D173 short critical section; D169 safe values and readback for LTIME are 8-byte lo/hi pairs validated by the loader (2026-12-15)
- D181: TIME and LTIME are unsigned durations (TIME u32 milliseconds, LTIME u64 nanoseconds) matching CODESYS/TwinCAT; arithmetic wraps modulo, out-of-range literals compile-error, timers compare with 64-bit helpers firing first tick at/after preset never early (2026-12-15)
- D180: controller tick count is 64-bit odi_u64 in control block; single authority advances and all readers copy it under the short critical section; OS timers only report releases stamped with the current tick (2026-12-15)
- D179: on a join-timeout stop the host performs no safe-value fill or final port write; the port outer watchdog/safe-state hook owns outputs, host records timeout and holds runtime memory (2026-12-15)
- D178: core SIG-write path tests atomic force-mask word in control block, drops and counts forced writes; host maintains forced values at input boundary, egress and stop (2026-12-15)
- D177: task/controller control state uses packed atomic control words for fast-path step checks plus short critical sections for multi-field transitions; per-step atomic reads, no per-step lock (2026-12-15)
- D176: D157 struct_size/abi_version applies only to pointer-passed public ABI structs via an exact (abi_version, struct_size) compatibility table; serialized/embedded structures excluded; larger/newer pairs rejected (2026-12-15)
- D175: 64-bit values are pure C89 two-word types (two u32 fields, low word first, 4-byte alignment) with core helpers; no long long/stdint extension in header/core (2026-12-15)
- D174: the host I/O cycle is the controller tick boundary with no task barrier; each tick publishes one input boundary, OS tasks snapshot the latest published boundary at release, host egress reads live outputs at tick end (2026-12-15)
- D173: the core-port sync seam is the dedicated header `opendiads_sync.h`; core may call only this seam (single D24 exception); a normative field-access table precedes its use (2026-12-15)
- D172: OS-port equal IEC-priority peers share one OS priority level and rotate by OS time slicing (OS-defined order); different IEC priorities stay lossless; cyclic task-table order remains bare-metal-only (2026-12-15)
- D171: D143-D170 implementation begins with one minimal settled-ABI header/binding/layout alignment; each later ruling syncs header, bindings, contract and layout evidence in the same slice; unsettled v2 fields stay out of the header (2026-12-15)
- D170: D104 fitness needs on-target worst-case measurement with coverage and margin; the Linux host run is throughput reference only; formal static WCET waits for certification (2026-12-15)
- D169: v2 manifest declares optional per-signal safe values (default 0) and optional output readback slots; host applies safe values in D153 stop/boot order, port writes/reads, core safety-agnostic (2026-12-15)
- D168: force marks/values are cleared by a power cycle/power loss; only a reload within the same power cycle keeps them (D126/D130 stand); no persistent force storage (2026-12-15)
- D167: real hardware needs a signed boot container verified by the port/bootloader with hardware root of trust, anti-rollback and dual-slot fallback; boot failure stays stopped safe, no auto-retry, recorded (2026-12-15)
- D166: v2 task table reserves multi-core contract and core-id field (one task bound to one core, one scheduler per core); implementation accepts core 0 only, nonzero rejected, future enablement keeps base layout (2026-12-15)
- D165: online change is a host-orchestrated warm update; v2 core reserves only safe-boundary swap + declared-state-preserve hooks, rejects incompatible layout, falls back to full reload (2026-12-15)
- D164: image format v2 reserves an extensible type/extension mechanism: partitioned type codes, extension-area header descriptor, variable-type references, reserved opcode families; unknown tags/types rejected (2026-12-15)
- D163: v2 structural limits from field widths; each port declares capacity (tasks/programs/constants/ring) and a RAM budget table; loader rejects over-capacity images (2026-12-15)
- D162: v2 REAL is IEEE 754 binary32 in the existing 4-byte slot/32-bit register with explicit typed opcodes; IEEE arithmetic/NaN/Inf/compare and IEC 60559 conversions (2026-12-15)
- D161: TIME is IEC signed 32-bit milliseconds (±24.8 days); v2 also admits 64-bit LTIME nanoseconds (two adjacent 4-byte slots/8-byte type), amending D137's five-type single-slot list (2026-12-15)
- D160: v2 adds a read-only 32-bit constant table + load-constant-by-index instruction; wide DINT/TIME literals go through it; v1 stays i16-limited (2026-12-15)
- D159: code segment capped at 65535 instructions (262140 code bytes); loader rejects larger and overflowing header arithmetic; pc u16/jump targets stay (2026-12-15)
- D158: v2 load rules get dedicated categorized 8-bit error-code zones (0x90-0x9F task, 0xB0-0xBF variable/bus, 0xC0-0xCF ABI, 0xD0-0xEF reserve); existing v1/runtime codes unchanged (2026-12-15)
- D157: every exported ABI struct starts with u32 struct_size + u32 abi_version; every entry API validates them and applies prefix compatibility; context layout bumped to 48/64 bytes (2026-12-15)
- D156: ring record v2 is fixed-length versioned (~32 bytes) with 64-bit seq, task id, tick index, kind, error domain, two payload words; overwrite-oldest; newest-window snapshot with truncation/loss counts (2026-12-15)
- D155: each bus persona declares its status/heartbeat slot layout; one central bus manifest allocates slots with load-time checks; persona declares refresh period/stale rule (2026-12-15)
- D154: standard multi-slot frame handshake is an odd/even sequence slot (seqlock) ordered through the D143 port seam; single writer per frame, reader double-checks and retries (2026-12-15)
- D153: host fixed I/O order each cycle (bus copy, force overlay, snapshot, tasks, output send) and at stop (quiesce bus input/egress, join, zero/hold, one final write) (2026-12-15)
- D152: OS ports use per-task I/O semantics (each task snapshots inputs at release, writes live outputs); no default controller-wide input/output frame; coherence via D140 handshake (2026-12-15)
- D151: one controller-wide tick count lives in the host-owned control block; a single host/port tick authority advances it and every task/program reads the same value (amends D133 item 1) (2026-12-15)
- D150: an event-triggered task reads the next input-image boundary snapshot after the change that raised its event; bare metal and OS ports share the boundary (2026-12-15)
- D149: the core task layer owns all per-task counters; ports/hosts report releases and read via D131 core accessors; host keeps tick scheduling/late-tick counts (2026-12-15)
- D148: a stop/join deadline hands a non-stopping thread to the port's outer watchdog/safe state; normal zero fill only after every thread has joined (2026-12-15)
- D147: at a slice end ready equal-priority tasks rotate in cyclic task-table order; peers no longer starve each other into a false stuck (amends D115/D132/D146 peer rule) (2026-12-15)
- D146: OS-port priority mapping is lossless (one distinct OS priority per task in IEC priority then task-table order); a port that cannot represent the image rejects it at load (amends D135 item 3) (2026-12-15)
- D145: controller-wide control state lives in one host-owned control block pointed to by each program context; host accessors remain core functions (2026-12-15)
- D144: one shared diagnostic ring; every write and snapshot takes the port's short critical section; scheduler, host and task threads may write (amends D35; D143/D141) (2026-12-15)
- D143: OS ports synchronize shared state through port-provided atomic word/barrier primitives and short critical sections; signal slots use the atomic word, the core never calls the OS (2026-12-15)
- D142: after a breakpoint hit a resume executes one step before the same breakpoint can fire again; a new pass at pc 0 hits once per pass (2026-12-15)
- D141: a bus fault's slot value is the protocol layer's call, with a status slot; a new append-only ring kind ODI_RING_BUS records it, written by the host (2026-12-15)
- D140: a protocol persona reads the live array; one slot is atomic, a multi-slot frame is not; a coherent frame is the program's handshake (2026-12-15)
- D139: latest value wins for every signal; the host finishes the bus image copy before the snapshot; no max input age in the core (2026-12-15)
- D138: at power-up the host loads the boot image (last image loaded successfully) and starts it; the storage is the port's (2026-12-15)
- D137: v2 supports five scalar types (BOOL, INT, DINT, REAL, TIME), one type-code byte, one 4-byte slot each; the rest is v3 (2026-12-15)
- D136: the frozen ctx layout is frozen per pointer width, two tables chosen by target_pointer_width; cross-width FFI out of scope (2026-12-15)
- D135: OS ports run one OS thread per IEC task and the OS preempts; bare metal keeps the D93 step-boundary pointer switch; eleven rulings amended (2026-12-15)
- D134: the shim clock's unit is the platform tick with a declared length, not microseconds; the core still reads no clock (2026-12-15)
- D133: a timer's time is ticks; the scheduler keeps one tick count, never a wall-clock timestamp; the TIME conversion is a v2 spec item (2026-12-15)
- D132: the instruction bound is checked at every step boundary; the quantum decides at the slice end; one per-step read serves both (2026-12-15)
- D131: the host reads task data through accessors the core supplies; a host never parses the image and the core never calls back into a host (2026-12-15)
- D130: at a controller stop a forced signal keeps its forced value and every other signal goes to zero; the force survives the reload (2026-12-15)
- D129: a paused task is never stuck; the stuck count runs only while a task is not paused and restarts at a resume (2026-12-15)
- D128: the performance measurement waits for `src/task.c`; Renode does not emulate a target's speed and cannot supply it (2026-12-14)
- D127: the bare-metal clock counts SysTick interrupts, never reads; the vector table is complete; a clock proof is gate leg 6 (2026-12-14)
- D126: a reload keeps the force marks; a forced signal stays forced across a reload until the host releases it (2026-12-14)
- D125: the host's seven duties are listed once, in the host header, as a comment; the core does none of them (2026-12-14)
- D124: the contract's prose follows the rulings: inputs read per tick, the Signals row names the variable table, the load rules owed with v2 are listed (2026-12-14)
- D123: a global variable is declared in a variable table in the image; the loader checks it, the debugger reads it, the core never touches it (2026-12-14)
- D122: a task calls one or more programs in task-table order; one run through them is its pass, and every scheduling rule applies to the task (2026-12-14)
- D121: a task keeps one instruction count; the steps since dispatch are that count minus a mark; the bound and the quantum live in the task table (2026-12-14)
- D120: after a stop the runtime never restarts itself; a reload needs an explicit host request and the stop's record survives it (2026-12-14)
- D119: every controller stop is one stop; fault, bound, stuck and a host-requested stop all take the D110 path (2026-12-14)
- D118: a forced signal holds its value; a program's write to it is dropped and counted; the host owns the force marks (2026-12-14)
- D117: the input snapshot is consistent within a tick, not within a pass; a pass that spans ticks reads each tick's snapshot (2026-12-14)
- D116: stuck means no instruction executed across ten releases; a preempted task that keeps running is starved, counted and not stopped (2026-12-14)
- D115: four words get one meaning each, tick, core, release and insertion order; equal-priority tasks run in task-table order (2026-12-14)
- D114: a native block has no time bound, stated as a decision; an outer watchdog is the debt; four corrections to D102, D103 and D104 (2026-12-14)
- D113: an event-triggered task must declare its priority; empty is a load error, since a task with no period has nothing to derive from (2026-12-14)
- D112: an event carries no data; it only makes its task ready, which reads what happened from the signal array (2026-12-14)
- D111: a paused task misses its releases and events; resume continues from the stopped step; a reload clears breakpoints, pause and counters (2026-12-14)
- D110: a controller stop ends the tick at the faulting step; nothing runs after the zero, and the input snapshot is zeroed too (2026-12-14)
- D109: a late tick is the host's to count; the host advances a scheduled start one tick at a time and, after a stall, skips and records (2026-12-14)
- D108: a task's instruction bound counts across preemptions; ten periods without a finished pass is stuck, and the host counts (2026-12-14)
- D107: an event-triggered task is a task type beside the cyclic one; an event makes a task ready and priority alone orders ready tasks (2026-12-14)
- D106: two levels, interpreted user code and a native environment; native code enters only as a build-time-linked function block, swappable with an interpreted one (2026-12-14)
- D105: align with IEC 61131-3 where the user sees it, not in how a program executes; I/O image and event tasks are the open gaps (2026-12-14)
- D104: bytecode interpretation is ruled, not inherited; it trades speed for bounds and its fitness for a target is unmeasured (2026-12-14)
- D103: task.c decides who runs; how a task is switched to is the port's; a SylixOS port fits behind that seam (2026-12-14)
- D102: partitioning belongs to the operating system, never to this runtime; the runtime owes a partitioning OS a time bound (2026-12-14)
- D100: a pause can hold a half-written frame; zero is defined, not proven safe; trust boundary declared (2026-12-11)
- D99: no-lock covers the signal path only; the ring, pause flag and register block get rules (2026-12-11)
- D98: partitioning unlocks on two independent capabilities, MPU for space and a clock-reading scheduler for time (2026-12-11)
- D97: no reserved priority band; 0-48 stays, because the runtime is not a thread (2026-12-11)
- D96: a pause takes effect at a step boundary; D36's pass-boundary sentence withdrawn (2026-12-11)
- D95: a paused task is counted apart from an overrun; only a resume clears pause (2026-12-11)
- D94: a task fault stops the controller, never isolated to one task (supersedes D85 1-3) (2026-12-11)
- D93: tasks preempt at a step boundary, an input snapshot keeps each pass consistent; partitioning deferred (2026-12-11)
- D92: priority defaults to a period-derived value and may be overridden; 0 is highest (2026-12-11)
- D91: tasks do not preempt each other; a task runs its pass to the end (supersedes D81 items 1-3) (2026-12-11)
- D90: retained variables are not built now; the reference's three-call shape is recorded for when they are (2026-12-11)
- D89: a breakpoint pauses its own task only; every other task and the tick continue (2026-12-11)
- D88: no first-pass mechanism is added; a program marks its own first pass with a signal that starts at zero (2026-12-11)
- D87: the signal array is zeroed when an image is loaded; a loaded image starts from the same values on every platform (2026-12-11)
- D86: on a controller stop every output goes to zero; a single stopped task keeps its outputs and is reported by its counters (2026-12-11)
- D85: one task's fault or overrun stops that task and is counted; only a threshold escalates to a controller stop (2026-12-11)
- D84: a release that finds a task still in its pass is skipped, never queued; others are unaffected and the skip is counted (2026-12-11)
- D83: the scheduler counts ticks and never reads a clock; the host emits ticks, and D69 advances per tick (2026-12-11)
- D82: only one core is implemented now; the multi-core model stays ruled but unbuilt until a target exists (2026-12-11)
- D81: tasks preempt each other at instruction granularity; no assembly needed, and D28's atomic window is amended (2026-12-11)
- D80: a runaway program is stopped by an instruction-count bound in the core; D27's time watchdog no longer carries it (2026-12-11)
- D79: the task table belongs to the image and is validated with the code; it lands in two steps (2026-12-11)
- D78: a shared signal has one writing core by default; any protection comes from the port, never a lock in the core (2026-12-11)
- D77: a task is bound to one core at configuration time; cores never share a scheduler (2026-12-11)
- D76: task scheduling is its own core file, task.c; never folded into sched.c, never in a port (2026-12-11)
- D75: port depth follows what decides the architecture; bare metal gets arm-cm/none/gnu (2026-12-11)
- D74: tool acquisition is a Python module; the Linux gate scripts stay shell (2026-12-11)
- D73: Renode ships as the portable archive in the kit; the system package is not used (2026-12-11)
- D72: HALT ends a pass, never the run; only the budget, a step timeout or a fault stops a session (2026-12-11)
- D71: the reference interpreter gains a public pass boundary, begin_pass, so a host can act between passes (2026-12-11)
- D70: no simulator interface now; it belongs to Studio, and the DAP transport gap is registered (2026-12-11)
- D69: simulation time is virtual, a fixed step per pass, never the host clock (2026-12-11)
- D68: cross tools come from a provisioning script in git; the tools themselves never enter git (2026-12-11)
- D67: the bare-metal shim is the three core functions plus minimal start-up, nothing more (2026-12-11)
- D66: the plant configuration is its own file sim.yaml; project.yaml keeps five fields (2026-12-11)
- D65: plant declaration -- models are code, the choice is configuration; FMI deferred (2026-12-11)
- D64: plant models are host-side, between passes, signal-array-only (2026-12-11)
- D63: the three decision lenses always-on + superpowers design pipeline lands — decision-lenses, brainstorming, writing-plans, executing-plans (2026-12-11)
- D62: the P2 exit predicate, executed — bidirectional frames proven both ways (2026-12-11)
- D61: release records — an INDEX changelog, ruled now, created at the first release (2026-12-11)
- D60: the C surface's version — development VERSION and release TAG are different paces (2026-12-11)
- D59: bindgen is a development tool — binding committed, build needs no LLVM (2026-12-11)
- D58: publishing the -sys layer — vendored C89 core, machine-generated and gate-pinned (2026-12-11)
- D57: version discipline — three numbers, independent, one executable declaration (2026-12-11)
- D56: P2 cross-check — a second VM in Rust, not a third-party comparison (2026-12-10)
- D55: compliance stance — no conformance claim, but a machine-checked subset (2026-12-10)
- D54: P1 split into ten batches + acceptance repair — executable per-batch legs, three added DAG nodes (2026-12-10)
- D53: RTE subrepo first push — six-file skeleton, MIT, push != wiring, ports scaffold (2026-12-10)
- D52: plan-fabric repair — FFI homing, P1 exit completion, compiler-track batch, idle track, identifier home (2026-12-10)
- D51: phase discipline — four gates unchanged, batches inside gates, per-batch acceptance (2026-12-10)
- D50: log analysis face — own format truth, MCAP export interchange, self-built UI (2026-12-10)
- D49: process-simulation tiers — signal/motion/physical; VisiaEngine family carrier, glTF models as data (2026-12-10)
- D48: Studio IDE form — Theia shell, staged disclosure, dual rendering; P1 zero-IDE (2026-12-10)
- D47: adjudication-id registry — M/R/V session table, error-code table homed in contract, ctx rows (2026-12-10)
- D46: SDK face — dual-surface delivery, DAP/LSP extensions, version-alignment discipline (2026-12-10)
- D45: plugin hosting — layered reuse: protocol fixed (D43 table), host scene-dependent, ModuKit optional (2026-12-10)
- D44: fusion integration — FB network + dual-plane zenoh bridge, deployment.yaml, ring diag aggregation (2026-12-10)
- D43: multi-language bridge — host function table, external-function FB family; slow-ring only (2026-12-10)
- D42: CNC G-code — sixth frontend into the same pipeline; motion = V6 service plane + cnc library (2026-12-10)
- D41: feature tiers — library trimming, service registry, platform.yaml declaration; no #ifdef (2026-12-10)
- D40: config ergonomics — yaml single source, UI projection editor, template library (2026-12-10)
- D39: simulator stack — native host P1, Renode steel-tier CI, process models; QEMU out (2026-12-10)
- D38: public API face — one include header, ctx in bc.h, frozen append-only ABI (2026-12-10)
- D37: monitor face — three-layer IEC debug form, host-side forcing, symbol table source (2026-12-10)
- D36: debug mechanism face — fixed breakpoint table, flag polling, pass-boundary pause (2026-12-10)
- D35: observability ring shape — single writer, seq-numbered records, tear-discard reads (2026-12-10)
- D34: debug protocol stack — DAP control plane, GDB-stub MCU tier, ring as data plane (2026-12-10)
- D33: load integrity + load API — checksum MUST, signal count as parameter (2026-12-10)
- D32: pass boundary semantics — entry restart, state retention, err latch (2026-12-10)
- D31: project.yaml v1 schema — minimal five-field manifest, no platform field (2026-12-09)
- D30: v1 opcodes renumbered by family segment, moat 0x00-0x0F (2026-12-09, supersedes D29 map)
- D29: v2 opcode numbering — frozen base segment + version moat + 32-slot family segments (2026-12-09)
- D28: signal concurrency — one pass is one atomic observation window (2026-12-09)
- D27: time service — µs u32 core tick, wrap-safe compare, v1 watchdog (2026-12-09)
- D26: v1 arithmetic semantics — wrap baseline, DIV-zero fault, v2 policy layer (2026-12-09)
- D25: 61499 ECC execution — compiled into instruction stream, host routes events (2026-12-09)
- D24: cross-platform runtime — freestanding core + platform shims + host personas (2026-12-09)
- D22: Event queue ordering key — (priority, insertion order) (2026-12-09)
- D21: 61499 object-model tables live inside the contract image (2026-12-09)

### conventions (live)
- C0 executable checks; C1 English artifacts; C2 master + gitlink pins; C3 commit shape; C4 no hand-edited generated layers; C5 claims name their evidence

### status (last)
- 2026-12-17: D257 — assign scheduling/profile config fields to existing platform/deployment schema owner + D204 manifest profile; no parallel schema (scheduling adjudication 4 of 4)
- 2026-12-17: D256 — enforce bounded/checkpoint + RTA native-block admission for Profile U; violations fail closed (scheduling adjudication 3 of 4)
- 2026-12-17: D255 — adopt multi-VM composition 4a/4b for Profile U; defer 4c worker pool with unlock (scheduling adjudication 2 of 4)
- 2026-12-17: D254 — adopt U/P execution profile model (U mainline, P explicit D135) from scheduling proposal; N0 contract freeze and plan revision owed (scheduling adjudication 1 of 4)
- 2026-12-17: D253 — production release hard no-waiver gate + labeled non-production preview channel (plan update; D245/D247/D251/D252; docs only)
- 2026-12-17: D252 — single-maintainer development boundary + human dual control before production keys/publication (plan update; D239/D249; docs only)
- 2026-12-17: D251 — v2 implementation slice DAG, walking skeleton and ownership rules (docs only; plan/backlog owed)
- 2026-12-17: D250 — user docs, Diataxis structure, tested examples, public status (docs only; content/tests owed)
- 2026-12-17: D249 — community governance + release/versioning + supply-chain baseline (docs only; files/pipeline owed)
- 2026-12-17: D248 — doc/context budget, chunked decisions archive, dedup/split and pruning (docs only; migration/gates owed)
- 2026-12-17: D247 — layered verification baseline, fuzz/sanitizer/coverage/mutation/HIL (docs only; tooling/tests owed)
- 2026-12-17: D246 — NFR baseline budgets (stack/CPU/boot/storage wear/availability) per target profile (docs only; evidence/tests owed)
- 2026-12-17: D245 — safety supervisor testability/fault injection and OTA watchdog policy (docs only; ports/tests owed)
- 2026-12-17: D244 — layered standards/interoperability roadmap and 61499 host/L5 placement (docs only; profiles/tests owed)
- 2026-12-17: D243 — donor IDs/scope banners/provenance manifest/archive policy (docs only; migration/gates owed)
- 2026-12-17: D242 — untrusted input/path confinement and resource limits (docs only; code/tests owed)
- 2026-12-17: D241 — diagnostic data redaction/retention and secure-by-default endpoints (docs only; code/tests owed)
- 2026-12-17: D240 — safety-stop bypasses auth/audit blocking; restart/mutation/remote stop fail-closed (docs only; tests owed)
- 2026-12-17: D239 — unified key/session/auth/replay contract (docs only; contract/tests owed)
- 2026-12-17: D238 — versioned threat model + review triggers; certification assessment deferred (docs only; model owed)
- 2026-12-17: D237 — cross-repo coordinated-slice lockstep manifest/gates; manual submodule pin (docs only; helpers/gates owed)
- 2026-12-17: D236 — C4 full generation + committed .mcp.json; fresh-clone check/CI strict drift (docs only; scripts owed)
- 2026-12-17: D235 — gate tri-state/skip-not-ok + strict provisioned CI equivalence (docs only; scripts/CI owed)
- 2026-12-17: D234 — core-owned lifecycle zeroing; host owns storage; v1 load fail-closed fix owed (docs only)
- 2026-12-17: D233 — steel/Renode gate first-class leg + required CI/release job; skip not ok (docs only; scripts/CI owed)
- 2026-12-17: D232 — simulator uses same C89 core; Rust Interp test-only oracle (docs only; refactor/tests owed)
- 2026-12-17: D231 — v2 sole mainline; v1 prototype-unmanaged; cleanup trigger in backlog R (docs only)
- 2026-12-17: D230 — JSON traceability ledger + stdlib gate + generated views + D1-D230 backfill (docs only; files/gate owed)
- 2026-12-17: D229 — contract-sole authority chain, D200 amends D198, v1 cleanup/v2 consolidation/contract-sync gate owed (docs only)
- 2026-12-17: D228 — dual Apache-2.0/MIT licensing + attribution/NOTICE/compliance gates (docs only; files/gates owed)
- 2026-12-17: D227 — present-state single source + generated/validated views + doc-currency gate (docs only; gate/scripts owed)
- 2026-12-16: D129-D226 — fourth panel + D143-D170 seam/ring/control/priority/join/counters/boundary/tick/I-O/stop/handshake/status/ring/ABI/errors/code cap/constants/TIME-LTIME/REAL/capacities/extensions/warm-update/multi-core/boot/force/safe values/WCET evidence; D171 authority-chain alignment; D172 OS-peer time slicing; D173 sync seam header; D174 tick-boundary host I/O cycle; D175 C89 two-word 64-bit types; D176 exact ABI size/version table; D177 atomic control words; D178 core force filter; D179 join-timeout watchdog handoff; D180 64-bit tick count; D181 unsigned TIME/LTIME; D182 LTIME pair access/safe pairs; D183 fixed REAL semantics/soft-float; D184 whole-image checksum/constant table; D185 seqlock completion; D186 ring v2 self-describing records; D187 complete error-code identifiers; D188 strict TLV extension section; D189 trusted safe/readback timing; D190 control-block accessor API; D191 security gateway/audit boundary; D192 runtime caps/RAM budget; D193 bus manifest/slot table; D194 event latch/coalescing; D195 counters/release API; D196 WCET acceptance method; D197 reset clears force/boot token; D198 ctx read-only view/ownership; D199 whole-controller warm update/prepare-commit-abort; D200 ctx runtime link/legacy v1 adapters; D201 v1/v2 contract split; D202 canonical 32-bit v2 errors/low-byte projection; D203 system-level RTA acceptance; D204 signed deployment manifest/config integrity; D205 trial-window anti-rollback floor; D206 commit capability/fencing/durable audit; D207 two-channel audit; D208 compatible-layout warm update/epoch/peak RAM; D209 automatic warm-update preservation/slot roles; D210 OS stop phases/cause arbitration; D211 independent safety supervisor; D212 protected boot token/reset cause fencing; D213 input snapshot pool/pins; D214 force observation points/live non-authority; D215 bounded-blocking seam/sync memory model; D216 tick-boundary coordinator/transaction; D217 LTIME force pair storage; D218 task-state storage/STUCK authority; D219 debug access/snapshot/API model; D220 stop-readback status capture; D221 lifecycle matrix/core zeroing; D222 representation contract/bit-pattern helpers; D223 standard FB/CALL/native/61499/CNC layers; D224 numeric fault policy/type safety; D225 diagnostic observability kinds/timeline/loss; D226 ruling traceability ledger/gate; three code defects open
- 2026-12-11: D63 — three-lens default-on + 4 new skills (decision-lenses, superpowers port trio)
- 2026-12-10: RTE P0 complete; P1 gateable batches all landed (only 2 manual legs left)
<!-- END:agents-memory -->
<!-- digest is hand-maintained until a generator owns this region (targets.json:
     hand_maintained_hubs). Update after every new D/PIT/C entry; the gate leg
     scripts/gate-memory-digest.sh turns drift red. -->