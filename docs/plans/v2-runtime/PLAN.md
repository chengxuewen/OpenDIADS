# OpenDIADS v2 Runtime Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use parallel-subagent-delivery (recommended, for
> multi-task dispatch) or executing-plans (inline) to implement this plan task-by-task. Steps use
> checkbox (`- [ ]`) syntax for tracking inside an authorized slice. This document is the D251
> dependency-DAG/slice plan of record. It does not by itself authorize code, header, binding,
> script, CI, test-fixture or contract-body changes; each batch/slice requires explicit
> maintainer approval and a completed slice task card (section 13).

**Goal:** Deliver the v2 runtime through an explicit dependency DAG: first the governance,
verification, security/input and documentation enablers plus existing v1 blocker fixes, then
D171 minimal settled-ABI alignment and a permanent walking-skeleton slice, then v2 core
runtime/scheduler/state/I/O/lifecycle, safety/update/security/audit, observability/debug,
feature/standards/target expansion, and release readiness.

**Architecture:** Contract-first slices per D229/D251. One C89 core in the separate
`OpenDIADS-RTE` repo is shared by simulator and steel target (D232); the Rust toolchain emits
v2 images and projects headers/bindings; the host/L5 layer owns security, gateway, audit,
updates and persistence while the core stays security-agnostic. Each slice is small,
self-contained, test-included, owner-assigned, ledger-linked and reversible.

**Tech Stack:** Rust (edition 2024, MSRV 1.85, pixi primary and native cargo fallback), C89
freestanding core (`OpenDIADS-RTE`, CMake/CTest, GJB/MISRA subset with no conformance claim),
Python stdlib gate tools in the existing style, shell gate legs, ARM cross toolchain and
Renode from `scripts/provision-cross.sh`, git submodule pinning with manual maintainer
integration (R10).

**Spec:**
- `.agents/memorys/decisions.md` D1-D257, especially D157-D226 runtime rules and D227-D257
  governance/security/NFR/verification/docs/delivery rulings.
- `docs/architecture.md` (informative architecture; synchronized through D257).
- `docs/contracts/opendiads-bc.md` (v1 frozen v1-only, prototype reference under D231),
  `docs/contracts/opendiads-bc-v2.md` (sole normative v2 home, D229),
  `docs/contracts/project-yaml-v1.md`, `docs/contracts/st-subset-v1.md`.
- `docs/README.md` (audience-separated docs index), `.agents/memorys/status.md` (internal
  present-state digest), `.agents/memorys/backlog.md` item R (v1 cleanup trigger).
- `docs/modules/runtime/execution-scheduling-design.md` (adopted scheduling design basis for
  D254-D257; 4c worker-pool mode remains deferred).
- `docs/contracts/deployment-config-v1.md` (N0/M0 scheduling/profile schema section for the
  existing platform.yaml/deployment.yaml owner, D257).

> **Scheduling rulings and N0/M0 contract freeze (D254-D257, 2026-12-17):**
> - **D254 profile model**: one logical VM/core execution model with explicit per-VM profile
>   `U` (unified core scheduler, semantic mainline: step-boundary preemption, shared per-tick
>   read-only snapshot D117, cyclic equal-priority order D147, instruction bound/quantum,
>   one pinned OS thread per VM/core for U OS ports, bare-metal one CPU context per core,
>   future multi-core per-core scheduler/executor subject to D166 activation) or `P`
>   (explicit preemptive-OS preserving D135: fixed pinned OS thread per IEC task, OS priority
>   mapping D146/D172, OS scheduling-point preemption, per-task release snapshot D152,
>   equal-priority turn/load reject D172, thread join/timeout D148/D179). Image/task table
>   stays profile-neutral; profile is declared per VM in the signed D204 deployment manifest;
>   validation is fail-closed and never implicitly switches profiles.
> - **D255 multi-VM scope**: Profile U host composition includes 4a dedicated pinned OS thread
>   per VM/core and 4b shared cooperative thread (ownership/barrier/jitter/no-TLS/shared-signal/
>   stop-reload/lease-loss/stall/sibling-failure rules; shared signals need explicit
>   D140/D154/D213 or declared handoff). 4c worker-pool leases are explicitly deferred with
>   unlock (concrete high-density workload + approved lease/ownership/no-TLS/jitter/fault
>   matrix/tests; requires a new explicit ruling before implementation).
> - **D256 native-block admission**: U hard-RT accepts only trusted metadata-declared
>   bounded/non-blocking or cooperative-checkpoint native blocks, validated against
>   image/build registry and included in D196/D203 RTA; missing/invalid declaration, exceeded
>   bound or missed checkpoint fails closed through controller stop/supervisor and canonical
>   errors `0xD5-0xD9`; unbounded/non-checkpointed blocks require explicit P profile or a
>   declared non-hard-RT mode with outer-watchdog dependency named; no silent U->P fallback
>   or watchdog-only hard-RT claim.
> - **D257 config schema owner**: scheduling/profile fields (VM instances, profile, core,
>   execution groups, affinity, priority) belong to the existing planned
>   `platform.yaml`/`deployment.yaml` schema owner (backlog L/H, normative minimal section in
>   `docs/contracts/deployment-config-v1.md`); no parallel scheduling YAML schema; D204
>   signed manifest carries per-VM profile/config/image binding; D242 untrusted-input
>   validation/limits/path confinement/C-Rust parity apply.
> - **N0/M0 contract freeze completed in docs (rev 5)**: normative scheduling/profile
>   sections, canonical profile/native-block error identifiers `0xD0-0xD9`, native-block
>   admission fields, profile-by-profile lifecycle/debug/safety/native-block matrix and
>   deployment/platform schema section are recorded in `docs/contracts/opendiads-bc-v2.md`
>   and `docs/contracts/deployment-config-v1.md`. **P1-3 (N0/M0)** is the explicit gate slice:
>   its automated docs/contract consistency gate, C0 negative fixtures, E0-2 ledger row and
>   acceptance remain owed with explicit code/script approval. Until P1-3 is accepted,
>   C1-13..C1-19 and other profile-dependent slices are **not frozen for implementation**;
>   P1-1/P1-2 and other slices may proceed only where their acceptance is explicitly
>   profile-neutral (no scheduler/profile assumptions). Plan rev 5 maps N0-N7/M0-M6 into
>   D251 slice IDs below and supersedes the earlier pending-proposal note. It does not change
>   the plan's execution authorization (section 13).

## Status Card

| Field | Value |
|---|---|
| Plan ID | `v2-runtime` |
| Created | 2026-12-17 (D251 plan-of-record creation) |
| Plan revision | 2026-12-17 rev 5: integrates scheduling adjudications D254-D257, N0/M0 contract-text freeze, updated affected slices/DAG/tests, N0-N7/M0-M6 slice mapping, tier matrix/risk/deferred register and Appendix A scheduling adjudication record; based on 5-role expert panel (Appendix A) and post-panel adjudications D252-D257 |
| Plan status | drafted rev 5 and expert-panel reviewed; N0/M0 scheduling contract text frozen in `docs/contracts/opendiads-bc-v2.md` and `docs/contracts/deployment-config-v1.md`; Batch 0 foundations E0-3 strict gate/CI, E0-2 traceability ledger/view and E0-6 contract-sync gate + Phase 1 v2 sections plus Batch 1 E0-10 D242 runtime-limits contract/shared fixtures E0-7 threat model/verification baseline and P1-3 N0/M0 scheduling contract freeze gate landed 2026-12-17 (task cards in section 13; strict local `ok=42 skip=0 fail=0`, `gate-selftest` 68 checks, traceability 16 C0 checks, contract-sync 25 C0 checks, verification-baseline 17 C0 checks + hermetic 11 probes, scheduling-contract 17 C0 checks); remaining Batch 1 enablers, v1 blocker fixes, ABI/walking skeleton and later slice task cards/execution approvals remain owed |
| Current phase | Phase 0 started: Batch 0 E0-2/E0-3/E0-6 and Batch 1 E0-10/E0-7/P1-3 landed; remaining Batch 1 enablers/v1 fixes/ABI/walking skeleton remain owed |
| Active slice | P1-3 implemented (task card below); remaining Batch 1 enablers and v1 blocker slices are next recommended items, not yet authorized |
| Plan owner | repository maintainer; human backup currently unavailable and disclosed in section 2 (D252: mandatory named human backup/key-custody deputy and dual-control approval/recovery before D2-5 production keys and R1-6 publication); AI/role reviewers are review triggers, not accountable backup owners |
| Spec baseline | D1-D257; fourth independent review 25/25 queue closed; post-plan adjudications D252-D257 adopted (D252/D253 production-key/release rules; D254/D255/D256/D257 scheduling profile model/multi-VM 4a-4b/native-block admission/schema owner) |
| Baseline gates | pre-E0-3 local snapshot `ok=36 skip=1 fail=0` (37 legs, 2026-12-14, not D235 strict compliance; `skip deps` was counted as `ok deps` and `commit-shape` was skip-locally). Post-Batch 0 strict gate: `bash scripts/check.sh --strict` -> `mode=strict ok=40 skip=0 optional_skip=0 fail=0` (2026-12-17); CI mirror uses pinned pixi sha256 + pinned action SHAs and uploads `gate-artifacts/`; `gate-selftest` 68 C0 checks; `gate-traceability` 16 C0 checks; `gate-contract-sync` 25 C0 checks; `gate-verification-baseline` 17 C0 checks + hermetic 11 probes; `gate-scheduling-contract` 17 C0 checks |
| D230 ledger | implemented (E0-2): versioned JSON ledger + slice rows (`D230:<slice-id>`), validator/gate, generated view `docs/traceability.md`; slice rows required for acceptance |
| Expert panel review | 5 independent fresh-context roles completed; findings/dispositions in Appendix A, plus post-panel adjudications D252-D257 and scheduling adjudication closure D254-D257 |

## 1. Scope, Non-goals and Authority

**In scope (eventual execution, slice by slice):**
- Phase 0 enablers required by D227/D228/D229/D230/D235/D236/D237/D238/D239/D241/D242/D243/
  D247/D248 and existing v1 blocker fixes.
- D171 minimal settled-ABI alignment and one minimal v2 walking skeleton on the C89 core.
- v2 runtime contracts D143-D226 in dependency order, including scheduler/task state, runtime
  caps/bus table, security/safety/update, observability/debug, standards and targets.
- D254-D257 execution profiles U/P, multi-VM host composition 4a/4b, U native-block admission,
  and platform.yaml/deployment.yaml scheduling/profile schema owner (N0/M0 contract text now
  frozen in contracts; implementation/gates pending P1-3).
- Host/L5 security gateway, key/session contract, audit, update/boot/anti-rollback, supervisor,
  observability/debug, standards adapters and release-readiness artifacts.

**Out of scope now / explicit non-goals:**
- No big-bang v2 rewrite, no v1/v2 compatibility translator, no maintenance of v1 features
  (D231); v1 cleanup is triggered before first public release and after the explicit v2
  end-to-end mainline gate predicate in R1-1 (D231/backlog R).
- No invented byte-level contract values (D171/D229); every slice lands its normative contract
  section before or with its implementation.
- No multi-core mechanics, formal WCET/certification, real-hardware ports or standards
  conformance claims in the walking skeleton; these remain gated/deferred by D82/D166/D244/
  D246/D247/D251.
- 4c worker-pool multi-VM leases, N5 multi-core activation (D166) and N3 unified OS port
  target unlock remain explicitly deferred (D255/D254/D166); 4c is not accepted in v1 and
  cannot be claimed before its unlock ruling. No unbounded native block may claim U hard-RT
  admission (D256).
- No actual release, tag, publish or signing operation without separate explicit approval
  (D249); R1-6 is the separate production publication step; R1-7 is the separate
  non-production preview/dev-snapshot channel, not production release (D253).
- No production real-output or production-key claim based only on mock/simulator evidence;
  G3-2 target/HIL evidence and D2-5 production key storage are required for such claims.
- No production key issuance/custody or public release publication before a named human
  backup/key-custody deputy and recorded dual-control approval/recovery procedure exist
  (D252); until then work stays development/non-production.

**Authority:** versioned contracts are the sole normative text (D229); decisions hold rationale/
history; this plan is delivery scope/order/acceptance and is subordinate to rulings and
contracts. If this plan conflicts with a contract or ruling, the contract/ruling wins and the
plan is amended through a formal plan update or ruling.

## Global Constraints

- **C1:** all artifacts are English; only agent chat may be Chinese.
- **C0:** every constraint has a runnable check and is observed red at least once (negative/
  sabotage proof) before trusted; a gate never passes by accident.
- **C5/D230:** any done/tested/implemented/verified claim names its test/command/evidence and
  matches a truthful ledger row; missing evidence is `ruled-not-built`/`deferred`/owed, never
  fake done. No slice is accepted before E0-2 provides its slice row.
- **D229 contract-first:** a slice may not implement an unconsolidated ruling; normative
  contract section, header, bindings, vendored copy and tests are synchronized in the same
  coordinated slice. Later slices may extend contract sections but may not redefine them.
- **D231 v2 mainline:** early v1 is an unsupported prototype reference; no dual support or
  translator; backlog item R cleanup trigger remains and is made testable in R1-1.
- **D232/D233:** simulator and steel use the same C89 core through a safe wrapper; Rust `Interp`
  is a test-only oracle; steel/Renode is a first-class gate leg with visible skip never `ok`.
- **D234/D221:** host owns storage; core validates before lifecycle zeroing and fails closed/
  unarmed on invalid input; v2 follows the D221 state-transition matrix and force-preserve/
  overlay ordering.
- **D235:** each gate leg reports explicit `ok`/`skip`/`fail`; skips never count as `ok`; zero
  tests/missing required checks fail; CI runs the same strict script with provisioned pinned
  tools, artifacts and C0 negative self-tests. E0-3 landed 2026-12-17; legacy pre-E0-3
  `bash scripts/check.sh` runs with any skip are historical evidence only, never slice-strict
  evidence.
- **D236/D237:** C4 host layers including `.mcp.json` are generated from `.agents/` and checked
  on a fresh clone; main repo and RTE are separate repos with a lockstep manifest and coupled
  contract/header/vendored/bindings/pin gates; submodule bumps are maintainer-manual (R10).
- **D238-D242:** versioned threat model; unified key/session/auth/replay contract; safety-stop
  paths bypass gateway auth and fail-closed audit availability and always drive safe outputs
  (D210/D240); no secrets/keys/PII in rings/logs/exports; optional listeners default off or
  loopback-only; project/config/image/DAP/CLI inputs are untrusted with allowlist schemas,
  checked conversions, cross-platform path confinement, centralized numbered limits and C/Rust
  loader parity. D239 key/session contract and D242 limits/path helper are prerequisite slices
  before their consumers.
- **D243/D248:** donor/reference pages are non-normative scoped reference with provenance
  banners/REF-D collision mapping/tracked clean-clone manifest/historical archive; docs/context
  budgets, decisions chunk archive/index, dedup/split and pruning have owning enablers.
- **D244:** standards-neutral C89 core; L1/low-level language standards and L1 compilers;
  host/L5 protocol adapters; explicit subset profiles and interop tests; no unsupported
  conformance/certification claims.
- **D245/D246/D247:** supervisor acceptance contract (heartbeat/timeout/response budget, safe
  output truth table, startup/periodic self-tests, fault injection) stays active through all
  updates/OTA and refuses real outputs when absent/failing; per-target NFR budgets/profiles/
  evidence; layered verification baseline with strict per-change and nightly/release tiers;
  coverage measured/judged/ratchet, never a certificate.
- **D249/D250/D251:** community/release/supply-chain baseline; user Diataxis docs/tested
  examples/public status; small owner-assigned slices with DoD/acceptance/rollback/ledger; no
  planned-as-shipped.
- **Tooling discipline:** never run workspace-wide `cargo fmt`; format only touched files with
  `rustfmt --edition 2024 <file>` (PIT-88). Parse `cargo test` totals from redirected files in
  unique per-run temp directories (D247/PIT-9/27); clean up temp dirs on normal/panic exit.
  Gate commands use real exit statuses, never a pipe-tail/`|| true` false green (PIT-17). No
  `pgrep -f`/`pkill -f` matching own command line; cleanup uses exact process names
  (PIT-54/120/121). No fixed `/tmp` evidence path.
- **D252:** Phase 0-2/non-production work uses the maintainer-owner + independent AI role
  review + maintainer-approval model (pause on unavailability). Before D2-5 production key
  issuance/custody and R1-6 publication, a named human backup/key-custody deputy and
  recorded dual-control approval/recovery procedure are mandatory; otherwise remain
  non-production.
- **D253:** Production/public release (R1-5/R1-6) is a hard no-waiver gate requiring all
  T4/G3-1/G3-2/G3-3 evidence green; no production-release waiver is allowed. Only the
  explicit R1-7 non-production preview/dev-snapshot channel may publish while prerequisites
  are incomplete: maintainer approval, clear `non-production preview/dev snapshot` label,
  no production signing keys/custody, no production safety/security/compliance/stability/
  SemVer claims, public missing-evidence/risk/unlock disclosure, cannot satisfy R1-5/R1-6
  and cannot be relabeled without completing the production gates.
- **D254-D257:** one logical execution model with explicit per-VM profile U (unified core
  scheduler mainline) or P (preemptive OS preserving D135); image/task table profile-neutral;
  profile per-VM in signed D204 manifest; fail-closed profile/config validation and canonical
  errors `0xD0-0xD9`; multi-VM host composition 4a/4b only (4c deferred); U native blocks
  require trusted bounded/non-blocking or cooperative-checkpoint metadata validated and in
  D196/D203 RTA; unbounded blocks only explicit P or declared non-hard-RT with outer-watchdog
  dependency; scheduling/profile fields owned by platform.yaml/deployment.yaml schema owner
  (backlog L/H, `docs/contracts/deployment-config-v1.md`), no parallel schema; D242 input
  validation applies; N0/M0 contract text frozen, P1-3 gate and all implementation/tests
  remain owed.
- **Approval:** no code, header, binding, script, CI, contract-body or test-fixture change
  lands just because it appears in this plan; each batch/slice must be explicitly authorized
  by the maintainer, have a completed task card (section 13), and pass the slice acceptance
  workflow.

## Review Focus

The five input/failure classes most likely to bite users and currently uncovered or weakly
covered; each owning slice must pin them with tests:

1. **Malformed/hostile project/config/image/CLI/gateway input** — truncated/oversized images,
   bad checksums, unknown versions/kinds, negative/overflowing lengths, path traversal/symlink/
   TOCTOU, resource exhaustion, auth/session/endpoint malformed input must fail closed with
   stable error codes/exit statuses and no partial arming. Owners: B0-2a, B0-2c, B0-3, P1-2,
   C1-6, C1-9, C1-10, C1-15, C1-16, C1-17, C1-19, D2-2, D2-5, F1-3, P1-3.
2. **Lifecycle zeroing and stale state** — caller registers/signals/task state/readback/force
   must reset or preserve exactly per D221/D234/D209 across load/init/reload/reset/stop/timeout
   and failed validation; no unarmable stale force/buffer survives. Owners: B0-1, P1-2, C1-4,
   C1-7, C1-8, C1-14, C1-15, C1-16, C1-17, C1-19, D2-1, D2-6, D2-7.
3. **Concurrency, snapshots, scheduling and priority** — torn multi-word LTIME/ring frames,
   unprotected shared writes, stale snapshot reuse/pin loss, coordinator boundary races, false
   STUCK/starvation, late/coalesced events, priority inversion and instruction-bound faults
   must be tested with bounded-blocking seam, deterministic/fault-injection harnesses and
   scheduler/state tests. Owners: C1-1, C1-2, C1-3, C1-4, C1-5, C1-7, C1-13, C1-14,
   C1-15, C1-16, C1-17, C1-18, C1-19, P1-3.
4. **Safety stop vs security/audit and privacy** — safety stop must never be blocked by gateway
   auth, key/session failure or audit unavailability; supervisor must stay active through
   updates/OTA and refuse real outputs when absent/failing; secrets/PII must not leak into
   ring/log/audit/export; non-loopback listeners require auth+TLS/mTLS+limits and explicit
   non-production override marker. Owners: D1-1, D2-2, D2-3, D2-4, D2-5, D2-8, F1-1, F1-2,
   C1-15, C1-16, C1-17, C1-19.
5. **Contract/drift/fake-green** — wall-clock or stale notes disagreeing with contracts;
   header/bindings/vendor/RTE pin drift; C4 generated-layer drift; skip counted as ok; zero
   tests; a gate passing without its negative proof; stale status/ledger claims. Owners:
   E0-1, E0-2, E0-3, E0-4, E0-5, E0-6, E0-12, E0-13, P1-3, and every slice's acceptance review.

## 2. Ownership, Roles and Approval Model

**Single-maintainer disclosure and D252 boundary:** the repository currently has one human
maintainer. All slices have one accountable owner: the repository maintainer. Phase 0-2 and
non-production development may proceed with fresh-context independent AI role reviewers as
review triggers, maintainer approval, and pause-on-unavailability disclosed; no human backup
is required for those stages. AI role reviewers are review triggers, not accountable backup
owners. Before production key issuance/custody (D2-5; signing/boot/session/audit/export keys)
and before public release publication (R1-6), a named human backup/key-custody deputy and a
recorded dual-control approval/recovery procedure are mandatory in the plan, D230 rows and
release approval record; without them development may continue non-production but no
production keys may be issued and no release may be published (D252). If a human backup is
named, this plan is amended to record the person and trigger scope. If the maintainer is
unavailable, implementation/release pauses; key custody and release approval cannot be
delegated without an explicit plan/ruling amendment.

| Slice class | Accountable owner | Backup / independent reviewer triggers |
|---|---|---|
| Docs/governance: E0-1..E0-4, E0-8, E0-12, E0-13, R1-2 | Maintainer | Fresh governance/evidence reviewers (`R-G`, `R-E`); C0 negative proof; maintainer commit approval |
| Contract/cross-repo: E0-5, E0-6, E0-9, E0-10, E0-11, P1-1, P1-3 | Maintainer | Fresh correctness + contract/governance + evidence reviewers (`R-C`, `R-G`, `R-E`); RTE/header/vendor reviewer where applicable; maintainer manually approves submodule bump (R10) |
| Verification/tooling: E0-7, G3-3 | Maintainer | `R-T`, `R-G`, `R-E`; tool pin/checksum evidence checked; CI job/artifact evidence inspected |
| v1/blocker code: B0-1, B0-2a, B0-2b, B0-2c, B0-3 | Maintainer | Fresh correctness + test/evidence + security where input path applies (`R-C`, `R-T`, `R-S`, `R-E`); RTE pin/vendor/lockstep reviewer `R-G` |
| Runtime core: P1-2, C1-1..C1-19, G1-1, G1-2 | Maintainer | Fresh correctness + test/evidence reviewers (`R-C`, `R-T`, `R-E`); security/safety lens (`R-S`) where state/stop/data-integrity applies |
| Security/safety/update: D1-1, D2-1..D2-8 | Maintainer | Fresh security + correctness + evidence reviewers (`R-S`, `R-C`, `R-E`); fault-injection/negative reports required; retain `R-T` for update/state tests; maintainer approval before merge. D2-5 additionally requires D252 named human backup/key-custody deputy and dual-control approval/recovery before production key issuance/custody |
| Observability/debug/host/standards: F1-1..F1-3, G2-1, G2-2, G2-3a..G2-3c, G2-4, G3-1, G3-2 | Maintainer | Fresh correctness + test/evidence + security-privacy reviewer where applicable (`R-C`, `R-T`, `R-S`, `R-E`) |
| v1 cleanup: R1-1 | Maintainer | `R-G`, `R-E`; archive/cleanup evidence and negative stale-v1 check inspected |
| Supply chain/release: R1-4, R1-5, R1-6, R1-7 | Maintainer | Fresh governance + security + evidence reviewers (`R-G`, `R-S`, `R-E`); actual production publication additionally requires separate explicit approval in R1-6 and D252 named human backup/key-custody deputy + recorded dual-control approval/recovery; R1-7 preview requires maintainer approval + D253 labels/no-production-key rules |
| User docs/examples: R1-3 | Maintainer | Fresh governance/evidence reviewers (`R-G`, `R-E`); link/example CI/status checks inspected |

Review roles use the repo's skills/rules (e.g., `code-review-and-quality`, `security-hardening`,
`rust-testing`, `rust-engineering`, `evidence-critic` role). A reviewer never approves a slice
whose task card/acceptance commands/evidence it did not inspect. Findings use the severity
scale in section 11; Blocking/High findings block acceptance. Accepted/deferred findings are
recorded in the slice record; unresolved disagreement is escalated to the maintainer and
recorded in Appendix A or a D entry. Periodic reconciliation: after every slice and at every
phase boundary the maintainer reviews the DAG, plan, D227 status views (when landed), D230
ledger rows and open risks; the review result is recorded in the status card/slice record and
plan changes are committed.

## 3. Enablers and Dependency DAG

```text
                         ┌──────────────────────────────────────────────────┐
                         │ Phase 0: Enablers + v1 blocker fixes             │
                         │ E0-1 status source        E0-9 D239 security    │
                         │ E0-2 ledger+slice schema  E0-10 D242 limits/path│
                         │ E0-3 strict gates/CI      E0-11 D241 privacy   │
                         │ E0-4 C4 generation        E0-12 D248 docs scale │
                         │ E0-7 threat/verify tools  E0-13 D243 donor/arch │
                         │ E0-6 contract-sync → E0-5 lockstep/RTE harness  │
                         │ E0-8 license/attribution                        │
                         │ B0-1 v1 blockers   B0-2a/b/c mechanical fixes   │
                         │ B0-3 D242 shared limits/path helpers            │
                         └──────────────────────┬───────────────────────────┘
                                                v
                         ┌──────────────────────────────────────────────────┐
                         │ Phase 1: P1-1 D171 settled-ABI alignment         │
                         │        (profile-neutral; D192/D193 load params)  │
                         │ P1-2 W1 walking skeleton (profile-neutral W1)    │
                         │ P1-3 N0/M0 scheduling contract gate (D254-D257;  │
                         │        docs frozen rev5; gate/C0/ledger owed)    │
                         └──────────────────────┬───────────────────────────┘
              ┌───────────────────────────────┼───────────────────────────────┐
              v                               v                               v
 ┌────────────────────────────┐  ┌────────────────────────────┐  ┌───────────────────────────┐
 │ Phase 2 Core Runtime       │  │ Phase 3 Safety/Update/     │  │ Phase 4 Observability/    │
 │ C1-1 seam/atomics          │  │ Security/Audit             │  │ Debug/Host                │
 │ C1-2 control/tick/counters │  │ D1-1 supervisor/OTA        │  │ F1-1 ring v2/timeline     │
 │ C1-3 snapshot pool         │  │ D2-1 boot/anti-rollback    │  │ F1-2 debug snapshots/API  │
 │ C1-4 force/LTIME force      │  │ D2-2 gateway/key-session   │  │ F1-3 CLI/input/examples   │
 │ C1-5 I/O/coordinator        │  │ D2-3 privileged audit      │  └───────────────┬───────────┘
 │ C1-6 bus manifest/table     │  │ D2-4 safety-stop/local-stop│                  │
 │ C1-7 stop/join/readback     │  │ D2-5 prod key storage      │                  │
 │ C1-8 lifecycle/zeroing      │  │ D2-6 update prepare/layout │                  │
 │ C1-9 errors/type/numerics   │  │ D2-7 update commit/fencing │                  │
 │ C1-10 caps/RAM budget       │  │ D2-8 privacy/endpoints     │                  │
 │ C1-11 REAL/TIME/constants   │  └──────────────┬─────────────┘                  │
 │ C1-12 TLV/extensions        │                 │                                │
 │ C1-13 N1 logical scheduler  │                 │                                │
 │ C1-14 N1 task_state/STUCK   │                 │                                │
 │ C1-15 N2 bare-metal U port  │                 │                                │
 │ C1-16 N3 unified OS U port  │ (deferred unlock)                               │
 │ C1-17 N4 multi-VM 4a/4b     │ (4c deferred)                                   │
 │ C1-18 N5 multi-core (M4)    │ (D166 deferred unlock)                          │
 │ C1-19 N6 P preemptive OS    │                 │                                │
 └──────────────┬─────────────┘                 │                                │
                └───────────────────────┬───────┴────────────────────────────────┘
                                        v
                         ┌──────────────────────────────────────────────────┐
                         │ Phase 5 Feature & Standards/Target Expansion     │
                         │ G1-1 FBs/CALL/native (D256 admission) G1-2 full  │
                         │ G2-1 L1 standards  G2-2 host adapter framework    │
                         │ G2-3a/b/c protocol profiles (one per slice)       │
                         │ G2-4 61499 host/L5  G3-1 steel/NFR profiles      │
                         │ G3-2 target/HIL/real-output safety evidence      │
                         │ G3-3 nightly long fuzz/mutation/soak/platform    │
                         │ N7/M6 six-scenario matrix mapped to G3-1/G3-2/   │
                         │ G3-3 + R1-5/R1-6 release gates (no new numbering)│
                         └──────────────────────┬───────────────────────────┘
                                                v
                         ┌──────────────────────────────────────────────────┐
                         │ Phase 6 Release Readiness                        │
                         │ R1-1 v1 cleanup trigger (needs G3-1)             │
                         │ R1-2 community/release governance (parallel P0)  │
                         │ R1-3 user docs/examples/public status            │
                         │ R1-4 supply chain/SBOM/signing/packaging         │
                         │ R1-5 pre-publication readiness/dry-run gate      │
                         │ R1-6 production publication (separate approval)   │
                         │ R1-7 non-production preview channel (D253)       │
                         └──────────────────────────────────────────────────┘
```

Parallel rule: after Phase 0 exit and the relevant Phase 1 gates, only slices whose listed
dependencies are green may start. P1-1/P1-2 are explicitly profile-neutral and do not depend
on P1-3; profile-dependent slices depend on P1-3 (N0/M0) as listed. Phase 4 slices with Phase
3 dependencies wait for those gates. R1-2 and R1-4 may start in parallel once their Phase 0
prerequisites are green. N0-N7/M0-M6 mapping: N0/M0=P1-3 gate; N1=C1-13/C1-14; N2=C1-15;
N3=C1-16 (deferred unlock); N4=C1-17 (4a/4b, 4c deferred); N5=C1-18 (D166 deferred unlock);
N6=C1-19; N7/M6=G3-1/G3-2/G3-3 + R1-5/R1-6 six-scenario release evidence (no second ledger). Across every phase, the following are
continuous requirements, not end-of-project tasks: D247 verification tiers; D238/D242
threat/input baselines; D246 NFR declaration/evidence; D227/D230/D248 status/ledger/docs
budgets; D229/D237 contract-sync/lockstep; D245 supervisor policy; D240 safety-stop priority.

## Automated Test and Acceptance Architecture

### Test tiers (D247)

Existing commands are listed as they exist today; entries marked `[planned: <slice>]` are
created and wired by the named slice, and must be observed failing (C0) before trusted. E0-7
owns `docs/plans/v2-runtime/VERIFICATION.md` (proposed) pinning exact tool versions, flags,
target triples, skip/fail handling and exclusion rationale for every required tier before
Phase 1 exit. Slice task cards must cite these commands or exact per-slice commands/oracles.

| Tier | Trigger | Required checks / commands | Evidence |
|---|---|---|---|
| T0 hygiene/gates | every commit | `git diff --check`; `bash scripts/gate-i18n.sh`; `bash scripts/gate-memory-digest.sh`; `bash scripts/gate-ruling-evidence.sh`; `bash scripts/gate-doc-recon.sh`; required fail-closed provenance gate `[planned: E0-13; current gate-provenance.sh skip-exit-0 is a defect]`; commit-shape check via `git log -1 --format=%B \| bash scripts/check-commit-shape.sh` for the commit under test (or pre-commit hook); `[planned: E0-1] bash scripts/gate-doc-currency.sh`; `[planned: E0-2] bash scripts/gate-traceability.sh`; `[planned: E0-4] python3 scripts/agents/agents-cli.py check`; `[planned: E0-5] bash scripts/gate-lockstep.sh`; `[planned: E0-6] bash scripts/gate-contract-sync.sh`; `[planned: E0-3] bash scripts/gate-selftest.sh`; `bash scripts/gate-scheduling-contract.sh` (N0/M0 contract consistency + C0 negatives); `[planned: E0-12/E0-13] size/freshness/archive/provenance gates` | command exit status and log in unique `RUN_DIR`; generated/hash evidence; no secrets/large output in ledger |
| T1 unit/static | every code slice | `pixi run cargo check --workspace`; `RUN_DIR="$(mktemp -d)"; trap 'rm -rf "$RUN_DIR"' EXIT`; `pixi run cargo test --workspace > "$RUN_DIR/opendiads-test.txt" 2>&1` then inspect that file; per-crate `pixi run cargo test -p <crate> <test>`; `pixi run cargo clippy --workspace --all-targets -- -D warnings`; RTE current v1 baseline `(cd 3rdparty/OpenDIADS-RTE && bash check.sh)` only as legacy evidence until E0-5/slice task cards add v2/negative/ctest legs; single-file `rustfmt --edition 2024 <changed.rs> --check` if touched; no unwrap in production, no debug prints | redirected test summary/suite counts from file; command exit status; clippy log; RTE check output |
| T2 contract/golden/differential | contract/ABI/runtime/loader slices | contract-sync gate; bindgen idempotence; header/vendored/bindings hash pin; golden cases; C core vs Rust `Interp` differential; C/Rust loader parity error codes; 32/64-bit layout assertions; negative fixtures (bad header/version/size/checksum/index/path/TLV) | golden outputs, test names, layout matrix, negative-proof red logs |
| T3 sanitizers/static/32-bit/fuzz-smoke/hermetic/artifacts/coverage | required per D247 for per-change tiers; E0-7 pins exact commands/flags | ASan+UBSan C build+ctest: `cmake -S 3rdparty/OpenDIADS-RTE -B "$RUN_DIR/rte-asan" -DCMAKE_C_FLAGS="-fsanitize=address,undefined -fno-sanitize-recover=all -fno-omit-frame-pointer -O1 -g"` then `cmake --build "$RUN_DIR/rte-asan"` and `ctest --test-dir "$RUN_DIR/rte-asan" --output-on-failure`; C static analysis (scan-build/clang-tidy pinned by E0-7); eligible Rust Miri tests `pixi run cargo +nightly miri test -p <crate> <test>` with exclusion list; 32-bit Rust `pixi run cargo test --target i686-unknown-linux-gnu -p <crate>` and C `-m32` build/ctest; fuzz-smoke/property target per parser/format `pixi run cargo test -p <crate> --test fuzz_smoke` or pinned cargo-fuzz target with bounded corpus/seeds; hermetic runner `[planned: E0-7] bash scripts/run-hermetic.sh -- <command>` (unique HOME/temp, no network, clock injection, cleanup on panic); coverage `[planned: E0-7]` C `llvm-cov/gcov` + Rust `cargo llvm-cov` JSON; JUnit/artifact upload; C0 gate self-tests; TSan/helgrind or documented exclusion+runtime decision from E0-7 | CI job URLs/artifact names, command logs, unique log path, exit statuses recorded in ledger; coverage JSON/baseline/judgement record |
| T4 nightly/release heavy tier | nightly and pre-release (G3-3 owns campaign execution; E0-7 provisions jobs) | long fuzz/property campaigns; `cargo-mutants`/sabotage runs; Renode/steel HIL and target supervisor fault injection (G3-2/G3-1); NFR target measurements/soak (G3-1); expanded OS/compiler/platform matrix; coverage baseline/ratchet report judged on critical paths | nightly/release job links/artifact names; evidence recorded in ledger; failures block production release (no waiver, D253); non-production preview R1-7 is a separate labeled channel |
| T5 release only | separate approval | D249 release checklist, SBOM/signing/provenance/checksums/immutable release, SemVer/CHANGELOG, D228 license/attribution, D227/D250 public status/docs, D231 v1 cleanup, packaging metadata/CMake install/export/find_package | R1-5 preflight evidence + R1-6 release approval record; actual publish/tag/sign is separate explicit decision |

**Acceptance command rules:**
- Every acceptance command is run with its real exit status recorded; never judge pass/fail by
  a pipe tail (`cmd | head`) or a `|| true` cleanup.
- `cargo test` totals come only from redirected output files in a unique per-run `mktemp -d`
  directory (D247/PIT-9/27); cleanup on normal/panic exit; never reuse a fixed `/tmp` file.
- A missing tool/leg is a visible `skip`/`fail` per D235, never `ok`. Planned/not-yet-provisioned
  tools must appear as explicit failures/skips until provisioned in CI and locally.
- E0-3 landed: the strict gate command is `bash scripts/check.sh --strict` (also forced by
  `CI=1`/`CI=true`); it exits nonzero on any skip on a required leg, missing/malformed result,
  exit-code mismatch, unknown leg, missing required file/anchor, and zero collected tests.
  Whitelisted optional-leg skips (currently only `provenance` until E0-13) are recorded in the
  summary/artifact and never count as ok. A pre-E0-3 legacy `check.sh` pass with a skip is
  historical evidence only, never slice-green evidence.
- A negative test/sabotage is observed red before the corresponding positive gate is trusted
  (C0); record the red command/output and the green rerun.
- Coverage is measured with the pinned E0-7 command, compared with the recorded baseline/ratchet,
  and new critical paths are judged in the slice record; a bare percentage without judgement is
  not coverage evidence.
- T4 applicability must be declared per slice/task card; when T4 is deferred, the production
  release gate remains blocked with no waiver (D253); an R1-7 non-production preview may be
  published separately only with its labels/disclosures and cannot satisfy R1-5/R1-6.
- Acceptance evidence is compact: command, exact exit status, test names/counts, CI/artifact
  reference, unique log path, date/tool version if relevant, coverage judgement, NFR/threat-
  model declaration; never secrets/large logs/full dumps.

### Concurrency and fault-injection determinism policy

E0-7 defines the reusable deterministic test harness contract and E0-7/C1-1/C1-2/C1-5/C1-13/
C1-14/C1-15/C1-16/C1-17/C1-19/D1-1/D2-6/D2-7 consume it; shared-cooperative 4b tests add
owner/barrier/lease trace seeds and no-TLS/sibling-isolation negatives:
- Seam hook points for atomic load/store/RMW/memory-barrier/thread-switch/critical-section
  injection, deterministic step/barrier control and virtual clock; seeded replay with seed
  recorded in evidence; fixed iteration/repeat counts and timeout budgets per test class.
- Fault injection for heartbeat/timeout/loss, clock reset, memory exhaustion, disk-full/fsync
  failure, power/brown-out/reset, corrupted images/frames and OTA interruption; each fault has
  a named test and expected fail-closed/safe-output result.
- Threaded C concurrency tests run under ASan+UBSan and either TSan/helgrind or a documented
  exclusion/runtime limitation with rationale in `VERIFICATION.md`; tests are deterministic or
  carry a recorded seed/replay command. A flaky test is quarantined with an issue/ruling and
  cannot silently count as green; capture output before touching timing-sensitive tests
  (PIT-32).
- Hermetic runner `[planned: E0-7]` reuses unique temp/HOME dirs, disables network, injects a
  fixed test clock where applicable and cleans up on panic; all T3/hermetic claims cite it.

### Per-slice tier and obligation matrix

Every slice ID maps to one class below; `R` = required, `NA` = not applicable with reason, and
slice task cards must instantiate exact commands/tests/oracles before authorization. All slices
require T0. R1-5/R1-6 are the only production T5 slices; R1-7 is preview-only T5 (not
production release). Production release readiness requires all T4 evidence via G3-1/G3-2/
G3-3 with no waiver (D253); R1-7 preview cannot satisfy that gate.

| Class | Slice IDs | T0 | T1 | T2 | T3 | T4 | T5 |
|---|---|---|---|---|---|---|---|
| G-DOC | E0-1, E0-2, E0-3, E0-4, E0-8, E0-12, E0-13, R1-2 | R | script self-tests/checks | contract/gate checks where applicable | gate C0/hermetic self-tests | NA (R1-2 dry-run only) | NA |
| G-CONTRACT | E0-5, E0-6, E0-9, E0-10, E0-11, P1-1, P1-3 | R | R (header/layout/negative C/Rust tests) | R | R (hermetic/layout/32-bit/fuzz fixtures) | NA (covered by consumer slices) | NA |
| V-TOOL | E0-7 | R | R (tool/gate self-tests) | R (tool matrix validation) | R (job provisioning/C0) | R (provisions T4 jobs; G3-3 executes evidence) | NA |
| B-V1 | B0-1, B0-2a, B0-2b, B0-2c, B0-3 | R | R | R (golden/C-Rust parity) | R (ASan/UBSan/32-bit/fuzz-smoke for loaders/parsers) | NA (baseline recorded by E0-7) | NA |
| P1 | P1-2 | R | R | R | R | NA (release blocked until G3-1/G3-3) | NA |
| C-RT | C1-1, C1-2, C1-3, C1-4, C1-5, C1-6, C1-7, C1-8, C1-9, C1-10, C1-11, C1-12, C1-13, C1-14, C1-15, C1-16, C1-17, C1-18, C1-19 | R | R | R | R | NA (release blocked until G3-1/G3-3) | NA |
| D-SAFE | D1-1, D2-1, D2-2, D2-3, D2-4, D2-5 | R | R | R | R (fault injection/security/dumps/leak scans) | NA until G3-2 target/HIL for production real-output claim | NA |
| D-UPD | D2-6, D2-7 | R | R | R | R (fault injection/update negative/sanitizer) | NA (G3-1/G3-2 before production claim) | NA |
| D-PRIV | D2-8 | R | R | R | R (privacy/redaction/endpoint negative/hermetic) | NA (G3-1 before release) | NA |
| F-HOST | F1-1, F1-2, F1-3 | R | R | R | R (fuzz/property/privacy/input/hermetic) | NA (release blocked until G3-3) | NA |
| G-FEAT | G1-1, G1-2, G2-1, G2-2, G2-3a, G2-3b, G2-3c, G2-4 | R | R | R | R (parser/compiler/adapter fuzz/property/sanitizer/32-bit where applicable) | NA (release blocked until G3-3) | NA |
| G-TARGET | G3-1, G3-2, G3-3 | R | R | R | R | R (target/nightly/HIL/long fuzz/mutation/soak/matrix/coverage ratchet) | NA |
| R-REL | R1-1, R1-3, R1-4, R1-5, R1-6, R1-7 | R | R (scripts/examples where code) | R (release/contract/artifact checks) | R (release artifacts/supply chain/hermetic/examples) | R (R1-5/R1-6 require all G3-1/G3-2/G3-3 evidence green with no waiver per D253; R1-7 is preview-only, not production T4 satisfaction) | R1-5 preflight + R1-6 production publication only; R1-7 preview cannot satisfy production T5 |

### Scheduling profile and N0/M0 acceptance matrix (D254-D257)

Every scheduling/profile slice (P1-3, C1-1..C1-5, C1-7..C1-10, C1-13..C1-19, D1-1, D2-1,
D2-4, D2-6, D2-7, F1-2, F1-3, G1-1, G3-1/G3-2/G3-3) maps to these required evidence classes
in addition to its row/tier assignment; exact test names/commands/oracles are appended in its
task card before authorization:

| Area | Profile U required evidence | Profile P required evidence | Shared / multi-VM / deferred evidence |
|---|---|---|---|
| Scheduler/preemption/priority/bounds | step-boundary preempt/cyclic order/quantum/instruction-bound exact-boundary tests; U priority/rotation/late/event coalescing; deterministic trace | OS scheduling-point preemption/OS priority mapping D146/D172/turn or load-reject/thread join D148/D179 tests | 4b shared cooperative owner/barrier/lease/no-TLS/jitter tests; N5 deferred until D166 activation + real multi-core port |
| Snapshots/force/observation | one read-only per-tick shared snapshot D117; concurrent reader/writer/force-overlay tests | per-task release snapshot D152; thread-safe observation/force tests | 4b lease handoff snapshot/barrier tests; no cross-VM state in TLS |
| Stop/join/readback/lifecycle | controller stop D94/D210 slice/step deadline; D220 stop-readback; D221 matrix profile U cells | thread join deadline/D179 no final fill/write; D220/D221 profile P cells | 4a/4b sibling-VM isolation/lease-loss/stall fail-closed tests; D240 safety-stop across profiles |
| Native blocks | D256 trusted declaration/version/identity validation, bounded/non-blocking/checkpointed admission, RTA inclusion, 0xD5-0xD9 fail-closed/exceeded/missed tests | D135 item 10 OS preemption/priority policy; blocking native watchdog/stop/timeout tests | unbounded/non-checkpointed only explicit P or declared non-hard-RT + outer-watchdog dependency/truthful status negative; no U->P fallback |
| Debug/pause/step | step-boundary pause/step/breakpoints/published views/snapshot-only PAUSED/STOPPED/API-only mutation tests | coordinated per-task thread pause/step/snapshot/API-only mutation tests | 4b shared-thread ownership fencing/no cross-VM mutation tests; D219/D207 audit |
| Profile/config/manifest/schema | D204 manifest + deployment-config-v1 profile required/match/capability/config invalid/missing/unsupported/mismatch negative tests; 0xD0-0xD4 | P priority_levels/turn_support capability mismatch/load-reject negatives | worker_pool/unknown mode rejected; D242 allowlist/path/limits/overflow/C-Rust parity/fuzz-smoke on config parsers; D257 no parallel schema |
| Safety/privacy/audit | D240 safety-stop bypasses auth/fail-closed audit and drives safe outputs under U; D241 scrubber/redaction on exports | same under P per-task threads; join/stop timeout safety | 4a/4b sibling/lease-loss safety-stop isolation; no secrets/PII in ring/log/audit/export; C0 red proof |
| Warm update/profile | same U profile preserved or stop+full reload/ruled transition; 0xD4 negatives; D206/D208/D209 tests | same P profile; thread/priority/join restart rules; 0xD4 negatives | 4a/4b execution ownership preserved or stop/reload; profile/group move only quiescent; 4c deferred no claim |

N0/M0 contract text is frozen in `docs/contracts/opendiads-bc-v2.md` and
`docs/contracts/deployment-config-v1.md`; P1-3 supplies the consistency gate + C0 negative
fixtures (missing profile error ID/matrix row gap, 4c claim, unbounded U block admitted,
parallel schema accepted, implicit profile fallback accepted) before profile-dependent slices
start. N0/M0 gate/negative fixtures/ledger row remain owed until explicitly authorized.

### NFR declaration rule

D246 requires each slice to declare applicable per-target NFR budgets/limits/evidence or an
explicit non-production/deferred status with unlock condition. Before G3-1 establishes NFR
profile tables/target measurements, every runtime/safety/update/security slice acceptance record
must include `NFR declaration: non-production (D246 profile/evidence owed; unlock G3-1/G3-2)`
unless the slice provides its own measured evidence within D246 budgets. Phase exits verify
these declarations; G3-1/G3-2/G3-3 convert eligibility to production evidence where claimed.

### Definition of Done (every slice, D251)

A slice is done only when all of the following are true:
- [ ] Slice task card (section 13) exists and was reviewed before authorization: exact files/
  interfaces/test paths/test names/commands and expected exit codes/error codes/output oracles,
  C0 red sabotage/fixture, tier mapping (T0-T5 with NA reasons), NFR declaration, threat-model
  update if a trust boundary changed, and rollback.
- [ ] Slice row exists in E0-2 ledger with owner/backup reviewer, dependencies, rulings/contract
  sections, scope, acceptance/evidence, rollback and `D230` linkage; no slice accepted before
  E0-2 schema/ledger row exists.
- [ ] Required normative contract section/header/bindings/vendored copies/tests are synchronized
  (D229/D237); forbidden unsettled values were not invented; extensions did not redefine a
  prior section.
- [ ] For scheduling/profile-dependent slices: P1-3 (N0/M0) gate accepted, task card cites the
  D254-D257 profile matrix tests/error IDs/schema fields, and acceptance explicitly covers
  U/P/shared/deferred boundary without profile-assumption leakage.
- [ ] Behavior is implemented; every new branch/loop/parser/security boundary has a test or
  assert-based self-check; tests were red first (C0); coverage baseline/ratchet and critical-
  path judgement recorded.
- [ ] All required T0-T3 tiers for the slice pass; skipped/missing tools are visible and never
  counted `ok`; T4 applicability declared; strict `bash scripts/check.sh --strict`/CI-equivalent
  passes after E0-3; evidence captured in unique temp paths/CI artifacts.
- [ ] Security/safety/privacy/input/NFR/verification requirements for the slice have declared
  evidence, non-production/deferred unlock, or measured D246 evidence; no production real-
  output/key claim from mock/simulator-only evidence.
- [ ] Docs/status/plan/ledger updated with truthful row and evidence pointers; D227 views stay
  green; no fake done; docs/architecture if direction changed; threat model reviewed/updated if
  applicable.
- [ ] Independent reviewer verdict recorded; maintainer approval recorded; commit(s) reference
  slice and ruling IDs.
- [ ] Rollback path is stated and feasible; no hidden scope or known regression.

### Slice acceptance record template

```text
Slice ID: <E0-1 ...>
Task card/revision: <plan section/commit>
Authorized by/date: <maintainer decision>
Rulings/contract: <D-ids, contract section>
Profile/scheduling scope: <U / P / profile-neutral / 4a / 4b / deferred - evidence>
Commits: <hashes>
Commands (unique RUN_DIR; redirected logs; exact exit status):
- <command> -> exit 0 | fail, log <path>/<CI artifact>
Negative proofs observed red (C0):
- <sabotage/fixture> -> expected fail, observed <fail>; restored -> pass
Test tiers: T0=..., T1=..., T2=..., T3=..., T4=... (N/A reason), T5=... (N/A reason)
Coverage judged: <baseline/ratchet result + critical-path judgement>
NFR declaration: <D246 profile/budget evidence OR non-production/deferred with unlock>
Threat-model update: <updated/reviewed path or N/A reason>
Reviewer verdict: <approve / changes requested / findings dispositions>
Ledger row: D230:<slice-id> status/evidence/docs updated
Rollback: <revert commits / restore pins / data impact>
Residual risk/owed: <items or none>
```

## 4. Phase 0 — Enablers and Existing Blocker Fixes

Owner shorthand: `M` = maintainer (accountable); `R-C`, `R-E`, `R-G`, `R-S`, `R-T` = fresh
independent reviewer roles from section 2. Human backup is unavailable and disclosed; every
slice still requires reviewer sign-off plus maintainer approval. `D230:<id>` is the E0-2 ledger
slice key. E0-6 must precede E0-5 (contract hash/schema first, lockstep manifest/gate second);
no cycle exists. B0 code slices require E0-2/E0-5/E0-6 where listed to keep RTE pins and ledger
evidence truthful.

| ID | Scope (in / out) and files/APIs (planned) | Deps | Rulings / contract | Owner/Rev | Automated acceptance / evidence | Rollback | Ledger |
|---|---|---|---|---|---|---|---|
| E0-1 | Present-state machine source + generated/validated docs views + doc-currency gate; proposed `docs/status.json`, `scripts/status-render.py`, `scripts/gate-doc-currency.sh`, view checks in `docs/README.md`/`README.md`/plans; enforce `status.md` <8 KiB. Out: no product behavior changes; D248 full budget/archive handled by E0-12. | none | D227/D248/D251; C4/C5 | M / R-G,R-E | Schema rejects missing/unknown/duplicate status; gate fails on stale view/oversize status/contradictory done claim; C0 negative fixtures observed red; generated views deterministic/idempotent; existing docs gates green; strict `bash scripts/check.sh --strict` after E0-3 | Revert gate/generator/view edits; docs return to manual snapshot; row back to ruled-not-built | D230:E0-1 |
| E0-2 | Versioned JSON traceability ledger + slice-row schema + checker/gate + generated Markdown view + honest D1-D251 backfill; proposed `docs/traceability/ledger.json`, `scripts/gate-traceability.sh`, `docs/traceability.md`, fixtures `tests/gates/fixtures/traceability/`. Schema has one row per `## Dnnn` plus slice entries keyed `slice:<id>` (owner/reviewer, deps, rulings, status, impl, tests, evidence, docs, rollback, unlock), validated fail-closed. Out: no external req SaaS/ReqIF; no slice acceptance without a slice row. | none | D226/D230/D251; C0/C5 | M / R-G,R-E | Every D ledger entry has exactly one row/group; orphan/fake impl/test/status/deferred-without-unlock/duplicate/contradictory-done/slice-row-without-ruling all fail; D1-D251 backfilled truthfully (`ruled-not-built` for v2 docs-only, `deferred` unlocks named, real v1 links only); generated view deterministic; all slice rows updatable/validated; C0 red/green recorded; all slices depend on E0-2 for acceptance | Revert ledger/gate/view; no product or git-history impact; row back to owed | D230:E0-2 |
| E0-3 | Gate tri-state protocol and strict CI equivalence: `scripts/check.sh --strict` semantics (nonzero on any skip/missing required leg/zero tests), CI workflow(s), provisioning/tool matrix with checksum/signature verification for downloaded tools/actions, artifacts/JUnit, gate self-test `scripts/gate-selftest.sh`; planned visible skip never ok. Out: no application behavior changes; tool-specific T3/T4 jobs provisioned by E0-7. | none (coordinate with E0-1/E0-2/E0-4/E0-7) | D233/D235/D247/D238/D249; C0 | M / R-G,R-E | Simulated skip -> nonzero fail; zero-test leg -> fail; missing required check/empty/renamed anchor -> fail; strict `bash scripts/check.sh --strict` green locally and in CI; CI uses same script/provisioned pinned tools with verified checksums/signatures; negative self-tests observed red then green; artifact index uploaded; pre-E0-3 legacy skip behavior recorded | Revert script/CI/hook to previous passing state; row back to ruled-not-built | D230:E0-3 |
| E0-4 | C4 full generation from `.agents/` for `AGENTS.md` regions, `CONSTRAINTS.md`, `SKILL.md`, `.opencode/opencode.json` `mcp{}` and committed deterministic `.mcp.json`; local overlays gitignored; pre-commit checks index without rewriting worktree; fresh-clone check without sync. Out: no product rules/skills content rewrite beyond generation mechanics. | none | D236; C4; D235 | M / R-G,R-E | Generator deterministic (run twice no diff); fresh clone `python3 scripts/agents/agents-cli.py check` passes without sync; drift in `.agents` fails before sync; `.mcp.json` committed/deterministic; pre-commit read-only check; existing `scripts/agents/test_agents.py` extended with red negatives | Revert generator/target config/hook/generated files together; no runtime impact | D230:E0-4 |
| E0-5 | Cross-repo lockstep manifest and gates: proposed `docs/contracts/lockstep.json` (main commit/contract hashes, RTE gitlink pin, header/vendored/bindings hashes), `scripts/gate-lockstep.sh`; extend RTE standalone test harness/gate (v2 loader/negative/ctest/sanitizer/32-bit hooks; current 3-leg `check.sh` is v1 baseline only) and keep RTE standalone checks/corpora independent of main-repo tools; maintainer manual submodule bump procedure (R10). Out: no submodule bump except authorized coordinated slice. | E0-6 | D237/D229/D235 | M / R-C,R-G,R-E | Manifest resolves real gitlink/contract/header/vendor/bindings; each simulated drift (submodule/header/binding/contract) fails; RTE standalone `(cd 3rdparty/OpenDIADS-RTE && bash check.sh)` passes without main tools; extended RTE harness negative cases/c0 proof; submodule pin change independent chore commit; C0 negatives | Revert manifest/gate/procedure/harness docs; restore gitlink pin if tested; row back to owed | D230:E0-5 |
| E0-6 | Contract-sole authority sync gate `scripts/gate-contract-sync.sh` + v2 contract sections needed by Phase 1: ABI/context exact-pair (D157/D171/D176/D198/D200), D190 control block, version dispatch/header/image_sum/minimal load/error rules (D158/D159/D184/D202), minimal typed/constant subset (D160/D161/D184), D192 `odi_runtime_caps` + D193 bus slot/direction load-parameter contracts, minimal D186/D225 ring record/kind subset needed by W1; D157-D201 remaining bodies consolidated per later slices without inventing values. Out: no unsettled fields guessed; full bodies beyond Phase 1 needs stay slice-owned. | none (E0-5 consumes it) | D229/D171/D251; v2 contract; D192/D193/D186/D202/D225 | M / R-C,R-G,R-E | Gate extracts/checks declared contract constants/layout against header/bindings/vendor; mutating either side fails; required v2 sections contain normative values only from accepted rulings; no duplicate hand-written authority; extension rule documented (later slices extend only); C0 negative fixtures; header/bindings/vendor stay consistent | Revert gate/section additions; header not modified until P1-1; row back to owed | D230:E0-6 |
| E0-7 | Verification/security baseline: D238 threat model `docs/security/threat-model.md` (assets/trust boundaries/data flows/STRIDE+ICS/OT/controls/gaps/residual risk/review triggers) + D247 `docs/plans/v2-runtime/VERIFICATION.md` pinning exact commands/tool versions/flags/exclusions for T0-T5, coverage baseline/ratchet (`cargo llvm-cov`/C gcov), hermetic runner `scripts/run-hermetic.sh`, deterministic/fault-injection harness contract, TSan/helgrind decision, fuzz-smoke/property harness conventions, nightly/T4 job skeleton, tool checksum/signature verification. Out: no product runtime security implementation yet; concrete parser tests land in B0-2/B0-3/P1-2/C1-*. | E0-3 (gate plumbing) | D238/D242/D247/D235/D246 | M / R-S,R-G,R-T,R-E | Threat-model checklist complete; each verification tier has exact command, pinned tool/version, skip/fail behavior and red/green sabotage proof; hermetic runner negative proof (detects HOME/network/temp leak) and cleanup on panic; coverage baseline recorded and threshold policy defined; deterministic harness seed/replay contract; nightly/T4 job skeleton fails visibly when not provisioned; missing tier visible fail/skip never ok | Revert docs/job/tool config; keep existing gate baseline; row back to owed | D230:E0-7 |
| E0-8 | License/attribution baseline per D228: MIT text/attribution for RTE/vendored C89, NOTICE/SPDX updates, fail-closed license/dependency/provenance gate hardening; release-artifact checks listed for R1-4. Out: no relicense and no legal claim beyond D228. | E0-2 (acceptance row) | D228; existing `gate-license.sh`/`gate-deps.sh` | M / R-G,R-E | License/deps/provenance gates pass on clean tree; planted incompatible/unknown license/attribution absence fails; MIT text/attribution covers RTE/vendored files; release artifact checks listed for R1-4; C0 negative proof | Revert files/gate edits; no history rewrite; row back to owed | D230:E0-8 |
| E0-9 | D239 unified security key/session/authn/replay contract authoring and key inventory/profiles/protected-storage/simulation-mode decision: proposed `docs/contracts/security-key-session-v1.md` + key purpose/separation/algorithms/minimum strength/CSPRNG/token entropy/nonce/freshness/replay window/binding/expiry/rotation/revocation/zeroization/storage profiles/production-vs-simulation marker/no-homegrown-crypto/maintained-library inventory. Out: no production key issuance or implementation yet; contract consumed by D2-1/D2-2/D2-3/D2-5/D2-7/F1-1/R1-4. | E0-6 (contract-sync gate) | D239/D191/D204/D206/D228/D238/D229 | M / R-S,R-C,R-G,R-E | Versioned contract sections match D239 items; contract-sync gate covers it; negative fixtures reject missing purpose/weak algorithm/missing rotation/revocation/zeroization/simulation-marker policy; key inventory lists crypto primitives/sources; review checklist and C0 proof recorded | Revert contract/gate additions; no key material created; row back to owed | D230:E0-9 |
| E0-10 | D242 central numbered resource limits table + cross-platform canonical path/no-follow input-validation contract + shared fixture corpus: proposed `docs/contracts/runtime-limits-v1.md` (numbered limits checked before allocation) and canonical path/schema policy; shared fixtures under `tests/fixtures/input-limits/` for traversal/symlink/TOCTOU/absolute/oversize/overflow cases. Out: implementation helper lands in B0-3/P1-2/F1-3, not here. | E0-6 (contract-sync gate) | D242/D229/D238/D247 | M / R-S,R-C,R-G,R-E | Numbered limits table covers image/config/CLI/DAP/network buffers/allocation checks; every limit referenced by ID; shared fixture matrix defines expected fail-closed error/exit codes; path policy covers Windows/POSIX/symlink/reparse/TOCTOU; contract-sync gate passes; C0 negative fixture proof; no product code change | Revert contract/fixtures; no runtime impact; row back to owed | D230:E0-10 |
| E0-11 | D241 data classification/scrubber/endpoint policy + shared fixtures/override marker contract: proposed `docs/security/data-handling-policy.md` defining data classes, prohibited secret/PII fields, shared scrubber API/behavior, retention/rotation/deletion/ACL policy, endpoint matrix (default off/loopback, non-loopback auth+TLS/mTLS+limits, explicit non-production override marker), resource-exhaustion bounds. Out: implementation in D2-8/F1-1/F1-2/F1-3. | E0-7 (threat model) | D241/D238/D242/D247/D229 | M / R-S,R-G,R-E | Policy covers all export/log/metric/DAP/endpoint classes and D241 items; shared fixtures include planted tokens/keys/PII across ring/log/CSV/JSON/MCAP/DAP/text; negative fixtures for unmarked insecure non-loopback override, retention/deletion/ACL violation, resource exhaustion; C0 red/green recorded | Revert policy/fixtures; no runtime/log changes; row back to owed | D230:E0-11 |
| E0-12 | D248 documentation/context scale governance: top-level/always-on instruction budget initially 64 KiB enforcement/migration, status <8 KiB, decisions archived verbatim in chunks + master index + D230 searchable index, docs split/dedup, skills/rules prune/owner table, size/freshness gates with C0 negatives. Out: no product behavior change; E0-1 handles status/doc-currency views. | E0-1 | D248/D227/D243/D230 | M / R-G,R-E | Budget check fails over-limit instructions/status; decisions chunk archive covers all D1-D251 uniquely with master index and no default full-history load; doc size/freshness/duplicate checks; skills/rules inventory/owner table complete; C0 negative fixtures (over cap, duplicate/missing ID/chunk, stale index) red then green | Revert docs migration/gates; chunk archive preserved in git history; row back to owed | D230:E0-12 |
| E0-13 | D243 donor/reference namespace/provenance/archive migration: mandatory provenance banners, `REF-D<n>` collision mapping/erratum (including historical bare D119/D114 donor refs), tracked clean-clone provenance manifest independent of `.refinfo` (fail-closed when donor absent), historical plans archived with `git mv` + archived/historical status and live index links, doc gates/C0 fixtures. Out: no donor translation content rewrite beyond banners/scoping/archive moves. | E0-1 | D243/D227/D228/D230/D235 | M / R-G,R-E | Every donor/reference page carries banner and scoped IDs; manifest resolves in clean clone without `.refinfo`; provenance gate fails closed when donor data absent/present mismatch; archive paths/links resolve and live index excludes archived plans; planted missing banner/ID/manifest drift/archived-listed-live fail red then green; C0 negatives | Restore files from git/archive; manifest/gate revert; no history rewrite; row back to owed | D230:E0-13 |
| B0-1 | Existing v1 blockers: D80 instruction bound in `3rdparty/OpenDIADS-RTE/src/sched.c`, pause clearing at pass boundary (D89/D95/D129), caller register/signal/state zeroing at load with validate-then-zero fail-closed (D234/D87/D99); coordinated RTE commit + main gitlink pin bump + vendored/bindings/lockstep manifest update with maintainer manual submodule approval (R10). Out: no v1 feature additions; no v2 behavior. | E0-2, E0-5, E0-6 | D80/D84/D87/D89/D95/D99/D121/D129/D132/D234/D237 | M / R-C,R-T,R-S,R-E,R-G | Regression tests fail on current code and pass after fix: instruction-bound stop at exact boundary, paused task survives passes and misses releases, load zeros registers/signals only after validation, invalid image fails closed/unarmed with no partial zeroing/arming; existing v1 goldens unchanged; RTE pin/vendor/lockstep gates green; `(cd 3rdparty/OpenDIADS-RTE && bash check.sh)` / extended harness and strict `bash scripts/check.sh --strict` green; C0 negative sabotage; manual pin bump recorded | Revert commits and restore gitlink pin/vendor/bindings together; header/ABI unchanged; ledger row reverts; no storage migration | D230:B0-1 |
| B0-2a | Loader/input bounds and C/Rust parity blockers: C/Rust loader >65535 guard/bounds/overflow fixes, C core startup/pause/fault-latch defects, loader/input fail-closed behavior + focused regression/parity tests; coordinated RTE commit/pin/vendor/lockstep update. Out: no broad C rewrite; no unrelated cleanup. | E0-2, E0-5, E0-6 | D234/D242/D202/D224/D237/D247; review findings | M / R-C,R-T,R-S,R-E,R-G | Each defect has reproducing failing test/command and red-to-green proof; malformed/oversize/overflow/truncated inputs fail closed with documented error/exit codes; C/Rust loader parity; ASan/UBSan/32-bit checks for touched C; RTE pin/vendor/lockstep gates green; C0 negatives | Per-defect revert commits + restore RTE pin/vendor; no schema/data migration; rerun previous green gate | D230:B0-2a |
| B0-2b | Compiler/oracle/DAP blockers: ST lexer/if-else defects, DAP output overflow/limits, focused regression/protocol negative tests. Out: no new compiler features or protocol surface; no unrelated refactor. | E0-2, E0-5, E0-6 | D242/D247/D202/D224/D237; review findings | M / R-C,R-T,R-S,R-E | Each defect has reproducing failing test/fixture and red-to-green proof; malformed ST/DAP inputs bounded/fail closed; DAP overflow/limit negatives; sanitizer/Miri/32-bit or documented exclusion; C0 negatives; lockstep/RTE pin unchanged or updated if touched | Per-defect revert commits; no data migration; rerun previous green gate | D230:B0-2b |
| B0-3 | D242 centralized numbered limits/path helper + schema-validator baseline in Rust and C with C/Rust parity tests and shared fixtures (consumes E0-10); reusable by loader/CLI/DAP/gateway. Out: no full high-level CLI feature/docs examples (F1-3), no gateway schema (D2-2). | E0-2, E0-5, E0-10 | D242/D247/D229; E0-10 contract | M / R-C,R-T,R-S,R-E | Table/helper unit tests for every numbered limit and canonical path/no-follow/TOCTOU/symlink/reparse/absolute/traversal case; oversized/overflow allocation rejected before allocation; Rust/C parity on shared fixture corpus; fuzz-smoke/property tests on path/schema parsers; sanitizer/32-bit; C0 sabotage path/limit check red | Revert Rust/C helper/contract/fixtures/commit pin together; no runtime state; ledger reverts | D230:B0-3 |
| B0-2c | CLI/sim config input blockers: CLI symlink/path traversal, sim config casts/input validation, existing CLI/project/sim negative handling using B0-3 helpers; regression fixtures and exit-code tests. Out: no expanded user docs/examples (F1-3); no new CLI verbs. | E0-2, E0-5, B0-3 | D242/D247/D31/D66/D237 | M / R-C,R-T,R-S,R-E | Reproducing failing fixtures become green; traversal/symlink/absolute/oversize/bad numeric/invalid YAML/schema reject with stable exit codes before writes/allocations; Rust/C parity where loader-adjacent; C0 negatives; strict gate green | Per-defect revert commits; no user data migration; ledger reverts | D230:B0-2c |

**Phase 0 exit gate:** E0-1..E0-13 gates and C0 negative proofs green (including fail-closed
provenance, doc/context budgets, D239/D242/D241 contracts and verification tooling/coverage
baseline); B0-1/B0-2a/b/c/B0-3 fixes with regression tests and coordinated pins/vendor/lockstep
green; strict `bash scripts/check.sh --strict` and CI-equivalent run green; D230 slice rows
truthful; all reviewer verdicts and maintainer approval recorded. Only then Phase 1 starts.

## 5. Phase 1 — D171 ABI Alignment and Walking Skeleton

### P1-1: D171 minimal settled-ABI alignment

**Owner/Rev:** `M / R-C,R-G,R-E`.
**Files (planned):** `3rdparty/OpenDIADS-RTE/include/opendiads_bc.h`,
`3rdparty/OpenDIADS-RTE/include/opendiads_sync.h` only if D171 requires its settled declaration,
Rust generated binding `crates/opendiads-rte-sys/src/lib.rs`, vendored copy/pin in
`crates/opendiads-rte-sys/vendor/` (exact path per existing gate), `crates/opendiads-bytecode`
constants/layout tests, `crates/opendiads-rte` wrapper layout/ABI tests, contract sections in
`docs/contracts/opendiads-bc-v2.md`, layout assertions/static asserts in RTE C tests.

**Interfaces / scope:** leading `(abi_version, struct_size)` exact-pair validation for
pointer-passed public structs (D157/D176); v2 `odi_vm_ctx` read-only view plus appended
`odi_runtime *` link and exact 32/64-bit layout table (D198/D200); existing error codes and
D202 low-byte projection baseline; D190 control block public fixed layout/accessor declarations;
D192 `odi_runtime_caps` load parameter and D193 minimal bus slot/direction table load parameter
from E0-6; minimal D186/D225 ring record/kind subset from E0-6; no D143-D170 behavior slice, no
unsettled fields guessed (D171). Out: full capability enforcement (C1-10) and bus manifest
validator (C1-6).

**Deps:** E0-2, E0-5, E0-6, E0-7.
**Profile-neutral boundary (D254-D257):** P1-1 lands only settled ABI/context/control-block/
caps/bus/ring/error baseline contract sections; it must not introduce D254-D257 profile/
scheduler/execution-provider semantics and its acceptance must not assume U/P behavior.
**Automated acceptance / evidence:**
- Layout assertions on 32-bit and 64-bit C builds match the contract table; static asserts
  fail compile on mismatch; negative test rejects larger/unknown `(abi_version, struct_size)`
  pairs per compatibility table.
- `pixi run cargo test -p opendiads-rte-sys -p opendiads-bytecode -p opendiads-rte` and
  `pixi run cargo test --workspace > "$RUN_DIR/opendiads-test.txt" 2>&1` (unique temp dir)
  green; bindgen idempotence/goldens unchanged where v1-only; vendored/header hash matches
  lockstep/contract-sync gates; RTE header/layout negative tests run via E0-5 extended harness.
- Negative C tests reject NULL/invalid header and mismatched ABI pair; D192/D193 load-parameter
  layout/size/negative tests pass; C0 sabotage flips a field offset and the layout assertion/
  gate fails red.
- Rollback: revert header/vendor/bindings/tests/contract section together; gitlink pin restored;
  ledger row status reverts to ruled-not-built. Ledger: `D230:P1-1`.

### P1-2: Permanent walking skeleton (W1)

**Owner/Rev:** `M / R-C,R-T,R-E`; security/safety lens `R-S` for input/lifecycle pieces.
**Deps:** P1-1, E0-2, E0-6, E0-7, B0-2a, B0-3.
**Profile-neutral boundary (D254-D257):** W1 is a minimal load/validate/execute/stop path with
no task scheduler, execution profile, execution group, or multi-VM semantics; it must not
claim U/P behavior or accept profile/config fields. It may proceed before P1-3 only under this
profile-neutral boundary; any profile-dependent behavior moves to Phase 2+ after P1-3.

**Goal of W1:** one minimal, permanent, production-habit v2 end-to-end path: typed ST minimal
program -> minimal v2 image (version/header/`image_sum`/needed type+constant rules) -> C89 core
v2 load/validate/error/zeroing with D192 caps + D193 slot/direction parameters -> Rust safe
wrapper -> host/CLI simulator using the same C89 core (D232) -> signal output + minimal D186/
D225 ring subset record + fault/stop path. This is not a throwaway spike and must not expand
into a full scheduler/force/update/security feature.

**Files (planned):** `crates/opendiads-bytecode` v2 header/image encoder and version dispatch;
`crates/opendiads-st` minimal typed lowering for the W1 subset; `crates/opendiads-rte-sys`
regenerated bindings; `crates/opendiads-rte` safe wrapper v2 entry; `crates/opendiads-sim`
C89-core backend path (Rust `Interp` remains test oracle); `crates/opendiads-cli` build/run
path and exit codes; `3rdparty/OpenDIADS-RTE/src/vm.c`, loader, ring minimal hooks; named
fixtures `examples/v2-minimal/project.yaml`, `examples/v2-minimal/src/main.st`, expected output
`tests/fixtures/v2-walking-skeleton/expected-signals.txt`, invalid fixtures under
`tests/fixtures/v2-walking-skeleton/invalid/*`, minimal ring expected fixture; contract
sections from E0-6/P1-1; D230 row and docs/status pointers.

**Out of scope:** full task scheduler/OS threads (C1-13..C1-19), snapshot pool/force overlay/
coordinator (C1-3/4/5), warm update/boot/security/audit (Phase 3), standard FBs/CALL/native
(G1-1), full diagnostics registry/timeline (F1-1), DAP expansion (F1-2), full CLI schemas/docs
examples (F1-3), real hardware, CNC/standards adapters.

**Interfaces:** version dispatch accepts v2 image and rejects unknown/v1-as-v2 per D201 map;
loader validates header/section bounds/`image_sum`/types/limits (B0-3/E0-10) before zeroing
caller storage and arming; D192/D193 parameters are passed/validated; core step/stop returns
stable D202 code projection per E0-6 contract; host reads via published read-only ctx view
only; CLI emits signal array and exit code; minimal ring record uses the D186 layout/D225
baseline kind subset defined in E0-6/P1-1 (F1-1 later extends registry/timeline/loss, never
redefines fields).

**Automated acceptance / evidence (W1 gate):**
- Positive: `pixi run cargo run -p opendiads-cli -- build --project examples/v2-minimal/project.yaml`
  exits 0 and emits a v2 image; `... run --project examples/v2-minimal/project.yaml --passes 2`
  exits 0 and stdout signal output byte-matches `tests/fixtures/v2-walking-skeleton/
  expected-signals.txt`; minimal ring output matches the named fixture fields per the E0-6/P1-1
  D186/D225 subset schema/record_size=32/version=2 baseline.
- Negative/fail-closed: named fixtures under `tests/fixtures/v2-walking-skeleton/invalid/`
  (bad magic, unknown version, v1-as-v2, truncated section, oversized length, bad `image_sum`,
  out-of-range index, bad type/operand, missing/oversized caps/table) each exit nonzero with
  expected canonical error code/CLI exit status and leave caller buffers unarmed/zeroed per
  D234; CLI path-escape/symlink/absolute-path fixtures are rejected through B0-3's shared
  canonical path helper before I/O/writes; huge/overflow lengths rejected before allocation.
- Lifecycle: load/init/reload/reset zeroes caller register/signal/state per D221/D234; fault
  path stops per D94/D119/D210 baseline; no partial arming on failed validation.
- Differential/parity: C89 core output equals Rust `Interp` oracle on W1 positive fixtures;
  C/Rust loader parity check compares error codes/categories on named invalid fixtures.
- Quality tiers (T0-T3): ASan+UBSan C tests via E0-7 exact command; `cargo clippy --workspace
  --all-targets -- -D warnings`; 32-bit compile/layout test; fuzz-smoke/property on loader
  corpus (mutated v2 headers/sections, bounded runs, recorded seeds); hermetic CLI run via
  E0-7 runner; T0/traceability/contract-sync/lockstep gates green; C0 sabotage corrupts/cuts
  the checksum/validation check and observes the named test fail red, restore -> pass.
- Existing v1 goldens remain green; unique-temp redirected `pixi run cargo test --workspace`
  summary and `(cd 3rdparty/OpenDIADS-RTE && bash check.sh)` + E0-5 extended harness green;
  strict `bash scripts/check.sh --strict` green; coverage baseline/critical-path judgement
  recorded; NFR declaration: non-production until G3-1/G3-2.
- Rollback: revert W1 commits (encoder/st/loader/wrapper/sim/cli/fixtures/contract section)
  in reverse order; preserve v1 path/tests and RTE pin; ledger row reverts; no data migration.
- Ledger: `D230:P1-2`.

### P1-3: N0/M0 scheduling contract freeze gate (D254-D257)

**Owner/Rev:** `M / R-C,R-G,R-E`; security/safety lens `R-S` for profile/native-block safety
interfaces.
**Deps:** E0-2, E0-3, E0-6, E0-7, E0-10.
**Files (planned):** `docs/contracts/opendiads-bc-v2.md` (D254-D257 section + error/native/
profile matrix), `docs/contracts/deployment-config-v1.md` (platform/deployment profile schema
owner L/H section), `docs/contracts/project-yaml-v1.md` cross-reference, `docs/architecture.md`
scheduling/profile sections, `docs/plans/v2-runtime/PLAN.md` rev5, planned
`scripts/gate-scheduling-contract.sh` + `tests/gates/fixtures/scheduling-contract/`.
**Scope:** verify/freeze contract-text consistency for D254-D257: U/P profile definitions/
preemption/snapshot/order/tick authority/coordinator/ownership/multi-VM 4a/4b/4c deferred/
native-block metadata+checkpoint/RTA admission/error IDs 0xD0-0xD9/schema owner/D204 manifest
profile fields/profile-by-profile lifecycle-debug-safety-native-block matrix; build docs/
contract consistency gate and C0 negative fixtures (missing profile error ID/matrix row,
4c claim, unbounded U block admitted, parallel schema accepted, implicit profile fallback
accepted). **Out:** no behavior code, no header/bindings/vendored changes, no runtime/port
implementation; exact D171-aligned byte layouts/validators/ledger rows remain owed.
**Automated acceptance / evidence (M0):** contract text frozen rev5; `bash
scripts/gate-scheduling-contract.sh` passes on docs and fails red on each named negative;
existing contract-sync/doc-recon/traceability/i18n/ruling-evidence gates green; C0 negative
outputs recorded; E0-2 ledger row `D230:P1-3` updated; independent reviewer verdict recorded.
**Rollback:** revert contract/plan/architecture/doc edits to previous revision; ledger row
reverts; no runtime/data impact.
**Ledger:** `D230:P1-3`.

**Phase 1 exit gate:** P1-1, P1-2 and P1-3 reviewer approvals recorded; W1 acceptance/evidence
and D230 rows complete; N0/M0 consistency gate + C0 negative fixtures green; coverage/NFR/
threat-model declarations recorded; no open Blocking/High finding; plan/status/docs gates
green; explicit maintainer approval to start slices whose dependency rows are green (slices
with Phase 3 prerequisites wait for them). Note: W1 is not by itself the D231 cleanup trigger;
R1-1 requires the G3-1 steel/Renode same-v2-image gate predicate below.

## 6. Phase 2 — v2 Core Runtime Foundation

Starts after Phase 1 exit; each slice runs when all deps are green. NFR default for every
slice until G3-1/G3-2 evidence: `non-production (D246 profile/evidence owed; unlock G3-1/G3-2)`
unless the slice supplies measured evidence. T4 is declared NA/blocked-release until G3-3;
no silent waiver. Rollback for each slice is coherent revert of its commits/contract/header/
vendor/bindings/test updates with no storage migration; ledger row reverts.

| ID | Scope (in / out) | Deps | Rulings / contract | Owner/Rev | Automated acceptance / evidence | Rollback | Ledger |
|---|---|---|---|---|---|---|---|
| C1-1 | Sync seam field-access table + 32-bit atomics/barriers/short critical sections + memory model/bounded blocking. Out: no snapshots/force/coordinator/scheduler yet. Include Profile U/P execution-provider seam model (U OS one pinned thread per VM/core; P per-task OS thread), shared-state ownership/no-TLS rules. | P1-2, P1-3 | D143/D154/D173/D177/D185/D215/D176 /D254/D255 | M / R-C,R-T,R-E | Contract field-access table normative; atomic load/store/RMW/memory-order tests; bounded-blocking/PI/ceiling tests; multi-writer seam/ring concurrency tests with deterministic harness seeds; ASan+UBSan; C0 sabotage removing barrier/atomic red; coverage critical path U/P provider/seam memory-model tests; 4a/4b ownership/no-TLS negatives; profile-boundary C0 tests. | Revert seam commits/tests; no persisted data | D230:C1-1 |
| C1-2 | Control block public layout/accessors + 64-bit tick + u32 saturating per-task counters + event pending latch/coalescing/boundary consumption. Out: no task scheduler or task_state yet. U/P tick authority/order and control-block/coordinator semantics per D254/D255. | P1-2, P1-3 | D180/D190/D194/D195/D176 /D254/D255 | M / R-C,R-T,R-E | Accessor NULL/header/invalid tests; tick 64-bit wrap/read-copy tests; counter saturating overflow tests; event latch/coalesce/discard/boundary tests; differential/static/ASan; C0 sabotage atomic/tick/counter red U/P tick authority/event ordering/barrier tests; shared-cooperative 4b counter/event races/ownership negatives. | Revert control/counter/event commits/tests; ledger reverts | D230:C1-2 |
| C1-3 | Bounded input-snapshot pool: immutable tick/generation buffers, pin/release, never-overwrite-pinned reuse, coalescing/loss counters. Out: no force overlay/coordinator/host I/O cycle (C1-4/C1-5). Snapshot semantics per profile: U one read-only shared per-tick snapshot D117 vs P per-task release snapshot D152; 4b handoff snapshots. | C1-1, C1-2, P1-3 | D213/D198/D176/D221 /D254/D255 | M / R-C,R-T,R-E | Pool exhaustion/coalescing/pinned-reader/generation tests under deterministic harness; immutability under concurrent writers; ASan+UBSan; C0 sabotage reuse-pinned red; coverage judgement U/P snapshot semantics tests; 4b lease-handoff/barrier/no-TLS and concurrent reader negatives. | Revert snapshot slice commits/tests; no state migration | D230:C1-3 |
| C1-4 | Force observation points/overlay/authoritative views, D217 LTIME force pairs/atomic pair ops, dropped-write accounting (D214/D178/D182/D217). Out: no force manifest parsing or readback (C1-8/C1-6). Force observation at U/P snapshot/tick boundaries and shared cooperative thread ownership. | C1-1, C1-2, P1-3 | D178/D182/D214/D217/D143 /D254/D255 | M / R-C,R-T,R-S,R-E | Force overlay authoritative vs live non-authority tests; dropped write/drop count tests; LTIME pair atomicity/half-pair rejection; concurrent writer/observation tests; ASan/UBSan/differential; C0 sabotage pair/overlay red U/P force observation/authority tests; 4a/4b shared-thread concurrency/no-TLS negatives. | Revert force slice commits/tests; no state migration | D230:C1-4 |
| C1-5 | Host tick-boundary I/O cycle + single tick-boundary coordinator transaction (tick advance, snapshot publish, pending consume, release collect/order/coalesce, counters) + late/coalesced boundary ordering. Out: no stop-join phases (C1-7) or scheduler (C1-13). U/P/4b tick authority, coordinator boundary transaction, shared cooperative lease/barrier/jitter ownership. | C1-1, C1-2, C1-3, C1-4, P1-3 | D153/D174/D216/D225 baseline /D254/D255 | M / R-C,R-T,R-E | Coordinator boundary atomicity/order/rollback tests; late/coalesced/arrival ordering; deterministic barrier/fault-injection; snapshot publish/pin interactions; C/Rust differential; C0 sabotage order/transaction red U/P snapshot publish/order tests; 4b shared-thread handoff/barrier/no-TLS/sibling-isolation/late-coalesced tests. | Revert coordinator/I/O commits/tests; no state migration | D230:C1-5 |
| C1-6 | Bus/device manifest validator + compact slot/direction table + heartbeat/stale rules + bus fault status slots + D193 manifest load integration. Out: no protocol adapters (G2-*) and no safe values/readback (C1-8). | P1-1, C1-2 | D141/D153/D155/D193/D169 baseline | M / R-C,R-T,R-S,R-E | Manifest schema validation/negative tests; slot/direction table layout/limits; heartbeat wrap/stale/first-refresh tests; bus fault hold-last/zero/substitute/status tests; D193/D192 load parameter parity with P1-1; fuzz-smoke manifest parser; C0 sabotage table/status red | Revert manifest/table/driver-test commits; no external state | D230:C1-6 |
| C1-7 | OS-port stop phases/cause arbitration, join deadline/no host fill after join timeout, normal joined stop final readback status capture, bus quiesce ordering. Out: no lifecycle matrix zeroing (C1-8), no hardware supervisor (D1-1). U slice/step-boundary stop timeout vs P thread join timeout; 4a/4b sibling/lease-loss/stall fail-closed matrices. | C1-5, C1-6, P1-3 | D148/D179/D210/D220/D153 /D254/D255 | M / R-C,R-T,R-S,R-E | Stop-initiated/in-flight/stopped phase tests; single-winner atomic cause arbitration tests; join deadline -> D148/D179 no final write/fill; normal stop one final readback status; bus quiesce/in-flight egress tests; fault injection/ASan; C0 sabotage phase/cause red U/P stop/join timeout tests; 4a/4b sibling-VM fault/lease-loss/stall isolation; D240 safety-stop across profiles. | Revert stop/join commits/tests; no state migration | D230:C1-7 |
| C1-8 | Lifecycle state-transition matrix + core-owned zeroing (load/init/reload/reset/stop/fault/timeout) + force reset/retain rules + manifest safe values/readback (D189/D197/D221/D234); consumes the D212 boot/reset-token hook fields settled in P1-1 without implementing the token source. Out: no D212 token source/tests (D2-1) and no warm update (D2-6/7). Profile-by-profile lifecycle/debug/stop/safety matrix cells for U/P/4a/4b. | C1-4, C1-5, C1-7, P1-3 | D169/D189/D197/D221/D234 /D254/D255/D256 | M / R-C,R-T,R-S,R-E | Every lifecycle matrix cell test (load/init/reload/reset/stop/fault/timeout x signals/regs/task state/readback/force/control); invalid load fail-closed/unarmed/no partial zero; force same-cycle reload preserve vs reset clear; safe value/readback trusted timing; 32/64 layout; ASan/UBSan/differential; C0 sabotage each branch red Lifecycle matrix x U/P/4a/4b cells; pause/breakpoint/step/stop/readback/native-block violation/supervisor handoff/profile matrix tests. | Revert lifecycle/safe/readback commits/tests; no data migration | D230:C1-8 |
| C1-9 | Canonical 32-bit v2 error registry/low-byte projection + D222 bit-pattern/representation contract/helpers + D224 strict fail-fast numeric policy/type/conversion validation + instruction/constant code bounds L1 checks. Out: no REAL/TIME-LTIME complete ops (C1-11) and no TLV (C1-12). Profile/config/native-block canonical error IDs 0xD0-0xD9 low-byte zone from N0 contract. | P1-2, P1-3 | D158/D159/D187/D202/D222/D224 /D254/D257 | M / R-C,R-T,R-E | Error identity/projection/lookup tests; bit-pattern/sign-extension/INT_MIN/64-bit boundary vectors; DIV0/REAL_RANGE fail-fast tests; type/conversion/force/safe/readback validation negatives; code-size/overflow negatives; C/Rust parity; ASan/UBSan/32-bit; C0 negatives Error registry/projection tests for PROFILE_MISSING/UNSUPPORTED/MISMATCH/CONFIG_INVALID/WARM_UPDATE and NATIVE_BLOCK errors; no v1/v2 collision. | Revert error/numeric slice commits/contract/tests; no persistence | D230:C1-9 |
| C1-10 | Public `odi_runtime_caps` structures + capacity enforcement/measured RAM budget/deployment checks + structural limits (task/program/variable/constant/ring/slot caps) + RAM budget rejections. Out: no scheduler/allocator beyond caps enforcement (C1-13); no target profile measurements (G3-1). Execution thread/instance/group caps, profile config caps and per-VM/core RAM/ownership budgets. | P1-1, C1-9, P1-3 | D163/D176/D192/D198/D234 /D254/D255/D257 | M / R-C,R-T,R-E | Caps exact-pair/layout/overflow/mismatch tests; over-capacity image/table rejection; RAM budget table validation and deployment check negatives; C/Rust loader parity; 32/64 layout; fuzz-smoke caps parser; C0 sabotage cap check red Profile/thread/execution-group cap and RAM budget negatives; D242 config limits/path/overflow; per-VM/core ownership tests. | Revert caps slice commits/contract/header/tests; no state migration | D230:C1-10 |
| C1-11 | REAL binary32 soft-float reference semantics/typed opcodes + TIME u32 ms/LTIME u64 ns semantics/pair access + constant table/LOADK/wide literals + `image_sum`/constant-table rules. Out: no full opcode family beyond ruled sections (G1-2); no TLV (C1-12). | C1-9 | D160/D161/D162/D175/D181/D182/D183/D184/D202/D224 | M / R-C,R-T,R-E | NaN/Inf/round-to-nearest-even/qNaN/conversion vectors; REAL_RANGE fail-fast/overflow negatives; TIME/LTIME wraparound/literal range/timer compare helpers; constant table bounds/index/LOADK/wide literal vectors; C/Rust differential; sanitizer/32-bit/fuzz-smoke; C0 negatives | Revert slice commits/contract/header/vendor/tests; no persistence | D230:C1-11 |
| C1-12 | Strict TLV extensions/type codes/vendor registry/ordered extension validation + duplicate/unknown/truncated rejection. Out: no new standard types beyond contract; no external registry service. | C1-9 | D164/D188/D176/D184 | M / R-C,R-T,R-E | TLV roundtrip/ordering/ids/vendor tests; unknown/undeclared/duplicate/oversized/truncated negative fixtures; fuzz-smoke/property on TLV parser (no panic/OOM, bounded resources); C/Rust parity; ASan/UBSan/32-bit; C0 sabotage red | Revert TLV slice commits/tests; no persistence | D230:C1-12 |
| C1-13 | N1/M1 logical scheduler/task-table model (Profile U semantics): `src/task.c`, task table validation, cyclic/event ready rules, priority/rotation/equal-priority cyclic table order, instruction-count bound/quantum/step-boundary preemption, timeout/fault/stop, event coalescing, one tick authority per logical VM/core; profile-neutral hooks for P adapters; core-id nonzero rejected until D166. Out: no P per-task OS-thread tests (C1-19), no multi-core activation (C1-18), no multi-VM composition (C1-17), no task_state publication (C1-14). | C1-1, C1-2, C1-5, P1-3 | D76-D116/D121/D122/D132/D147/D254/D256/D80 | M / R-C,R-T,R-S,R-E | Task table validation/limits/negative tests; priority/rotation/step-boundary preempt/quantum/stuck/late/event coalescing/cyclic order tests; instruction-bound exact-boundary + fault stop; U deterministic trace; profile error/fallback rejection 0xD0-0xD9; ASan+UBSan+deterministic barrier/seed; C0 sabotage scheduler/bound red | Revert task/scheduler slice commits/tests; no persisted state | D230:C1-13 |
| C1-14 | N1/M1 caller/host-owned `odi_task_state` + progress/publication/stuck/starved authority + release-report/counter integration + scheduler/coordinator task-state ordering for Profile U/P and shared 4b tick authority (D218/D216/D194/D195). Out: no debug DAP surface (F1-2), no multi-core/multi-VM runtime (C1-17/C1-18). | C1-13, C1-2, C1-5, P1-3 | D176/D194/D195/D218/D216/D221/D254/D255 | M / R-C,R-T,R-S,R-E | task_state layout/version/validation tests; STUCK/STARVED/progress/publication/ack authority tests U/P; native-block/paused/unscheduled not false-stuck; 4b shared-thread ownership/no-TLS; concurrent writer/publication/differential/ASan/fault injection; C0 sabotage state/progress red | Revert task-state slice commits/contract/header/tests; no state migration | D230:C1-14 |
| C1-15 | N2/M2a bare-metal Profile U port: one CPU context per core, timer/SysTick ISR tick/release/preempt flags, step-boundary task-context switch, native-block admission/checkpoint violation stop/supervisor handoff, on-target RTA/WCET measurement hooks. Out: no OS threads (C1-16/C1-19), no multi-core activation (C1-18), no multi-VM host composition (C1-17). | C1-13, C1-14, C1-8, P1-3 | D93/D103/D135/D146/D147/D152/D172/D254/D256/D196/D203/D245 | M / R-C,R-T,R-S,R-E | Bare-metal single-VM multi-task deterministic run; step-boundary preempt/cyclic order/tick/event tests; timer ISR/switch latency measurements; native-block metadata/checkpoint/bound violation fail-closed tests; core0/loader negatives; ASan+UBSan/32-bit/deterministic harness; C0 sabotage switch/bound red | Revert port/tests; no persisted data | D230:C1-15 |
| C1-16 | N3/M2b unified OS Profile U port: one pinned OS thread per VM/core (not per task), port timer/seam tick/release/preempt requests, host service threads for blocking I/O, stop/join/fault propagation, RT Linux/RTOS or simulator seam/clock support. Out: no P per-task threads (C1-19); deferred unlock per D254/D255 if RT OS/simulator seam not available; no multi-core (C1-18). | C1-15, P1-3 | D135/D146/D172/D254/D255/D143/D173/D215/D148/D179/D210 | M / R-C,R-T,R-S,R-E | Same image matches bare-metal trace on OS port; one-owner thread/VM-core/no-TLS; tick/seam release/preempt latency/jitter tests; stop/join/fault propagation; profile mismatch/fallback errors; C0 sabotage provider/fallback red; ledger marks deferred with unlock if target absent | Revert port/tests; no state migration | D230:C1-16 |
| C1-17 | N4/M3 Profile U multi-VM host composition 4a (dedicated pinned OS thread per VM/core) and 4b (shared cooperative thread time-slicing VMs): execution groups/VM instances config from deployment-config-v1, ownership assertions, barrier/lease handoff, jitter/RTA accounting, no VM/port mutable state in TLS, shared-signal explicit D140/D154/D213 handoff, stop/reload quiescent move only; 4c worker-pool explicitly deferred (D255 unlock). Out: no 4c worker pool; no hot VM migration; no multi-core activation (C1-18). | C1-13, C1-15, C1-14, P1-3 | D254/D255/D193/D140/D154/D213/D196/D203/D94/D210/D240/D242/D257 | M / R-C,R-T,R-S,R-E | Mixed 4a/4b deployment tests; one-owner/lease-barrier handoff; concurrent same-VM rejection; no-TLS/cross-VM state leak negatives; shared-signal handoff tests; sibling-VM fault/stop isolation; jitter/RTA accounting; config schema validation negatives; C0 sabotage ownership/TLS/handoff red | Revert slice commits/tests; no state migration | D230:C1-17 |
| C1-18 | N5/M4 multi-core VM (D166 future activation only): per-core scheduler/executor, per-core coordinator/tick/rings/counters, core-id binding/no migration, cross-core signal protection/handoff, stop/fault coordination; loader rejects nonzero core-id until explicit D166 activation + real multi-core target/port. Out: activation requires separate D166 ruling; deferred until real multi-core target/port; no implicit multi-core claim. | C1-13, C1-15, C1-17, P1-3 | D82/D77/D78/D79/D144/D149/D151/D166/D213/D254 | M / R-C,R-T,R-S,R-E | Deferred register: unlocked by real multi-core target/port + explicit D166 activation ruling; when active: per-core scheduler/coordinator/tick tests, no-migration/core-id validation, cross-core race/illegal-write negatives, multi-core RTA evidence; until then core-id nonzero rejection tests remain; no active claim/ledger | Revert slice commits/tests; hardware recovery if target used | D230:C1-18 |
| C1-19 | N6/M5 Profile P preemptive-OS profile preserving D135: one fixed pinned OS thread per IEC task, per-task ctx/register block, OS priority mapping D146/D172, OS scheduling-point preemption, per-task release snapshot D152, equal-priority port-declared turn or load reject D172, per-task timers/dispatchers, thread join/stop timeout D148/D179, native-block OS preemption/priority policy D135 item10/blocking OS semantics. Out: no Profile U semantics (C1-13/C1-15/C1-16), no multi-core activation; no silent P/U fallback. | C1-13, C1-14, C1-8, P1-3 | D103/D135/D146/D147/D152/D172/D148/D179/D254/D256/D245 | M / R-C,R-T,R-S,R-E | P-profile matrix: priority preempt at OS scheduling points, per-task snapshot, equal-priority turn/load-reject, blocking native with OS preemption/watchdog/stop timeout, thread join/stop timeout/D179 no final write, misdeclared/unsupported profile rejection/no fallback; ASan+UBSan/32-bit/deterministic; C0 sabotage P semantics/profile red | Revert port/tests; no state migration | D230:C1-19 |

**Phase 2 exit gate:** C1-1..C1-19 accepted with T0-T3 evidence (coverage judged, NFR
non-production declaration recorded); scheduler/task-table/task-state/STUCK tests green for
Profile U/P/4a/4b boundaries; C1-16/C1-18 deferred-unlock status recorded without false active
claims; 4c worker pool not claimed; native-block admission/profile/error tests green;
concurrency/ASan+UBSan/differential/fuzz-smoke/32-bit/parity green; no open Blocking/High
finding; phase exit/ledger/status updated; reviewer verdicts recorded.

## 7. Phase 3 — Safety, Update, Boot, Security and Audit

NFR default: non-production until G3-1/G3-2 measured evidence; D1-1 mock/software evidence is
non-production and does not establish hardware-qualified independence. Production real-output
claims require G3-2 target/HIL supervisor fault-injection evidence and D2-5 production key
storage evidence (or an explicit ruling with unlock). Rollback for each slice: revert its
commits/config/schema/test-key material as stated; never leave production key/floor/audit
mutation behind; ledger row reverts.

| ID | Scope (in / out) | Deps | Rulings / contract | Owner/Rev | Automated acceptance / evidence | Rollback | Ledger |
|---|---|---|---|---|---|---|---|
| D1-1 | Independent safety supervisor acceptance contract implementation on port/mock layer: heartbeat/timeout/response budget, safe-output truth table, startup/periodic self-tests (watchdog reset-source/windowed WDT), fault-injection harness; supervisor stays active/enforcing through updates/OTA; re-enable only after trial health confirmation/authorized recovery; **fail-closed refusal** when port lacks a qualifying supervisor or self-test fails; explicitly non-production mock evidence label. Out: no safety certification claim; real-output production qualification requires G3-2 target/HIL evidence. U/P native-block violation/checkpoint-miss stop-supervisor handoff; 4a/4b shared-thread lease-loss/stall/sibling-VM isolation; P blocking native watchdog. | C1-7, C1-8, E0-7, P1-3 | D211/D245/D240/D238/D247 /D254/D255/D256 | M / R-S,R-C,R-E | Fault-injection tests for missing heartbeat/timeout/stuck/fault/clock loss/CPU/power-domain loss/native-block hang -> safe-output truth table; startup/periodic self-test pass/fail; port-without-supervisor or failing-self-test refuses real outputs (no unsafe output command) tests; update/OTA supervisor active + failure -> safe state; re-enable requires health+authorization; mock evidence tagged non-production; deterministic fault harness; C0 sabotage disable/weaken supervisor red U/P native-block admission violation/checkpoint-miss fail-closed supervisor tests; 4a/4b lease-loss/stall/sibling isolation fault-injection; P blocking native watchdog/stop tests. | Revert slice commits/mock harness/config; no production hardware state; ledger reverts; production claim remains blocked until G3-2 | D230:D1-1 |
| D2-1 | Signed boot/deployment manifest trust chain, boot container verification, anti-rollback security-version floor with trial-window rollback/health confirmation, dual-slot fallback/stopped-safe failure, protected boot token/epoch/reset-cause fencing (D212 sole owner), simulation-mode profile rejection for production claims. Out: no production key provisioning (D2-5) and no hardware root-of-trust claim without G3-2. D257 profile fields: signed D204 manifest carries per-VM profile U/P + config/image binding; port capability/image/build-registry validation; profile-neutral image; 0xD0-0xD4 fail-closed/no fallback. | E0-9, P1-1, C1-8, D1-1, P1-3 | D167/D204/D205/D212/D239/D228 /D254/D257 | M / R-S,R-C,R-E | Signature/hash/version/manifest binding tests; tamper/unsigned/weak-key-profile rejection; anti-rollback old-image rejection and trial health advance tests; rollback only previous known-good in trial; dual-slot fallback/stopped-safe failure; ambiguous reset cause unknown; boot token epoch changes on reset/persists only explicit same-cycle reload; D212 fencing tests; simulation-mode marker/production rejection; fault injection/C0 sabotage Manifest/config profile required/match/mismatch/capability/config-invalid negatives (0xD0-0xD4); port capability/image/build-registry validation; profile-neutral image/no implicit fallback; schema/D204 binding tests. | Revert manifest/boot/test commits; do not advance production floor during tests; test keys only; ledger reverts | D230:D2-1 |
| D2-2 | Host/L5 security gateway + key/session/authn/replay/freshness/binding/expiry/rotation/revocation/zeroization implementation per E0-9 contract; constant-time secret comparison, algorithm/key-strength/capability profiles, maintained crypto library inventory/no-homegrown-crypto, simulation-mode marker/production rejection for software-only keys, secret/token absence in dumps/MCU snapshots/logs/ring/exports; fail-closed privileged operations. Out: no core crypto/security logic; production key storage backend in D2-5; durable audit in D2-3. | E0-9, P1-1 | D191/D239/D238/D241/D242/D247 | M / R-S,R-C,R-E | Negative tests missing/wrong/replayed/expired/unbound tokens; rotation/revocation/zeroization tests; constant-time comparison vectors/checks; algorithm/key strength/capability profile validation; maintained-library/crypto inventory check; production software-key rejection + simulation marker test; dump/snapshot/ring/log/export secret scans; gateway malformed input/limits fuzz-smoke/property; C0 sabotage auth/replay/constant-time/profile checks red | Revert commits/config/schema; rotate test-only keys; no production secret material; ledger reverts | D230:D2-2 |
| D2-3 | Privileged audit synchronous durable append-only tamper-evident fail-closed channel + audit failure alarm/reconciliation record + audit/diagnostic separation (D207) + identity/timeline fields; fail-closed for restart/mutation/remote stop; audit excludes secrets/restricted data. Out: no diagnostic ring as audit evidence; no D2-7 update-specific write-ahead flow beyond shared backend API. | D2-2, C1-2 | D191/D206/D207/D225/D239/D241/D240 | M / R-S,R-C,R-E | Allowed/denied privileged operation audit records; durable write-ahead/fsync/disk-full/retention failure fail-closed tests; tamper-evidence/checkpoint verification; audit failure alarm/reconciliation record tests; secrets/restricted exclusion; crash/recovery partial-record tests; safety-stop bypass audit failure per D2-4; C0 sabotage drop-audit/fake-success red | Revert audit channel/config/tests; no production audit deletion; ledger reverts | D230:D2-3 |
| D2-4 | D240 safety-stop priority and operation matrix: local physical/safety input/stop-only local surface, D211 supervisor, D148/D179 timeout stop always enter D210 stop/drive safe outputs bypassing gateway auth + fail-closed audit availability; local stop-only surface capability denial for mutate/force/load/restart/config/update; unauthenticated/anonymous/remote stop rejected as privileged authenticated/audited operation; safety stop cancels in-flight force/boot switch/update staging/commit consistently; audit failure recorded/alarmed/reconciled never forged. Out: no new auth algorithm; no hardware supervisor implementation beyond D1-1. Safety-stop/local-stop/remote-stop/cancel rules across Profile U/P and 4a/4b sibling/lease-loss isolation. | D2-2, D2-3, C1-7, P1-3 | D191/D207/D210/D240/D148/D179/D245 /D254/D255 | M / R-S,R-C,R-E | Safety stop succeeds with gateway auth/audit outage and drives safe outputs tests; remote/anonymous stop rejected without auth/audit; local stop-only surface denies all privileged mutations tests; stop cancels pending force/boot/update staging/commit consistency tests (with D2-6/D2-7 interface); audit failure alarm/reconciliation record tests; C0 sabotage bypass/auth-remote-stop/cancel checks red D240 safety-stop bypasses auth/audit under U and P; 4a/4b sibling/lease-loss safety-stop isolation; stop cancels pending update/profile group operations consistently. | Revert policy/gateway/tests; no production state change; ledger reverts | D230:D2-4 |
| D2-5 | Production key provisioning/protected-storage backend + enrollment/injection/CSPRNG/rotation/revocation/zeroization + explicit simulation-mode marker/production rejection + key separation for boot/signing/session/audit/export keys; hardware/profile declarations and fallback rules; **D252 gate**: named human backup/key-custody deputy + recorded dual-control approval/recovery procedure before any production key issuance/custody. Out: no production key issuance without D252 dual-control record and separate maintainer approval/signing ceremony; no certification claim. | E0-9, D2-2 | D239/D204/D228/D238/D247/D252 | M / R-S,R-C,R-E | Protected-storage abstraction/test backend and production-profile validation tests; CSPRNG/purpose separation/key strength/enrollment/rotation/revocation/zeroization tests; software-only production rejection/simulation marker tests; hardware/profile declaration checks; backup/restore/key-loss fail-closed tests; D252 named human backup/key-custody deputy + dual-control approval/recovery recorded in plan/ledger/approval record; C0 sabotage weak/missing marker or storage rejection red | Revert backend/config/tests; destroy/rotate test keys; no production key material retained; ledger reverts | D230:D2-5 |
| D2-6 | Warm-update prepare/layout compatibility/role preservation/preallocated resources/peak RAM budget/image epoch validation: prepare validates new image/signature/version/caps2/manifest roles, compatibility/layout/role rules, preservation declarations, preallocation/peak RAM, staging image epoch, pre-commit abort. Out: no commit/fencing/write-ahead/rollback (D2-7); no incompatible-layout warm update (fallback stop+full reload). D257/D254 warm-update profile rule: preserve same VM profile or require stop+full reload/ruled transition; incompatible profile/owner change rejects 0xD4; 4a/4b ownership preserved. | C1-3, C1-4, C1-5, C1-7, C1-8, D1-1, D2-1, D2-2, D2-3, D2-4, P1-3 | D165/D199/D208/D209/D221/D245 /D254/D255/D257 | M / R-S,R-C,R-T,R-E | Compatible/incompatible layout/role matrix tests; preservation rules D209 tests; preallocation/peak RAM rejection; staging validate/signature/caps/manifest negatives; pre-commit abort keeps old state; quiesce failure/timeout -> D148/D179/D211 stop-safe/no mixed state; D2-4 stop cancels prepare/staging; fault-injection/negative/C0 sabotage role/compat/epoch red Profile change/mismatch/owner-change warm-update negatives (0xD4); same-profile preserve vs stop+full reload/ruled transition tests; 4a/4b group ownership tests. | Revert prepare slice commits; rollback staged test images only; production floor untouched; ledger reverts | D230:D2-6 |
| D2-7 | Warm-update commit/abort: single-use prepared capability/fencing/revalidation, durable write-ahead audit intent/result, tick-boundary coordinator commit, force/signal/control preservation, task/program/module internal reset, D213 generation bump, epoch change, post-swap fault stop-safe/no mixed state, rollback semantics. Out: no mixed-version running; no auto-ping-pong rollback. Profile change incompatible with warm commit rejects 0xD4 and requires stop+full reload; D254/D255/D257 profile/group fencing. | D2-6, D2-3, D2-4, D1-1, P1-3 | D199/D206/D207/D208/D209/D210/D216/D221/D245 /D254/D255/D257 | M / R-S,R-C,R-T,R-E | Single-use capability/fencing/audit-before-after tests; commit boundary atomicity/ordering; post-commit fault -> D94 stop/no automated rollback; rollback/epoch tests; preservation/reset tests; D2-4 safety stop cancels pending commit/staging/force; crash/restart/recovery tests; tick-boundary coordinator + task commit tests; C0 sabotage capability/reuse/audit/atomicity red Profile-change commit/abort negatives (0xD4); profile/group ownership fencing and no mixed U/P state tests. | Revert commit slice commits; restore test images; no production floor advance; ledger reverts | D230:D2-7 |
| D2-8 | D241 privacy/data classification/redaction/retention/rotation/deletion/ACL/resource exhaustion + secure-by-default endpoints implementation: shared scrubber across ring/log/CSV/JSON/MCAP/DAP/metric exports; optional listeners default off/loopback-only, non-loopback requires explicit config+auth+TLS/mTLS(D239)+limits, explicit non-production insecure override marker (never default), diagnostic disk/memory exhaustion bounds. Out: no new diagnostic ring format (F1-1 consumes scrubber); no core crypto. | E0-11, D2-2 | D241/D238/D239/D242/D247 | M / R-S,R-C,R-E | Shared scrubber fixtures across all export types (tokens/keys/PII absent); retention/rotation/deletion/ACL enforcement tests; resource exhaustion/disk-full bounds tests; endpoint default-off/loopback and non-loopback rejection without auth+TLS/mTLS/limits; explicit non-production override marker required/rejected as default; fuzz-smoke endpoint/config parsers; C0 sabotage scrubber/endpoint policy red | Revert privacy/endpoint commits/config; no audit/log deletion in production; rotate test keys; ledger reverts | D230:D2-8 |

**Phase 3 exit gate:** D1-1/D2-1..D2-8 accepted; threat model reviewed/updated for all new
trust boundaries; security/safety fault-injection and negative suites green; supervisor/OTA,
update prepare/commit/rollback/safety-stop-cancel evidence complete; audit failure/safety-stop
bypass tests green; D2-5 key storage/simulation-mode evidence green; D254-D257 profile/
native-block/schema/manifest/warm-update/safety-stop evidence across U/P/4a/4b green;
production real-output claim explicitly either covered by G3-2 target/HIL evidence or recorded
as non-production deferred with unlock; no open Blocking/High finding per section 11;
reviewer/security verdicts and maintainer approval recorded.

## 8. Phase 4 — Observability, Debug and Host Surface

| ID | Scope (in / out) | Deps | Rulings / contract | Owner/Rev | Automated acceptance / evidence | Rollback | Ledger |
|---|---|---|---|---|---|---|---|
| F1-1 | Full diagnostic ring v2 record/descriptor/kind-domain-status-payload registry + timeline/epoch markers + host tick-to-monotonic/wall mapping metadata + layered loss/drop counters/APIs/snapshot/export; shared D2-8 scrubber/redaction; resource limits. Out: no privileged audit in ring; no core wall clock. | C1-3, C1-4, C1-5, D2-3, D2-8 | D186/D207/D225/D241/D176/D218/D221 | M / R-C,R-T,R-S,R-E | Registry/unknown-kind passthrough/record-size/version/layout tests; overwrite/truncation/seq-gap/loss accounting; timeline/epoch correlation across reset/reload/warm/rollback; clock-mapping flags; scrubber/no secrets PII export tests; ring concurrency/determinism/ASan/differential/fuzz-smoke; retention/resource exhaustion; C0 sabotage loss/record/scrubber red | Revert ring/observability slice commits/contract/tests; no external log deletion; ledger reverts | D230:F1-1 |
| F1-2 | Debug access model: running online views/snapshots with tick/generation/state/source/stale/force-overlaid tags; PAUSED/STOPPED authoritative snapshots via public debug API; API-only mutation through D2-2 gateway/D2-3 audit/D2-4 safety policy; raw ctx/live offsets authoritative only suspended/stopped; DAP adapter alignment, overflow/limits/fuzz-smoke/property/privacy. Out: no direct raw core writes from panel/DAP. Debug/pause/step/snapshot semantics per Profile U (step boundaries) vs P (OS per-task threads) and 4a/4b ownership fencing. | C1-13, C1-14, D2-2, D2-3, D2-4, D2-8, P1-3 | D191/D198/D207/D214/D219/D224/D201/D202/D240/D241 /D254/D255 | M / R-C,R-T,R-S,R-E | Running view consistency/refresh/stale/force-overlay tests; paused/stopped authoritative snapshot tests; mutation denied without gateway/audit/leakage; raw ctx cannot mutate/freeze; breakpoint/step/pause semantics; DAP protocol negative/overflow/fuzz-smoke/property tests; privacy/scrubber tests; C0 sabotage raw-write/audit/privacy red Profile U/P pause/breakpoint/step/snapshot/API-only mutation tests; 4b ownership fencing/no cross-VM mutation tests; D219/D207 audit. | Revert debug slice commits/API/tests; no state migration; ledger reverts | D230:F1-2 |
| F1-3 | CLI/project/sim schema/config input boundaries using B0-3 helpers: allowlist schemas, checked numeric conversions, canonical path confinement, symlink/TOCTOU rejection, numbered resource limits, exit-code/error surfaces; runnable CLI/sim/DAP/diag examples and fresh-clone quickstart smoke per D250. Out: no central limits/path helper redefinition (owned B0-3/E0-10); no new CLI feature beyond validated existing surfaces. Deployment-config-v1 schema/profile validation path and CLI/config negative handling per D257/D242. | P1-2, B0-2c, B0-3, F1-1, P1-3 | D242/D250/D31/D66/D247/D241 /D257/D242/D254 | M / R-C,R-T,R-S,R-E | Named negative fixture suite for traversal/absolute/symlink/reparse/TOCTOU/oversized/invalid YAML/schema/numbers/limits/huge config rejecting with stable exit codes before writes/allocations; Rust/C parity; fuzz-smoke/property on config/YAML/CLI parsers; sanitizer/hermetic runner; CLI examples execute in CI with asserted output; quickstart smoke; C0 sabotage path/limit/schema red Deployment/platform config schema allowlist/path/limits/profile errors 0xD0-0xD4 tests; CLI examples profile-neutral/schema-validated; fuzz-smoke config parsers. | Revert CLI slice commits/fixtures/CI examples; no user data migration; ledger reverts | D230:F1-3 |

**Phase 4 exit gate:** F1-1..F1-3 accepted; threat model reviewed/updated for export/endpoint/
DAP/CLI trust surfaces; diagnostic/export redaction/loss/resource tests green; debug API/
snapshot/mutation boundary tests green under U/P/4a/4b profile matrix; deployment-config-v1
schema/profile validation negative/fuzz tests green; input negative/fuzz-smoke/property/
C-Rust parity green; examples CI-tested; coverage/NFR declarations recorded; reviewer
approvals recorded.

## 9. Phase 5 — Feature Expansion, Standards and Targets

| ID | Scope (in / out) | Deps | Rulings / contract | Owner/Rev | Automated acceptance / evidence | Rollback | Ledger |
|---|---|---|---|---|---|---|---|
| G1-1 | Standard IEC FBs (SR/RS/TRIG/CTU/CTD/CTUD/TP/TON/TOF + timer/counter/edge state/opcodes), bounded image-local non-recursive CALL/RET caller-owned frames, native-block versioned C ABI/build registry/admission bounds with D256 trusted bounded/non-blocking/cooperative-checkpoint metadata validated against image/build registry and included in D196/D203 RTA; violations fail closed via stop/supervisor 0xD5-0xD9; P uses D135 item10 OS preemption/priority; unbounded/non-checkpointed only explicit P or declared non-hard-RT+outer-watchdog dependency. Out: no unbounded recursion/hard-RT claim; no host/L5 61499 object tables. | C1-10, C1-11, C1-13, C1-19, P1-3 | D106/D114/D176/D192/D196/D203/D223/D245/D256/D254 | M / R-C,R-T,R-S,R-E | FB state/edge/timer vector tests; CALL/RET depth/bounds/negative/recursion rejection/state preservation; native metadata/declaration/checkpoint ABI validation, missing/invalid/exceeded/missed failures 0xD5-0xD9, unbounded U rejection, P policy/non-hard-RT outer-watchdog truthfulness; RTA inclusion; C/Rust differential; sanitizer/32-bit/fuzz-smoke parsers; C0 sabotage reset/bound/admission red | Revert slice commits/contract/header/tests; no state migration; ledger reverts | D230:G1-1 |
| G1-2 | Complete v2 typed operations/opcode/type/encoding conformance beyond W1/C1 sections: all ruled opcode families/encodings, constant/table/layout sections, typed validation/error paths; no v3/multi-core. Out: no new unsettled opcodes/types. | C1-9, C1-11, C1-12 | D156-D164/D175/D181-D188/D201/D202/D222/D224 | M / R-C,R-T,R-E | Per-opcode/type golden/boundary vectors; loader/table/capacity negatives; TLV/type parser fuzz-smoke/property; C/Rust exact differential; sanitizer/32-bit/static; C0 negatives | Revert slice commits/contract/header/vendor/bindings/tests; no persistence; ledger reverts | D230:G1-2 |
| G2-1 | Layered L1 standards/interop profiles: IEC 61131-3/PLCopen XML/CNC explicit subset profiles, compiler lowering/validation/interop tests; explicit supported/unsupported matrix; no conformance claim. Out: no unlisted IEC/CNC features; CNC P3 only within approved profile scope. | P1-2, G1-2 | D42/D105/D244/D229/D247 | M / R-C,R-T,R-E | Profile matrix supported/unsupported; compile/run/interop golden fixtures per profile; unsupported/rejected feature negatives; fuzz-smoke/property/sanitizer/32-bit on new parser/lowering paths; cross-frontend differential where applicable; no-conformance-wording scan; threat-model update if new external input surface; C0 negatives | Revert profile/compiler/test commits; no data migration; ledger reverts | D230:G2-1 |
| G2-2 | Host/L5 adapter framework: manifest/slot/direction integration/security/limits/backpressure/stale-fault/queue handling and one-profile-at-a-time protocol adapter interface (uses C1-6, D2-2, D2-8, E0-10). Out: no protocol-specific implementation beyond framework; no core protocol logic; per-profile slices G2-3*. | C1-6, D2-2, D2-8 | D43/D44/D193/D244/D239/D241/D247 | M / R-C,R-T,R-S,R-E | Framework manifest/slot/limits/auth/TLS/backpressure/stale-fault/queue tests; malformed adapter messages fuzz-smoke/property; no secrets/PII leak tests; interop mock fixtures; threat-model review for host interfaces; C0 negatives | Revert framework commits/contract/tests; no external service state; ledger reverts | D230:G2-2 |
| G2-3a | Modbus profile on G2-2 framework (register mapping/profile limits/security/error/interop tests). Out: no non-approved Modbus features; no core protocol logic. | G2-2 | D43/D193/D244/D239/D241/D247 | M / R-C,R-T,R-S,R-E | Profile subset/interop/negative tests; malformed input fuzz-smoke/property; security/auth/TLS/limits as applicable; no secrets/PII; threat-model review; C0 negatives | Revert profile commits/tests; no external state; ledger reverts | D230:G2-3a |
| G2-3b | OPC UA profile on G2-2 framework (subset profile/security/TLS/limits/interop tests). Out: no unlisted OPC UA services; no conformance claim. | G2-2 | D244/D239/D241/D247/D43 | M / R-C,R-T,R-S,R-E | Profile subset/interop/negative tests; malformed message fuzz-smoke/property; security/TLS/auth/limits tests; privacy/scrubber tests; no conformance wording; threat-model review; C0 negatives | Revert profile commits/tests; no external state; ledger reverts | D230:G2-3b |
| G2-3c | Fieldbus profile (EtherCAT/other approved) on G2-2 framework (profile limits/status/stale/security/interop tests). Out: no core runtime protocol; no unapproved profile features. | G2-2 | D244/D193/D239/D241/D247 | M / R-C,R-T,R-S,R-E | Profile subset/interop/negative tests; malformed frame fuzz-smoke/property; security/limits/status/stale tests; threat-model review; C0 negatives | Revert profile commits/tests; no external state; ledger reverts | D230:G2-3c |
| G2-4 | 61499 host/L5 routing/object tables + L1 compiled ECC execution integration; event routing to D194 latches; explicit trigger/unlock if P3 scope not approved. Out: no core ECC engine. | G2-1, G2-2, C1-2 | D21/D25/D223/D244/D247 | M / R-C,R-T,R-E | 61499 object-table/routing/profile tests; ECC compiled subset conformance/interop fixtures; malformed table/event negatives; fuzz-smoke/property parsers; threat-model update; C0 negatives; ledger marks deferred with unlock if trigger unmet | Revert slice commits/profile/tests; ledger reverts/deferred | D230:G2-4 |
| G3-1 | Steel/Renode first-class gate leg + per-target NFR profile tables/evidence/admission checks (stack headroom/guards, CPU ceiling <=80% + D203 margin, boot/update latency, storage wear/endurance, availability/recovery; simulator/host measurements reference-only). Out: no formal WCET/certification; no real-hardware claim beyond provisioned target/Renode evidence. Include U/P/4a/4b six-scenario RTA/jitter/steel target measurement evidence (N7/M6 mapping). | P1-2, C1-13, D1-1, P1-3 | D128/D170/D203/D232/D233/D246/D247 /D254/D255/D256/D257 | M / R-C,R-T,R-S,R-E | `[planned: E0-3/G3-1] bash scripts/gate-steel.sh` runs x86 and Renode same v2 image/same passes, fails mismatch/visible skip; target profile schema/evidence validation/admission gate negative tests; measurement runs >=100 iterations/longest pass per D196/D203 where applicable; stack watermark/guard overflow tests; boot/update/storage/availability tests; C0 sabotage gate/compare red U/P/multi-VM 4a/4b six-scenario same-image steel/Renode gate and jitter/RTA measurements; profile mismatch/profile config targets rejected; C0 sabotage gate/compare red. | Revert gate/profile/target scripts; no hardware state retention; ledger reverts | D230:G3-1 |
| G3-2 | Target/HIL/real hardware ports + supervisor fault-injection on target + hardware root-of-trust/protected-storage evidence; real-output production claim evidence. Out: no certification claim; may be parallel/deferred only for non-production slices, mandatory before any production real-output/release claim. Profile U/P/4a/4b target/HIL supervisor fault-injection and native-block admission evidence. | G3-1, D1-1, D2-5, P1-3 | D167/D211/D239/D245/D246/D247/D238 /D254/D255/D256 | M / R-S,R-T,R-E | HIL/Renode/target supervisor fault-injection truth-table evidence (missing heartbeat/clock/power/CPU/native-block); hardware root/protected-storage/key-storage tests; target measurement/NFR evidence; platform matrix evidence; failures block production/release claim; ledger status deferred with unlock only if no production claim; C0 negatives Target/HIL profile U/P/4a/4b supervisor fault-injection truth-table and native-block bound/checkpoint evidence; failures block production/release claim. | Revert target configs/slice commits; hardware recovery procedure; ledger reverts/deferred | D230:G3-2 |
| G3-3 | Nightly/heavy verification campaigns: long fuzz/property, `cargo-mutants`/sabotage, expanded OS/compiler/platform matrix, soak/NFR measurement runs, coverage baseline/ratchet report judged on critical paths. Out: no cert claim; jobs provisioned by E0-7, execution/evidence owned here. Include all six scheduling scenarios/profile matrix nightly/long-fuzz/mutation/soak evidence (N7/M6). | E0-7, G3-1, P1-3 | D246/D247/D233/D245 /D254/D255/D256 | M / R-T,R-S,R-E | Pinned nightly jobs/commands execute with artifacts and test counts from redirected files; mutation/sabotage score recorded with critical-path judgement; expanded matrix results recorded; soak/NFR/coverage ratchet report judged; green evidence linked ledger; failures block production release with no waiver (D253); non-production preview R1-7 separate; C0 negative job/sabotage red Six-scenario/profile matrix/nightly long fuzz/mutation/soak/coverage evidence; failures block production release with no waiver (D253); non-production preview R1-7 separate. | Revert job config/scripts; no product code change; ledger reverts | D230:G3-3 |

**Phase 5 exit gate:** G1/G2/G3 slices accepted; N7/M6 full six-scenario U/P/4a/4b matrix
(G3-1/G3-2/G3-3 evidence) mapped into release gates; threat model updated for hosts/adapters/
targets/supply-chain; profiles/negative/interop/fuzz/property/sanitizer/32-bit evidence
green; G3-1 same-image steel/NFR evidence green; G3-2/G3-3 complete for production readiness
or release-blocked deferred with unlock (no production release until green per D253; no
production real-output claim without G3-2); 4c/N5 deferred status not falsely claimed; no
unsupported conformance/certification claim; no open Blocking/High finding; reviewer
approvals recorded.

## 10. Phase 6 — Productization and Release Readiness

| ID | Scope (in / out) | Deps | Rulings / contract | Owner/Rev | Automated acceptance / evidence | Rollback | Ledger |
|---|---|---|---|---|---|---|---|
| R1-1 | v1 cleanup trigger/cleanup/archive per backlog item R and D231: objective trigger predicate = G3-1 green proves the v2 end-to-end mainline path runs the same v2 image in simulator (P1-2) and steel/Renode (G3-1); also must run before R1-5 pre-publication; prompt/cleanup/archive unsupported v1 prototype artifacts while preserving history/evidence/contract record. Out: no silent history deletion; no cleanup before trigger. | G3-1 (trigger); before R1-5 | D231/D243/D230/D248 | M / R-G,R-E | Trigger check `[planned: R1-1] bash scripts/gate-v1-cleanup-trigger.sh` verifies G3-1/P1-2 ledger evidence predicate; negative stale-v1 detection fixture; archive paths/links resolve; README/docs/status no stale active v1 claims; ledger rows updated; no broken links/gates; C0 red/green | Restore archive/cleanup commits; no history rewrite; ledger reverts | D230:R1-1 |
| R1-2 | Community/release governance baseline + packaging metadata/CMake export: CONTRIBUTING/CODE_OF_CONDUCT/SECURITY/SUPPORT/issue-PR templates/CODEOWNERS/maintainer roles, DCO sign-off, SemVer/CHANGELOG policy, signed/annotated tag/release checklist; CMake install/export/find_package + crate metadata/remote URLs/license fixes; release checklist enumerates reproducible artifacts/checksums/rollback notes/D237 lockstep pin contract-RTE ABI-image map. Out: no actual release/tag/CLA/legal decision. | none (may start Phase 0 parallel; merge after E0-3/E0-4 for checks) | D249/D228/D46/D237/D248 | M / R-G,R-E | Files exist and link/DCO/commit-shape/CI checks enforced; CHANGELOG format check; CMake install/export/find_package test (consumer build/install/find_package) passes; crate metadata/url/license checks pass; release checklist dry-run enumerates all D249 items and fails when missing; SECURITY contact/process matches RTE pointer; C0 negative fixtures | Revert files/workflow/policy commits; no published artifact; ledger reverts | D230:R1-2 |
| R1-3 | User docs per Diataxis (tutorials/how-to/reference/explanation), audience-separated `docs/README.md`, runnable CI-tested examples (`examples/`: g001, sim.yaml plant, DAP, diag export, RTE C/CMake), fresh-clone quickstart smoke, public status generated/validated from D227 source. Out: no planned feature shown as shipped; no implementation feature work. | E0-1, E0-12, F1-3, P1-2, G1/G2 documented features | D250/D227/D248/D242/D243/D249 | M / R-G,R-E | Docs link/authority/scope checks; every example command executes in CI on fresh setup; quickstart smoke; status generated/validated from D227 source; implemented/limited/planned labels checked; donor scope/banners and archived-plan separation respected; no broken-link/planned-as-shipped negative fixtures; C0 negatives | Revert docs/examples/index commits; no product behavior change; ledger reverts | D230:R1-3 |
| R1-4 | Supply-chain/release engineering: SBOM (CycloneDX/SPDX), artifact signing/provenance (Sigstore/cosign or equivalent selected and verified in R1-4 task card), checksums/immutable releases, SHA-pinned CI actions/least privilege, pinned/verified toolchains/downloads (checksum/signature verification), fail-closed license/deps/advisory gates, periodic OpenSSF Scorecard-style audit; production signing key issuance/custody per D2-5/D239/D252. Out: no production signing key issuance without D2-5 D252 dual-control record/approval/ceremony; no certification claim. | E0-3, E0-4, E0-7, E0-8, D2-5 | D228/D239/D249/D235/D237/D252 | M / R-S,R-G,R-E | CI permissions/pins lint; tool download checksum/signature verification tests; license/deps/advisory failure negatives; SBOM generation/validation on build artifact; signing/provenance verification in CI using configured/test key; checksum/immutable-release checklist; Scorecard-style audit report; negative unsigned/tampered artifact rejected; C0 sabotage red | Revert workflow/scripts/config; revoke/rotate test-only keys; ledger reverts | D230:R1-4 |
| R1-5 | Production pre-publication readiness/dry-run gate: assemble release checklist evidence, version/tag candidate, CHANGELOG/SBOM/signing/checksum verification dry-run, clean-clone install/run smoke, docs/status/license links, **all** T4/G3-1/G3-2/G3-3 evidence green, threat-model pre-release review, negative publication gate proving publication aborts without approval. Out: no tag/publish/sign/publication action; no production-release waiver allowed (D253); R1-7 preview cannot substitute. | R1-1, R1-2, R1-3, R1-4, Phase 1-5 exits, all G3-1/G3-2/G3-3 evidence green (no waiver) | D249/D61/D228/D227/D231/D250/D246/D247/D238/D253 | M / R-G,R-S,R-E | Checklist all green recorded; dry-run verifies SBOM/signing/checksum/clean-clone docs/status/license; negative publication gate aborts without separate approval record; all T4/G3-1/G3-2/G3-3 evidence present in ledger (no waiver row path); threat-model pre-release review recorded; evidence archive hash/approval record template completed; C0 negatives | Revert dry-run artifacts/approval record; no published artifact; ledger reverts | D230:R1-5 |
| R1-6 | Production release publication: version/tag/changelog, signed tag/release notes, publish artifacts/checksums/SBOM/provenance, final verification of actual artifacts, archive evidence. Requires R1-5 all-green preflight, the separate explicit maintainer approval record plus D252 dual-control prerequisites, and all production T4/target evidence; no production-release waiver (D253); no automatic first release. Out: any production publication without that approval/dual-control/evidence record; R1-7 preview cannot be relabeled as R1-6. | R1-5 + separate explicit maintainer approval record + D252 dual-control prerequisites + all D253 production evidence | D249/D61/D228/D239/D231/D252/D253 | M / R-G,R-S,R-E | Approval record template contains approver + named human backup/key-custody deputy/dual-control confirmation/date/evidence hashes/exact tag-commit-artifact identities/separate tag-publish authorization/no production waiver confirmation; actual artifacts verified (SBOM/signing/checksum/clean-clone smoke); publication action and evidence archived; negative gate without approval/dual-control/evidence record fails; C0 negative proof | Protected release rollback procedure; never silently delete immutable releases; ledger updated with outcome | D230:R1-6 |
| R1-7 | Non-production preview/dev-snapshot channel: when production prerequisites are incomplete, publish only an explicitly labeled `non-production preview/dev snapshot` with maintainer approval; no production signing keys/key custody, no production safety/security/compliance/stability/SemVer compatibility claims, public missing-evidence/known-risks/unlock list, ledger owed rows, revocable; cannot satisfy R1-5/R1-6 or unlock production keys and cannot be silently relabeled as production release. Out: no production release; no production key use; no replacement of R1-5/R1-6 gates. | Any green slice subset; production prerequisites may be incomplete (D253); maintainer approval | D253/D249/D235/D247/D245/D252/D227/D250 | M / R-G,R-S,R-E | Preview label/claim scan enforces `non-production preview/dev snapshot` and rejects production/stable/safety/SemVer claims; approval record/date stored; evidence shows no production key/signing use; public missing-evidence/known-risk/unlock list matches ledger; no R1-5/R1-6 satisfaction claim; negative fixture attempts to relabel preview as production fails; C0 red/green | Withdraw/delete preview artifacts/tags per preview rollback; no production keys retained; ledger updated with preview outcome/limits | D230:R1-7 |

**Release approval record template (R1-6):**
```text
Release: <version/tag candidate>  Commit: <full hash>
Approver (maintainer) / date: <explicit approval statement>
Named human backup / key-custody deputy (D252): <name/role/date>
Dual-control approval/recovery confirmation (D252): <second approval/recovery procedure reference>
R1-5 preflight evidence hashes/artifacts: <paths/hashes>
Production evidence waiver: none allowed (D253)
T4/G3-1/G3-2/G3-3 all-green evidence: <links/ids>
SBOM/signing/provenance/checksum verification: <results>
Separate tag/publish authorization: <explicit statement>
Rollback contact/procedure: <reference>
```

**Non-production preview approval record template (R1-7):**
```text
Preview label: non-production preview/dev snapshot  Commit/artifacts: <hashes>
Maintainer approval / date: <explicit statement>
Missing production evidence / known risks / ledger unlock rows: <links>
No production signing keys/key custody used confirmation: <statement>
No production safety/security/compliance/stability/SemVer claims confirmation: <statement>
Withdrawal/rollback reference: <reference>
```

**Phase 6 exit gate:** R1-1..R1-5 complete with all production evidence green and no waiver
(D253); R1-6 only after its separate approval/D252 dual-control record; R1-7 preview optional
separate channel never substitutes; D249/D250/D228/D231/D227 checks green; threat-model
pre-release review recorded; release approval record complete; actual production publication
separately approved and evidenced.

## 11. Phase Exit and Release Gates; Severity Scale

**Severity scale (from code-review-and-quality-compatible labels):** `Blocking` = cannot
accept/merge; `High` = must fix before slice/phase acceptance; `Medium` = must be recorded in
ledger/plan with owner/date or accepted risk; `Low`/`Nit`/`FYI` = optional/documentation. Any
finding waiver of Blocking/High requires a recorded D/ruling and ledger row; an
undefined/ambiguous severity is treated as High until adjudicated. This finding-waiver rule
does not permit a production-release evidence waiver, which D253 prohibits.

| Gate | Required evidence (in this plan + ledger) |
|---|---|
| Phase 0 exit | E0-1..E0-13 gates + C0 negative proofs (doc/context budgets, fail-closed provenance, D239/D242/D241 contracts, verification tooling/coverage baseline); B0-1/B0-2a/b/c/B0-3 fixes/tests + coordinated pins/vendor/lockstep; strict `bash scripts/check.sh --strict` + CI strict equivalent green; D230 slice rows truthful; reviewer verdicts and maintainer approval recorded |
| Phase 1 exit | P1-1 layout/ABI + D192/D193 evidence; P1-2 W1 positive/negative/lifecycle/differential/tiers/coverage/NFR/rollback evidence; strict gates + ledger rows; review approval; R1-1 trigger not yet satisfied until G3-1 |
| Phase 2 exit | C1-1..C1-14 concurrency/scheduler/task_state/lifecycle/numerical/error/differential/32-bit/fuzz-smoke evidence; T0-T3 required legs green; coverage judged; NFR non-production declaration; no open Blocking/High finding |
| Phase 3 exit | D1-1/D2-1..D2-8 fault-injection/security/safety-stop/audit/rollback/anti-rollback/update/key-storage tests; threat model updated/reviewed; supervisor mock evidence labeled non-production; production real-output claim requires G3-2 or recorded unlock; no open Blocking/High finding; independent security review + maintainer approval |
| Phase 4 exit | F1-1..F1-3 ring/timeline/loss/debug/input/example tests; shared scrubber/privacy/redaction/endpoint/resource-limits; fuzz-smoke/property; threat model updated; reviewer approvals |
| Phase 5 exit | G1/G2/G3 each slice profile/interop/same-image steel/NFR/fault evidence; G3-2/G3-3 complete for production readiness or release-blocked deferred with unlock (no production release until green per D253); no unsupported conformance/certification claim; threat model updated; reviewer approvals |
| Release readiness (R1-5) | R1-1..R1-5 complete except R1-6; all T4/G3-1/G3-2/G3-3 evidence green with no production waiver (D253); D249/D250/D228/D231/D227 checks green; threat-model pre-release review; release approval record prepared; actual production publication separately approved with D252 dual control (R1-6); R1-7 preview is separate and cannot satisfy this gate |

## 12. Risk Register and Change Control

| Risk | Likelihood/impact | Mitigation / trigger |
|---|---|---|
| Single-maintainer availability/continuity/key custody | medium/high | Fresh independent reviewer roles per slice; human backup/key deputy absent disclosed for Phase 0-2/non-production; implementation pauses if maintainer unavailable; D252 requires named human backup/key-custody deputy + dual-control approval/recovery before D2-5 production keys and R1-6 publication; plan amendment required to delegate; small reversible commits; D230 ledger/plan reconciliation |
| Slice overrun/scope growth during execution | high/medium | Small slice sizing; task card/scope check before authorization; over-week work splits into new slices with ledger rows; reviewer checks scope; plan update/D ruling for scope change |
| Plan/ledger/status drift | medium/high | E0-1/E0-2/E0-12 gates; periodic DAG/plan/ledger reconciliation after each slice/phase boundary; no fake done; C5 checks |
| Tool/provisioning gaps (ARM/Renode/clang/Miri/sanitizers/32-bit/coverage/mutation) cause fake green/skip abuse | medium/high | E0-7 pins exact commands/tool versions and provisions/verifies downloads; D235 visible skip/fail; T0-T5 evidence; no slice done with required tool skippable |
| Contract body gaps block slices or invite invented values | medium/high | E0-6/E0-9/E0-10/E0-11 contracts-first; slice waits for normative section; extensions cannot redefine; blocker recorded in plan/ledger/D |
| Scope creep into big-bang v2 or premature FBs/CNC/hardware | high/high | W1 scope locked; Phase 5-6 items gated/deferred; plan change requires maintainer ruling; review checks scope |
| Cross-repo/vendor/header drift | medium/high | E0-5/E0-6 lockstep/contract-sync gates; coordinated slices; manual maintainer submodule bump commit; RTE standalone check/harness; B0/P1 pin/vendor updates |
| v1 defects/oracle divergence invalidate comparisons | medium/high | B0-1/B0-2a/b/c/B0-3 before large v2 comparisons; C-core differential and RTE check; ledger truth |
| Security/safety regressions or audit blocking safety stop | low/high | D1-1/D2-1..D2-8 fault-injection/negative tests; independent security review; safety-stop bypass/remote-stop/cancel tests mandatory; production claim gated by G3-2/D2-5 |
| Gate false green / test-count misparse / cold flakes | medium/medium | C0 negative proofs per gate; redirected unique-temp logs; exact exit status; capture before touching timing test (PIT-32); TSan/determinism policy |
| Release pressure compromises tags/security checks | medium/high | R1-5 hard no-waiver all-green gate (D253); R1-7 labeled non-production preview only; R1-6 separate explicit approval + D252 dual control; R1-2/R1-4/D249 checklist; immutable release procedure |

| U/P dual scheduling semantics test surface grows or one profile leaks into another | high/medium | P1-3 contract gate + C0 missing profile/fallback negatives; separate U/P test matrices in task cards; profile field required and fail-closed validation; dedicated C1-15/C1-16/C1-19 slices |
| 4b shared-cooperative thread ownership/TLS state leak, lease-loss/stall or sibling-VM fault spreads | medium/high | C1-17 ownership/barrier/no-TLS/sibling isolation tests; D255 deferred 4c worker pool; N0 fail-closed matrix; deterministic harness seeds; no hot VM migration |
| Native-block metadata/checkpoint ABI gap lets unbounded block enter U hard-RT | medium/high | D256 strict bounded/non-blocking/checkpoint admission in G1-1; 0xD5-0xD9 negatives; RTA inclusion; P/non-hard-RT fallback rejection; C0 sabotage admission red |
| Profile/config schema or D204 manifest/profile drift creates parallel config truth | medium/high | D257 single platform.yaml/deployment.yaml owner + deployment-config-v1 contract; D242 validation/path/limits/C-Rust parity; profile/config/manifest tests in D2-1/D2-6/D2-7/F1-3/C1-17; contract-sync gate |
| P1-3 N0/M0 gate blocks profile-dependent slices or drifts from plan | medium/high | Contract text frozen rev5; P1-3 gate/C0/ledger landed; periodic DAG/ledger reconciliation; P1-1/P1-2 explicit profile-neutral allowlist; no slice assumes profile semantics without P1-3 |

**Deferred register (D254/D255):**

| Slice/mode | Deferral | Unlock condition | Ledger/claim rule |
|---|---|---|---|
| 4c worker-pool per-VM/core leases (D255) | outside v1 implementation; provider interface keeps extension point | concrete high-density host/simulator multi-VM workload + approved lease state machine/ownership fencing/no-TLS state rule/jitter-RTA/fault-stall-isolation matrix/test plan + explicit new ruling/slice | no implementation/acceptance/claim; rejection of `worker_pool` config covered by 0xD3 negatives |
| C1-16 N3 unified OS Profile U port | deferred while no RT Linux/RTOS target or simulator with seam/clock support | RT OS/RTOS target or simulator seam/clock support + port capability declaration + C1-16 task card/ledger | non-production simulation/dev may use C1-15/C1-17; no active/unlocked claim until entry conditions met |
| C1-18 N5 multi-core VM (D166) | deferred until real multi-core target/port and D166 activation | real multi-core target/port + explicit D166 activation ruling + per-core scheduler/coordinator/RTA tests | loader rejects nonzero core-id until unlocked; no multi-core claim/ledger active before |

**Change control:** changes to slice dependency, scope, owner/backup, acceptance commands or
rollback require a plan update and, when they alter a ruling/contract boundary, a new D entry
or explicit ruling. Plan/status/ledger views are updated in the same change as slice status.
No verbal or silent scope changes. Periodic reconciliation is mandatory after every slice and
phase boundary; review findings are recorded in Appendix A or the slice record.

## 13. Authorized Slice Execution Workflow (TDD)

**Slice authorization gate:** no slice may start or be accepted until its task card is appended
to this plan (or a linked plan section) and reviewed by the maintainer and required reviewer
roles. The task card must use the writing-plans task format with exact **Files** (create/
modify/test paths), **Interfaces** (consumes/produces exact signatures/contract sections),
checkbox steps with exact test names/assertions/commands/expected failure and pass output,
expected canonical error codes/CLI exit statuses/fixture paths/oracles, C0 red sabotage/fixture,
tier mapping T0-T5 with NA reasons, NFR declaration, threat-model update status and rollback.
If any of these are missing or only prose, authorization is refused. After authorization:
- [ ] Step 1: Land/confirm slice's normative contract section, header/bindings/vendor
  synchronization and E0-2 ledger slice row scope before behavior code (D229/D237).
- [ ] Step 2: Add failing tests/negative fixtures for each behavior/failure class; run exact
  commands and record RED output (C0) in a unique temp dir/artifact.
- [ ] Step 3: Implement minimal change; run focused tests until GREEN; do not hide failures or
  bypass gates.
- [ ] Step 4: Run slice full acceptance bundle across required tiers per the per-slice tier
  matrix with redirected unique-temp logs, exact exit statuses, coverage judgement, NFR
  declaration and threat-model update; run C0 negative/sabotage checks and restore.
- [ ] Step 5: Update contract/header/bindings/vendor if touched, docs/plan/status/E0-2 ledger
  rows, record reviewer verdict and maintainer approval; commit with slice/ruling IDs.
- [ ] Step 6: Verify rollback path; record residual risk/owed; mark accepted only when DoD is
  fully evidenced; append periodic reconciliation note.

Example task card template for an authorized slice (expand fully before coding):

```markdown
### Task <slice-id>.<n>: <component>

**Files:**
- Create: `<path>`
- Modify: `<path>:<lines>`
- Test: `<test path>`

**Interfaces:**
- Consumes: `<prior task signature/contract section>`
- Produces: `<new signature/API/contract mapping>`

- [ ] Step 1: Write failing test `<test name>` asserting `<exact behavior/value/output/error>`.
- [ ] Step 2: Run `<exact command in unique temp dir>`; expected FAIL with `<specific failure>`.
- [ ] Step 3: Implement `<signature/path>`; minimal body.
- [ ] Step 4: Run `<exact command>`; expected PASS.
- [ ] Step 5: Run tier/acceptance/coverage/C0 evidence commands and record logs/artifacts.
- [ ] Step 6: Commit with slice/ruling IDs.
```

### Task E0-3.1: gate tri-state protocol and strict CI equivalence

**Status:** implemented 2026-12-17 (task card written with the change; maintainer authorized the
Batch 0 sequence starting with E0-3). D230 slice row `D230:E0-3` lands when E0-2 lands (next slice).

**Files:**
- Create: `scripts/lib/gate-protocol.sh` (leg-side `gate_init`/`gate_ok`/`gate_skip`/`gate_fail`, result-file writer, `gate_validate_result`, `gate_test_count`, `gate_require_tests`)
- Create: `scripts/lib/gate-runner.sh` (`gate_runner_init`, `gate_runner_run_leg`, deterministic `gate_runner_summary`)
- Create: `scripts/gate-selftest.sh` (C0 negative/positive self-tests)
- Create: `scripts/tool-matrix.env` (pinned pixi URL/sha256 + pinned action commit SHAs)
- Create: `scripts/provision-ci-pixi.sh` (download + sha256 verify + version check)
- Modify: `scripts/check.sh` (single registry, `--strict`/CI strict, `--list`, unknown-option/unknown-leg fail, optional whitelist, real commit-shape, zero-test cargo legs, report artifacts)
- Modify: `scripts/gate-i18n.sh`, `scripts/gate-license.sh`, `scripts/gate-deps.sh`, `scripts/gate-gjb-subset.sh`, `scripts/gate-rte-version.sh`, `scripts/gate-provenance.sh`, `scripts/gate-memory-digest.sh`, `scripts/gate-ruling-evidence.sh`, `scripts/gate-doc-recon.sh`, `scripts/check-numbering.sh`, `scripts/check-entry.sh`, `scripts/gate-p1-batches.sh`, `scripts/gate-p1-exit.sh`, `scripts/gate-p2-exit.sh`, `scripts/gate-plant.sh`, `scripts/batch/p1-5-same-bytes.sh` (protocol reports; missing targets/anchors/fixtures fail; zero-test checks; native/pixi cargo-prefix fix; forced-pixi-missing test without skip)
- Modify: `scripts/agents/agents-cli.py` (missing delegate script fails instead of deferred pass), `scripts/agents/check-manifest.py` (missing required `Cargo.toml` fails instead of skip)
- Modify: `pixi.toml`, `pixi.lock` (pin `cargo-deny` in base/default environment so the `deps` gate actually executes)
- Modify: `.github/workflows/ci.yml` (checkout/upload action SHAs pinned; pixi provisioned with sha256; `pixi install --frozen -e default/ffi-spike`; generated layers checked not synced; commit range for commit-shape; `CI=1` strict `check.sh`; `if: always()` artifact upload)
- Modify: `docs/plans/v2-runtime/PLAN.md`, `.agents/memorys/status.md` (status/evidence)

**Interfaces:**
- Consumes: D235 tri-state ruling; D233/D247/D238/D249; existing `scripts/check.sh --list` footprint and `scripts/toolchain.sh`.
- Produces: structured result contract at `$OPENDIADS_GATE_RESULT` (`status=ok|skip|fail`, single-line `reason=`, `fix=` required for skip; exit 0 ok/skip, 1 fail); runner rejects missing/malformed/duplicate/unknown-status/exit-mismatch; `bash scripts/check.sh --strict` (or `CI=1`) full-registry strict run; `--list` census; partial local leg list; env `OPENDIADS_GATE_REPORT_DIR` (`results.tsv`, `summary.txt`, `<leg>.log`), `OPENDIADS_COMMIT_RANGE`, `OPENDIADS_GATE_VERBOSE`; CI provisioning pins in `scripts/tool-matrix.env` (`PIXI_VERSION`, `PIXI_URL`, `PIXI_SHA256`, `ACTION_CHECKOUT_*`, `ACTION_UPLOAD_ARTIFACT_*`).
- Optional-leg whitelist: `provenance` only (donor `.refinfo` is gitignored/absent in clean clones; owner maintainer; unlock E0-13 clean-clone provenance manifest). Optional skips are recorded and never counted ok.

- [ ] Step 1: Reproduce pre-E0-3 defect (observed): legacy `bash scripts/check.sh` printed `skip deps (cargo-deny absent...)` then `ok deps`, summary `ok=36 skip=1 fail=0`; `commit-shape` always skipped; zero-test cargo legs accepted (D235 context anchors).
- [x] Step 2: Add failing protocol self-tests in `scripts/gate-selftest.sh` covering strict required skip -> fail, local skip counted not ok, whitelisted optional skip recorded, silent exit 0/missing result -> fail, malformed line -> fail, duplicate key -> fail, skip without fix -> fail, exit-code mismatch -> fail, child stdout forgery ignored/sanitized, zero-test leg -> fail, positive test leg -> pass, missing script -> fail, unknown `check.sh`/`gate-p1-batches.sh` leg -> fail, strict subset refusal, census duplicates, report artifacts, renamed p1-5/p1-1 anchors -> fail, missing crate -> fail, CI action SHAs/pixi sha256/strict-script/no-sync checks.
- [x] Step 3: Implement protocol helper, runner, `check.sh` rewrite, gate-script protocol conversions, missing-anchor/target failures, zero-test enforcement, cargo prefix fixes, `agents-cli.py`/`check-manifest.py` fail-closed missing inputs, cargo-deny pixi pin, CI provisioning/artifacts.
- [x] Step 4: Verify green: `bash scripts/check.sh --strict` -> `mode=strict ok=38 skip=0 optional_skip=0 fail=0` at E0-3 landing (after E0-2: `ok=39`); `OPENDIADS_GATE_RESULT=/tmp/... bash scripts/gate-selftest.sh` -> `ok gate-selftest: 66 negative/positive checks passed` at landing (after E0-2: 67); CI-equivalent local run `CI=1 OPENDIADS_TOOLCHAIN=native OPENDIADS_GATE_REPORT_DIR=<dir> pixi run -e default -- bash scripts/check.sh --strict` -> rc 0, 38-line `results.tsv` at landing, `summary.txt`, per-leg logs; `pixi install --frozen -e default/ffi-spike` rc 0.
- [x] Step 5: Verify C0 red: `OPENDIADS_TOOLCHAIN=native bash scripts/check.sh --strict` observed rc 1 with `[FAIL] deps: required leg skipped in strict mode: cargo-deny absent...` and cargo/p1 legs failing (no fake green). Selftest fixtures assert red cases fail and green cases pass on every run.
- [x] Step 6: Confirm scope/rollback; commit script/CI/pixi/plan/status changes with E0-3/D235 IDs; leave unrelated concurrent working-tree changes untouched.

**Tier mapping (T0-T5):** T0 yes (gate scripts, CI pins, commit-shape, selftest); T1 yes (shell syntax `bash -n`, python compile, selftest execution); T2 yes (negative fixture matrix in `gate-selftest.sh`); T3 NA (no runtime/numeric/ABI/runtime behavior change); T4 NA (no heavy target/HIL/NFR runtime measurement; E0-7 owns verification tooling); T5 NA (no release artifact publication).

**NFR declaration:** no target runtime NFR change (no product code/runtime behavior); gate wall time local ~25 s (measured `time bash scripts/check.sh --strict`), report artifacts bounded to 38 leg logs + `results.tsv` + `summary.txt`; no storage/stack/boot impact. Risk: CI workflow has not run on a remote runner yet (local CI-equivalent command verified); remote first run will verify GitHub-hosted provisioning (pinned action SHAs + pixi tarball sha256 + frozen env install). **Threat-model update:** no new runtime trust boundary; supply-chain download/action pinning controls added; D238 full threat model remains E0-7.

**Rollback:** revert `scripts/check.sh`, `scripts/lib/*`, modified gate scripts, `scripts/gate-selftest.sh`, `scripts/tool-matrix.env`, `scripts/provision-ci-pixi.sh`, `.github/workflows/ci.yml`, `pixi.toml`, `pixi.lock`, `agents-cli.py`, `check-manifest.py`, plan/status edits together; previous legacy gate behavior returns (including its known skip-counts-as-ok defect). No runtime state/data migration; ledger row not yet present until E0-2.

### Task E0-2.1: versioned traceability ledger, gate and generated view

**Status:** implemented 2026-12-17 (Batch 0 second slice after E0-3). D230 slice row is
`slice:E0-2` / plan ledger `D230:E0-2`. Task card written with the change.

**Files:**
- Create: `docs/traceability/ledger.json` (schema_version 1; 256 ruling rows D1-D257 with D101 absent; 70 slice rows: 67 PLAN table slices + P1-1/P1-2/P1-3; 3 open defect rows)
- Create: `docs/traceability/README.md` (schema/status/path/update workflow documentation)
- Create: `docs/traceability.md` (deterministic generated matrix + owed/deferred/defect summary; never hand-edited)
- Create: `scripts/traceability-check.py` (stdlib-only validator + renderer + `--self-test`; `--root/--ledger/--decisions/--plan/--view/--no-view-check/--write-view`)
- Create: `scripts/gate-traceability.sh` (protocol gate leg: required-file fail-closed, self-test then validate/view freshness)
- Create: `tests/gates/fixtures/traceability/` (`base.json`, `decisions.md`, `plan.md`, `plan_contradictory.md`, `impl.py`, `test_impl.sh`, `README.md`, `negative/*.json` 11 fixtures)
- Modify: `scripts/check.sh` (register `traceability` leg), `scripts/gate-selftest.sh` (census includes `traceability`; 67 checks)
- Modify: `docs/plans/v2-runtime/PLAN.md`, `.agents/memorys/status.md`, `README.md`, `docs/README.md`, `docs/plans/README.md`, `docs/architecture.md`, `docs/plans/product-roadmap/PLAN.md`, `docs/plans/sim-plant-steel/PLAN.md` (status/evidence/link sync)

**Interfaces:**
- Consumes: D226/D230; `.agents/memorys/decisions.md` `## Dnnn: title` headings; PLAN slice table and task cards (`### Task <slice>.<n>:`, `**Status:**`); `scripts/lib/gate-protocol.sh`.
- Produces: ledger schema v1 (`schema_version`, `rulings[]`, `slices[]`, `defects[]`); ruling fields `id/title/status/layer/impl/tests/evidence/docs/unlock/superseded_by/supersedes/amends`; slice fields `id/owner/reviewer/deps/rulings/status/impl/tests/evidence/docs/rollback/unlock/superseded_by`; statuses `ruled-not-built|deferred|implemented|verified|superseded`; checker commands `python3 scripts/traceability-check.py [--write-view|--self-test]`, `bash scripts/gate-traceability.sh`; gate `traceability` in `check.sh` and CI strict run.
- Backfill honesty: 43 implemented (real existing v1/P1/P2/governance paths + named test/gate commands), 9 deferred (D9,D11,D61,D70,D90,D98,D114,D166,D255 with unlock), 3 superseded (D4->D23, D6->D17, D29->D30), 201 ruled-not-built (v2 docs-only/implementation owed; no v2 obligation dressed done); D101 never fabricated; 3 open defects visible (D80 bound, D129/D95 pause clearing, D234/D99/D87 register zeroing).

- [x] Step 1: Write fail-closed negatives first: fixture corpus + `--self-test` cases for missing row, orphan ID, duplicate row, unknown status, fake impl path, fake test path, implemented without tests, verified without evidence, deferred without unlock, superseded without successor, slice row without resolving ruling, contradictory task-card done claim, generated-view drift and deterministic render.
- [x] Step 2: Run `python3 scripts/traceability-check.py --self-test`; expected/observed RED on every negative fixture and GREEN on baseline (`ok (16 negative/positive checks)`); each negative asserts its specific error text.
- [x] Step 3: Implement `scripts/traceability-check.py` validator/renderer/self-test, `scripts/gate-traceability.sh`, backfill `docs/traceability/ledger.json` from D1-D257 + 70 slices, generate `docs/traceability.md`, document schema, wire `traceability` leg into `check.sh`.
- [x] Step 4: Verify green: `python3 scripts/traceability-check.py` -> `ok (256 rulings, 70 slices, 3 defects; view current)`; `bash scripts/gate-traceability.sh` -> `ok gate-traceability: ledger validated, view current, C0 self-tests passed`; strict `bash scripts/check.sh --strict` -> `mode=strict ok=39 skip=0 optional_skip=0 fail=0`; `gate-selftest` 67 checks; docs gates (`gate-i18n`, `gate-doc-recon`, `gate-memory-digest`, `gate-ruling-evidence`, `gate-provenance`) green; `.agents/memorys/status.md` under 8000 bytes with view link.
- [x] Step 5: Record red/green evidence in task card/status; update slice row `slice:E0-2` and ruling rows D226/D230/D235; commit with E0-2/D230 IDs; keep unrelated concurrent working-tree changes untouched.

**Tier mapping (T0-T5):** T0 yes (traceability leg, generated-view freshness, slice task-card done-claim check, status link); T1 yes (`python3 -m py_compile scripts/traceability-check.py`, checker on real ledger, strict gate); T2 yes (16 self-test checks incl. 11 negative fixtures + contradictory claim + view drift/determinism); T3-T5 NA (no runtime/numeric/ABI/target/release artifact changes).

**NFR declaration:** no runtime behavior/NFR change; ledger JSON ~219 KB and generated Markdown ~70 KB (deterministic, stdlib); gate runtime sub-second; `.agents/memorys/status.md` remains under 8000-byte resident cap with a link to `docs/traceability.md`. **Threat-model update:** no runtime trust boundary; ledger/fixtures contain no secrets; gate fails closed on missing/malformed files (D238 full threat model remains E0-7).

**Rollback:** revert `docs/traceability/*`, `docs/traceability.md`, `scripts/traceability-check.py`, `scripts/gate-traceability.sh`, `tests/gates/fixtures/traceability/*`, `scripts/check.sh`/`scripts/gate-selftest.sh` traceability wiring and plan/status/doc sync together; previous 38-leg strict gate returns; no runtime state/data migration; slice/ruling rows revert to owed.

### Task E0-6.1: contract-sync gate and Phase 1 v2 contract sections

**Status:** implemented 2026-12-17 (Batch 0 third slice after E0-2/E0-3). D230 slice row is
`slice:E0-6`; D229 is marked implemented in the ledger. Header/vendored/bindings files are
NOT modified (P1-1 owns D171 alignment).

**Files:**
- Create: `scripts/contract-sync-check.py` (stdlib checker/renderer-free projection gate; `--root`, `--self-test`)
- Create: `scripts/gate-contract-sync.sh` (protocol gate leg; fail-closed required files/tool; runs self-test then validation)
- Create: `tests/gates/fixtures/contract-sync/cases.json` (14 negative mutation cases), `README.md`
- Modify: `docs/contracts/opendiads-bc-v2.md` (append 164-line blockquoted Phase 1 v2 sections: ABI/context exact-pair, control block/accessor API, image header/image_sum/load/error, typed/constant subset, runtime caps/bus manifest load parameters, minimal ring v2 record/kind subset, extension rule)
- Modify: `scripts/check.sh` (register `contract-sync` leg), `scripts/gate-selftest.sh` (census includes `contract-sync`; 68 checks)
- Modify: `docs/traceability/ledger.json` (D229 implemented; slice:E0-6 implemented; D235/E0-3 selftest counts), `docs/traceability.md` (regenerated), `docs/plans/v2-runtime/PLAN.md`, `.agents/memorys/status.md`, `README.md`, `docs/README.md`, `docs/plans/README.md`, `docs/architecture.md`, `docs/plans/product-roadmap/PLAN.md`, `docs/plans/sim-plant-steel/PLAN.md`

**Interfaces:**
- Consumes: D229/D157-D226 accepted rulings; v1 contract `docs/contracts/opendiads-bc.md`; header `3rdparty/OpenDIADS-RTE/include/opendiads_bc.h`; vendored header `crates/opendiads-rte-sys/c89/include/opendiads_bc.h`; generated bindings `crates/opendiads-rte-sys/src/bindings.rs`; `scripts/lib/gate-protocol.sh`.
- Produces: v1 projection contract check (41 `ODI_BC_*` macros header↔vendor↔bindings; 7 opcode rows and v1 error table contract↔header; header layout offsets/magic/version/FNV basis+prime/instruction length/ARI selectors; odi_vm_ctx field order header↔bindings; D159 65535/262140 cap and LOAD_SIZE 0x8A); v2 required section headings + anchors + accepted-ruling D resolution + extension rule + forbidden placeholder check; `python3 scripts/contract-sync-check.py [--self-test]`; `bash scripts/gate-contract-sync.sh`; gate leg `contract-sync`.

- [x] Step 1: Write negative mutation fixtures first (`cases.json`): v1 contract opcode/error/FNV mutations, header macro mutation, vendored header mutation, generated bindings constant mutation, ctx field-order mutation, v2 heading removal, ring version anchor, image FNV anchor, placeholder token, extension rule removal, typed anchor, caps anchor.
- [x] Step 2: Run `python3 scripts/contract-sync-check.py --self-test`; every mutation must be rejected with its named error and baseline temp copy must pass (`ok (15 negative/positive checks)`).
- [x] Step 3: Append Phase 1 v2 contract sections from accepted rulings only (ABI/context original exact-pair rules D157/D171/D176/D198/D200; control block D145/D177/D178/D190; image/load/errors D158/D159/D184/D187/D202; typed/constant D160/D161/D174/D175/D184; caps/bus D192/D193/D155/D163; ring/kind D186/D225; extension rule D229; unsettled offsets/layouts explicitly owed to P1-1/P1-2/C1 slices), implement checker+gate, wire `contract-sync` leg.
- [x] Step 4: Verify green: `python3 scripts/contract-sync-check.py` -> `ok (v1 projections synced; v2 phase-1 sections anchored; extension rule present)`; `bash scripts/gate-contract-sync.sh` -> `ok gate-contract-sync: v1 projections synced, v2 phase-1 anchors present, C0 fixtures passed`; `bash scripts/check.sh --strict` -> `mode=strict ok=40 skip=0 optional_skip=0 fail=0`; `gate-selftest` 68 checks; `gate-traceability` view current; docs gates green; status under 8000 bytes.
- [x] Step 5: Update ledger rows D229/slice:E0-6/D235/E0-3, regenerate traceability view, update task card/status/doc sync, commit with E0-6/D229 IDs; leave unrelated concurrent working-tree changes untouched.

**Tier mapping (T0-T5):** T0 yes (contract-sync leg, projection equality, v2 anchors/extension rule, generated ledger/view sync); T1 yes (`python3 -m py_compile`, baseline validation, strict gate); T2 yes (14 negative mutation fixtures + baseline in self-test); T3-T5 NA (no runtime/numeric/ABI/header/target/release changes; header/vendor/bindings untouched).

**NFR declaration:** no runtime behavior/target NFR change; v2 contract gains 164 lines normative Phase 1 text, checker/gate run in sub-second; no new storage/CPU/stack impact; header/vendored/bindings remain byte-identical (no D171 alignment before P1-1). **Threat-model update:** no new runtime trust boundary; gate reads local files and writes only temp copies for C0 mutations; no secrets; D238 threat model remains E0-7.

**Rollback:** revert `scripts/contract-sync-check.py`, `scripts/gate-contract-sync.sh`, `tests/gates/fixtures/contract-sync/*`, remove appended v2 contract Phase 1 sections, revert `scripts/check.sh`/`scripts/gate-selftest.sh` wiring, ledger/slice row updates and doc sync; header/vendor/bindings untouched; previous 39-leg strict gate returns.

### Task E0-10.1: D242 runtime-limits contract and shared input fixture corpus

**Status:** implemented 2026-12-17 (Batch 1 first slice). D230 slice row is `slice:E0-10`.
D242 ruling remains `ruled-not-built` because B0-3 helpers and B0-2/P1-2/F1-3 product
hardening remain owed; this slice delivers the normative contract and shared fixture corpus.
No product code, header, binding or vendored file is changed.

**Files:**
- Create: `docs/contracts/runtime-limits-v1.md` (numbered LIM-001..LIM-039 table; trust classification; canonical path/confinement policy; strict schema/parser rules; fail-closed error categories/exit codes; fixture corpus contract)
- Create: `tests/fixtures/input-limits/cases.json` (74 shared cases covering all 39 LIM-### limits and 21 required matrix tags) and `README.md`
- Modify: `scripts/contract-sync-check.py` (validate runtime-limits anchors/table/error categories and fixture corpus; C0 self-test extended from 15 to 25 checks)
- Modify: `scripts/gate-contract-sync.sh` (required files include runtime-limits contract and fixture corpus)
- Modify: `tests/gates/fixtures/contract-sync/cases.json` (10 new negative mutations: missing anchor, duplicate/gap limit ID, missing error category, missing required tag, unknown limit, unknown error, duplicate case ID, invalid exit code, escaping setup path)
- Modify: `docs/traceability/ledger.json`, `docs/traceability.md` (regenerated), `docs/plans/v2-runtime/PLAN.md`, `.agents/memorys/status.md`, `docs/README.md`, `docs/architecture.md`, `README.md`

**Interfaces:**
- Consumes: D242/D229/D238/D247 rulings; `scripts/contract-sync-check.py`/`gate-contract-sync.sh`; existing contract docs; D236 ledger.
- Produces: `docs/contracts/runtime-limits-v1.md` normative contract with `LIM-001..LIM-039` and non-ABI `ODI_INPUT_ERR_*` categories; `tests/fixtures/input-limits/cases.json` schema/C0 corpus contract; contract-sync checks for runtime-limits anchors, contiguous unique limit IDs, complete 8-category set, required 21 tags, every limit referenced by a case, workspace-relative setup paths, reject/exit/abi rules; C0 negative mutations in contract-sync self-test.

- [x] Step 1: Write contract with numbered limits table (config/manifest/source/hex/image/JSON/YAML/DAP/CLI/sim/path/network/CSV/allocation), canonical path/no-follow/TOCTOU policy, strict parser rules and fail-closed error/exit mapping.
- [x] Step 2: Create shared fixture corpus JSON/README covering traversal/symlink/reparse/TOCTOU/absolute/drive-UNC/Unicode/case/oversize/overflow/schema/DAP/image/hex/ST/CLI/network/CSV cases; verify every LIM-### and required tag referenced.
- [x] Step 3: Extend `contract-sync-check.py` validation and C0 fixture mutations; observe all 25 negative/positive checks red then green, baseline validation green.
- [x] Step 4: Verify green: `python3 scripts/contract-sync-check.py --self-test` -> `ok (25 negative/positive checks)`; `python3 scripts/contract-sync-check.py` -> `ok (v1 projections synced; v2 phase-1 sections anchored; extension rule present)`; `bash scripts/gate-contract-sync.sh` green; `bash scripts/check.sh --strict` -> strict ok=40; i18n/doc-recon/traceability gates green.
- [x] Step 5: Update ledger D242 docs/slice:E0-10 implemented, regenerate traceability view, update plan task card/status/docs, commit with E0-10/D242 IDs; leave unrelated concurrent worktree changes untouched.

**Tier mapping (T0-T5):** T0 yes (contract-sync leg + i18n/doc-recon/traceability/memory-digest/ruling-evidence/strict gate); T1 yes (`python3 -m py_compile`, contract-sync baseline validation); T2 yes (contract-sync corpus schema/reference C0 mutations); T3-T5 NA (no runtime code, sanitizers/Miri/32-bit/target/release not applicable; B0-3/B0-2a/b/c/P1-2/F1-3 own implementation tests).

**NFR declaration:** no runtime/target NFR change; documents ~10 KiB and fixture corpus ~20 KiB, checker/gate sub-second; no product code/header/binding/vendor changes; D238 threat model (E0-7) will record the input trust boundaries defined here. **Threat-model update:** canonical path confinement, untrusted-input classification and fail-closed limits are now normative in `runtime-limits-v1.md`; threat-model link lands in E0-7.

**Rollback:** revert `docs/contracts/runtime-limits-v1.md`, `tests/fixtures/input-limits/*`, the contract-sync checker/gate validation additions and fixture cases, ledger/slice-row/doc updates; no runtime/data impact; previous 15-check contract-sync state returns.

### Task E0-7.1: D238 threat model, D247 verification baseline and hermetic/nightly tooling

**Status:** implemented 2026-12-17 (Batch 1 second slice after E0-10). D230 slice row is
`slice:E0-7`; D238 is marked implemented in the ledger; D247 remains `ruled-not-built`
because product fuzz/property targets, sanitizer/static/Miri/32-bit CI jobs and G3-3 heavy
campaigns remain owed. No product code, header, binding or vendored file is changed.

**Files:**
- Create: `docs/security/threat-model.md` (D238 v1: assets A1-A9; trust boundaries B1-B9; attacker capabilities AC-1..6 + assumptions AS-1..5; 26 STRIDE + ICS/OT threat rows mapping controls/rulings/gaps/residual risk/owner/disposition; lifecycle triggers; certification posture)
- Create: `docs/plans/v2-runtime/VERIFICATION.md` (D247: pinned tool/version matrix; T0-T5 exact commands/flags/skip-fail/sabotage proof; hermetic runner contract; deterministic/fault-injection harness; measured C coverage baseline 70.65% 195/276 + ratchet policy; fuzz/property conventions; TSan/helgrind decision; nightly/T4 skeleton; tool checksum/signature rules)
- Create: `scripts/run-hermetic.sh`, `scripts/hermetic-selftest.sh` (unique sandbox HOME/TMPDIR/XDG, fixed clock env, strace network-syscall detection, timeout -k 5, cleanup trap; 11 C0 probes: isolation/clock/cleanup normal+panic+timeout/network leak red)
- Create: `scripts/run-nightly-heavy.sh`, `.github/workflows/nightly.yml` (T4 job skeleton: pinned pixi provisioning; missing/mismatched pinned tools fail visibly; --check-tools predicate; G3-3 owns full campaigns)
- Create: `scripts/verification-baseline-check.py`, `scripts/gate-verification-baseline.sh`, `tests/gates/fixtures/verification-baseline/{cases.json,README.md}` (17 negative/positive C0 checks)
- Modify: `scripts/tool-matrix.env` (VERIFY_*_VERSION pins for cargo-llvm-cov/cargo-fuzz/cargo-mutants/cppcheck/clang-tidy/strace)
- Modify: `scripts/check.sh` (register `verification-baseline` leg), `scripts/gate-selftest.sh` (census includes `verification-baseline`)
- Modify: `scripts/gate-contract-sync.sh` (required files include runtime-limits contract/fixtures)
- Modify: `docs/traceability/ledger.json`, `docs/traceability.md` (regenerated), `docs/plans/v2-runtime/PLAN.md`, `.agents/memorys/status.md`, `docs/README.md`, `docs/architecture.md`, `README.md`, `docs/plans/README.md`, `docs/plans/product-roadmap/PLAN.md`, `docs/plans/sim-plant-steel/PLAN.md`

**Interfaces:**
- Consumes: D238/D242/D247/D235/D246/D229 rulings; E0-3 gate protocol/tool-matrix; E0-6 contract-sync; E0-10 runtime-limits contract; `.agents/memorys/decisions.md` D IDs.
- Produces: threat model review artifact + STRIDE/ICS-OT catalogue; verification baseline/tool matrix; `bash scripts/run-hermetic.sh -- <cmd>`; `bash scripts/run-nightly-heavy.sh --check-tools`; `python3 scripts/verification-baseline-check.py [--self-test]`; `bash scripts/gate-verification-baseline.sh` leg; nightly workflow skeleton.

- [x] Step 1: Write D238 threat model with all required assets/boundaries/capabilities/STRIDE+ICS-OT catalogue rows, D-ruling mapping, gaps/residual/owner/disposition, lifecycle triggers and certification posture; link from docs index/architecture.
- [x] Step 2: Write D247 VERIFICATION baseline with exact T0-T5 commands/flags, pinned tool versions, skip/fail behavior, measured C coverage baseline (`gcov` 8/8 tests, 70.65% = 195/276 lines; vm 73.63% / sched 50.00% / hal 0.00% / ring 95.65%), ratchet policy, hermetic/determinism/fuzz/TSan/nightly contracts.
- [x] Step 3: Implement hermetic runner/self-test and observe negative probes red (HOME/TMPDIR leak, network syscall, dirty cleanup) then green (11 probes); implement nightly skeleton/tool pins and verify missing tools fail visibly (rc=1).
- [x] Step 4: Implement verification-baseline checker/gate + 16 C0 mutation fixtures (17 checks), wire `verification-baseline` leg into check.sh/selftest census; verify `bash scripts/gate-verification-baseline.sh` green and `bash scripts/check.sh --strict` -> strict ok=41.
- [x] Step 5: Update ledger (D238 implemented, slice:E0-7 implemented, D247 docs pointer), regenerate traceability view, update task card/status/docs, commit with E0-7/D238/D247 IDs; leave unrelated concurrent worktree changes untouched.

**Tier mapping (T0-T5):** T0 yes (new gate leg + i18n/doc-recon/traceability/strict gate); T1 yes (`python3 -m py_compile`, shell syntax, hermetic self-test, baseline validation); T2 yes (tool-matrix pins and threat model D-ruling resolution); T3 yes (hermetic runner/self-test negative probes, coverage baseline measured); T4 yes (nightly/T4 job skeleton with visible fail when tools unprovisioned; G3-3 executes campaigns); T5 NA (E0-7 is not a release/publication slice; R1-5/R1-6 separate approval).

**NFR declaration:** non-production (D246 profile/evidence owed; unlock G3-1/G3-2); no runtime behavior or target NFR change; adds docs/scripts/workflow only, gate/self-tests sub-second plus ~1s timeout probe; no secrets/hardcoded hosts/ports; no product code/header/binding/vendor changes. **Threat-model update:** authoring this threat model is the D238 update; B1-B9 boundaries and TM-001..TM-026 record existing controls/gaps; E0-10 canonical path/limits policy linked.

**Rollback:** revert `docs/security/threat-model.md`, `docs/plans/v2-runtime/VERIFICATION.md`, hermetic/nightly scripts, `verification-baseline` checker/gate/fixtures, tool-matrix additions, check.sh/selftest wiring, ledger/doc updates; existing 40-leg strict gate baseline returns; no runtime/data impact.

### Task P1-3.1: N0/M0 scheduling contract freeze consistency gate

**Status:** implemented 2026-12-17 (Batch 1 final slice; unblocks profile-dependent Phase 2
slices). D230 slice row is `slice:P1-3`. D254-D257 rulings stay adopted/partially deferred
(4c deferred by D255; implementation of schedulers/native-block/validators remains in later
slices); this slice verifies and freezes the N0/M0 contract text and gate. No behavior code,
header, binding, vendored file or runtime implementation is changed.

**Files:**
- Create: `scripts/scheduling-contract-check.py` (stdlib checker; `--root`, `--self-test`)
- Create: `scripts/gate-scheduling-contract.sh` (protocol gate leg; fail-closed required files/tool)
- Create: `tests/gates/fixtures/scheduling-contract/{cases.json,README.md}` (16 negative mutations -> 17 C0 checks)
- Modify: `docs/contracts/opendiads-bc-v2.md` (N0/M0 owed section records P1-3 gate/C0, runtime-limits LIM-001..039 reference, remaining owed layout/validators/registry)
- Modify: `docs/contracts/deployment-config-v1.md` (section 6 records P1-3 gate/C0 + runtime-limits reference; remaining owed validators/projections/header)
- Modify: `docs/contracts/project-yaml-v1.md` (D257 scheduling/profile cross-reference already present, verified by gate)
- Modify: `docs/architecture.md` (scheduling section records P1-3 consistency gate; remaining header/layout/validators/tests owed)
- Modify: `scripts/check.sh` (register `scheduling-contract` leg), `scripts/gate-selftest.sh` (census includes `scheduling-contract`)
- Modify: `docs/traceability/ledger.json`, `docs/traceability.md` (regenerated), `docs/plans/v2-runtime/PLAN.md`, `.agents/memorys/status.md`, `docs/README.md`, `README.md`, `docs/plans/README.md`, `docs/plans/product-roadmap/PLAN.md`, `docs/plans/sim-plant-steel/PLAN.md`

**Interfaces:**
- Consumes: D254/D255/D256/D257/D204/D171/D230/D231; v2 contract N0/M0 section; deployment-config-v1; project-yaml-v1; architecture scheduling section; PLAN/ledger; E0-10 runtime-limits contract.
- Produces: contract checks for v2 profile model/4a-4b/4c deferred/native-block admission/0xD0-0xD9 error table/10-concern profile matrix; deployment-config schema owner/validation/error table; project-yaml D257 cross-reference; architecture scheduling anchors; PLAN/ledger slice row; forbidden-claim rejection (4c accepted/in-scope, unbounded U admitted, parallel schema accepted, implicit fallback/default accepted); `python3 scripts/scheduling-contract-check.py [--self-test]`; `bash scripts/gate-scheduling-contract.sh` leg.

- [x] Step 1: Verify/freeze N0/M0 contract sections in v2 contract/deployment-config/project-yaml/architecture; update stale owed text to reference P1-3 gate and E0-10 limits without inventing headers/layouts.
- [x] Step 2: Write C0 negative fixtures first: missing profile error ID, missing matrix row, 4c accepted claim, unbounded U admission, parallel scheduling schema accepted, implicit profile fallback/default accepted, missing D204 manifest profile anchor, worker_pool accepted, missing limits reference, missing cross-references, missing PLAN section.
- [x] Step 3: Implement scheduling-contract checker/gate; observe 17 negative/positive checks red then green and baseline validation green.
- [x] Step 4: Wire `scheduling-contract` leg into check.sh and selftest census; verify `bash scripts/gate-scheduling-contract.sh` green and `bash scripts/check.sh --strict` -> strict ok=42; docs/i18n/traceability gates green.
- [x] Step 5: Update ledger slice:P1-3 implemented (rulings/deps/impl/tests/evidence/docs), regenerate traceability view, update task card/status/docs, commit with P1-3/D254-D257 IDs; leave unrelated concurrent worktree changes untouched.

**Tier mapping (T0-T5):** T0 yes (scheduling-contract leg + i18n/doc-recon/traceability/memory-digest/ruling-evidence/strict gate); T1 yes (`python3 -m py_compile`, shell syntax, baseline validation); T2 yes (16 contract/plan/architecture negative mutations + baseline); T3 yes (C0 self-test proof recorded; no runtime code to sanitize/32-bit/fuzz); T4 NA (docs/contract gate only; G3-3 owns heavy campaigns); T5 NA (not a release slice).

**NFR declaration:** non-production (D246 profile/evidence owed; unlock G3-1/G3-2); no runtime behavior/target NFR change; docs/scripts only, checker/gate sub-second; no product code/header/binding/vendor changes. **Threat-model update:** TM-009/TM-022 profile/manifest misconfiguration controls now cite the landed P1-3 N0/M0 consistency gate; remaining profile/validator gaps stay tracked to C1-13..19/D2-1/D2-6.

**Rollback:** revert scheduling-contract checker/gate/fixtures, N0/M0 owed-text edits, check.sh/selftest wiring, ledger/doc updates; contracts return to prior freeze text (gate removed); no runtime/data impact; previous 41-leg strict gate baseline returns.

## Appendix A: Expert Panel Review Record

### Review scope, criteria and execution

- Artifact under review: `docs/plans/v2-runtime/PLAN.md` (draft revision 1, 2026-12-17).
- Scope: automated test/acceptance coverage, slice completeness, dependency/DAG correctness,
  authority/constraint compliance, honesty of evidence/ownership, actionability.
- Shared acceptance criteria:
  1. Every D251-required slice field (ID, deps, rulings/contract, owner+backup/reviewer,
     scope, DoD/acceptance/evidence, rollback, D230 linkage) present and consistent.
  2. Automated test/acceptance maps every phase/slice to D247 tiers/T0-T5 with explicit
     commands/evidence and C0 negative/fail-closed rules; no fake-green path.
  3. Dependency order/phase gates coherent with D157-D251; no slice implements unconsolidated
     contract values; no big-bang/scope leak.
  4. Security/safety/privacy/input/NFR/docs/contract/lockstep obligations inside slice DoD and
     phase exits, not deferred to the end.
  5. An engineer/agent can execute an authorized slice from the plan and verify done honestly;
     ownership/backup disclosure and release/approval boundaries explicit.
- Roster (5 roles, maximum cap): Correctness reviewer (`CORR`), Evidence reviewer/devil's
  advocate (`EVID`), Verification/testability lens (`VERIF`), Security/safety lens (`SEC`),
  Delivery/governance lens (`GOV`).
- Execution track: **parallel**, five fresh-context independent reviewer subagents (read-only;
  no shared draft; each froze conclusions then lead merge). No role saw another role's draft
  before merge.
- Verdict: **changes required** on draft rev 1; all Blocking/High and Medium findings were
  dispositioned in rev 2; lower-priority items noted below. No substantive disagreement remains
  on fixes; residual gaps/risks are listed after the table.

### Findings and dispositions

| ID | Role | Sev | Finding summary | Disposition in rev 2 |
|---|---|---|---|---|
| CORR-1 | Correctness | Blocking | No slice owned v2 task scheduler/task table/task execution model/`odi_task_state`; D218/D216 lost | Added C1-13 (scheduler/task table/model) and C1-14 (`odi_task_state`/STUCK/STARVED/authority); wired deps into F1-2, D2-6/7, G3-1, Phase 2 exit |
| CORR-2 | Correctness | High | D192 caps/D193 bus-table load parameters had no owning slice; W1 load ABI unspecified against settled rulings | Added D192/D193 load-parameter contract to E0-6 and ABI/layout/negative tests to P1-1/W1; added C1-6 full bus manifest validator and C1-10 caps/RAM budget enforcement |
| CORR-3 | Correctness | High | P1-2 required D242 path/limit checks while owning slice F1-3 depended on P1-2 (reverse dependency) | Added E0-10 contract + B0-3 shared limits/path helper before W1; P1-2 consumes B0-3; F1-3 owns extended CLI/schema examples, not central helper; dependency order fixed |
| CORR-4 | Correctness | High | Warm update omitted mandatory gateway/audit dependencies (D206/D207) | Split warm update into D2-6 prepare and D2-7 commit; D2-7 depends D2-6, D2-3 audit, D2-4 safety-stop, D1-1; D2-6 depends D2-2/D2-3/D2-4/D2-1 |
| CORR-5 | Correctness | High | D239 security contract ordering implicit/cycle; D212 fencing duplicated between C1-3 and D2-1 | Added E0-9 D239 contract/key-profiled slice before D2-1/D2-2/D2-5; D2-1 is sole owner of D212 boot/reset token fencing; C1-8 consumes hooks only |
| CORR-6 | Correctness | High | D247 tier gaps per slice; release could bypass T4/nightly/target safety evidence | Added per-slice tier matrix (all IDs mapped), mandatory fuzz/property/T3 for parsers/DAP/config/compiler, E0-7 T4 provisioning, G3-1/G3-2/G3-3 T4/target evidence, R1-5 requires all T4/target evidence green with no production waiver (D253; preview R1-7 separate) |
| CORR-7 | Correctness | High | D1-1 omitted fail-closed refusal of real outputs and non-production labeling of mock evidence | D1-1 now tests port-without-supervisor/failing-self-test refuses real outputs; labels mock evidence non-production; production real-output claim gated by G3-2 target/HIL |
| CORR-8 | Correctness | High | D243/D248/D249 packaging obligations lacked owning slices/phase exits | Added E0-12 (D248), E0-13 (D243), expanded R1-2 with CMake install/export/find_package + crate metadata/URLs/license; release gates include them |
| CORR-9 | Correctness | Medium | E0-5/E0-6 cycle; B0 RTE changes omitted D237 pin/vendor/lockstep updates | E0-6 -> E0-5 ordered; B0-1/B0-2a/b/c scope/acceptance/rollback include coordinated RTE commit/pin/vendor/lockstep update and maintainer approval |
| CORR-10 | Correctness | Medium | Fixed `/tmp/opendiads-test.txt` contradicted hermetic unique-temp requirement | All commands/templates use unique `RUN_DIR="$(mktemp -d)"` with cleanup on normal/panic; evidence path recorded |
| SEC-1 | Security | High | D239 normative security contract had no owning slice/file | Added E0-9 contract slice (`docs/contracts/security-key-session-v1.md` proposed) with contract-sync coverage; D2-1/D2-2/D2-5/D2-7/F1-1/R1-4 consume it |
| SEC-2 | Security | High | Production key provisioning/protected storage deferred without owner/unlock | Added D2-5 production key provisioning/protected-storage/simulation-mode slice; release/production claims require D2-5 + G3-2 evidence; explicit approval for production key issuance |
| SEC-3 | Security | High | D242 central limits table/canonical path helper owned too late/split across slices | Added E0-10 contract/fixtures + B0-3 shared Rust/C helpers before P1-2; P1-2/C1-6/C1-9/C1-10/D2-2/F1-3 depend on it; F1-3 only extends CLI schema/examples |
| SEC-4 | Security | High | D245 supervisor independence could not be accepted on mock alone; D2-1 dependency ambiguous | D2-1 now depends D1-1/E0-9/P1-1 explicitly; D1-1 mock labelled non-production; fail-closed refusal tests added; G3-2 target/HIL required before production real-output claim; Phase 3 exit records non-production/deferred otherwise |
| SEC-5 | Security | Medium | Threat model lifecycle updates absent from later phase gates | Added threat-model review/update to Phase 4/5/6 exits, G2-2/G2-3*/G3-2/G3-3/R1-4/R1-5 and DoD |
| SEC-6 | Security | Medium | D2-3 acceptance omitted constant-time comparison, crypto strength profiles, simulation marker, maintained-library inventory, dump/secret leak scans | Added to D2-2 (gateway/key-session) and D2-5 acceptance; E0-9 contract captures requirements; leak scans cover ring/log/export/dumps/snapshots |
| SEC-7 | Security | Medium | D240 acceptance omitted local stop-only surface, unauthenticated remote stop rejection, in-flight cancellation | Added explicit tests to D2-4 and D2-6/D2-7 (stop cancels force/boot/update staging/commit); audit alarm/reconciliation in D2-3/D2-4 |
| SEC-8 | Security | Medium | D241 shared scrubber/endpoint policy ownership diffused and tests missing | Added E0-11 data classification/scrubber/endpoint policy/fixtures; D2-8 implementation slice; F1-1/F1-2/F1-3 consume; retention/deletion/ACL/resource-exhaustion/override-marker tests added |
| SEC-9 | Security | Medium | Supply-chain/tool-integrity controls vague/deferred too late | E0-3/E0-7 require checksum/signature verification for provisioned tools/downloads; G2-3*/G3-2/R1-4 acceptance made mandatory; production signing keys behind D2-5/separate approval |
| SEC-10 | Security | Low | Security exit-gate severity scale undefined | Added explicit Blocking/High/Medium/Low/Nit/FYI severity scale and waiver rule in section 11 |
| VERIF-1 | Verification | High | D247 per-change T3 tiers had no executable commands/tool provisioning/version pins | E0-7 owns `VERIFICATION.md` pinning exact commands/flags/tool versions; T3 table now gives concrete invocation shapes flagged planned E0-7; missing tier skip/fail rules explicit |
| VERIF-2 | Verification | High | T0 commit-shape command broken bare; check.sh skip-tolerant was cited as strict | T0 uses `git log -1 --format=%B \| bash scripts/check-commit-shape.sh`/hook; E0-3 defines strict `check.sh --strict` nonzero on skip; pre-E0-3 skip-green explicitly not strict evidence |
| VERIF-3 | Verification | High | Coverage measurement/judgement/ratchet absent from per-change tiers/DoD | Added T3 coverage commands/artifacts (E0-7), baseline/ratchet, coverage-judged field in DoD/template, critical-path judgement per slice class, G3-3 ratchet report |
| VERIF-4 | Verification | Medium/High | Slice/phase tier mapping and acceptance oracles prose-only; T5 missing from template | Added per-slice tier matrix covering every slice ID T0-T5; task-card authorization gate requires exact commands/test names/oracles/error codes/outputs; template includes T5 and NA reasons |
| VERIF-5 | Verification | Medium | Concurrency/fault-injection determinism/harness/flake policy unspecified | Added determinism policy: seam hook/barrier/virtual clock/seeded replay/iteration/timeouts; TSan/helgrind decision in E0-7; flake quarantine/reproduction rule; consumers named |
| VERIF-6 | Verification | Medium | Fuzz/property missing on D2-3/F1-3 parser/security surfaces | Added fuzz-smoke/property acceptance to D2-2/D2-5/F1-2/F1-3/G2-2/G2-3*/G3-3; Review Focus owners updated |
| VERIF-7 | Verification | Medium | RTE standalone `bash check.sh` only legacy 3 legs cited as broad evidence | T1 labels current RTE check as v1 baseline; E0-5 owns extending RTE harness/gate v2/negative/ctest/sanitizer/32-bit hooks; slice task cards specify RTE commands |
| VERIF-8 | Verification | Low/Medium | Hermetic runner/clock/temp isolation no owner/command | E0-7 owns `scripts/run-hermetic.sh` with unique HOME/network/clock cleanup; referenced by T3/P1-2/F1-3/B0-3 acceptance |
| EVID-1 | Evidence | High | Slice acceptance mostly prose, not runnable commands/tests | Added task-card authorization gate with mandatory exact Files/Interfaces/test names/commands/expected outputs/codes/C0 sabotage before any slice; per-slice tier matrix; Phase 0 concrete commands improved |
| EVID-2 | Evidence | High | W1 acceptance unverifiable assertions and backward dependency on later slices | Named fixtures (`examples/v2-minimal`, `expected-signals.txt`, `invalid/*`, minimal ring fixture); removed F1-3 ownership inversion via B0-3; minimal ring/error contract subset moved to E0-6/P1-1; exact oracle/field rules stated |
| EVID-3 | Evidence | High | Contract ownership inversion P1-2 vs E0-6/C1-4/F1-1 | E0-6 now owns minimal D186/D225 ring subset, D202 error/type/constant subset, D192/D193 load parameters; P1-1 freezes them; later slices extend only and cannot redefine |
| EVID-4 | Evidence | High | Conditional `?` dependencies/cycle/contradictory parallel claims | E0-6 -> E0-5 ordered; all `?`/partial/conditional deps removed and explicit IDs assigned; parallel rule restricted to green-dependency slices; DAG redrawn |
| EVID-5 | Evidence | High | Provenance gate skip-exit-0 was normalized as green | T0 no longer qualifies provenance; E0-13 owns fail-closed provenance manifest/gate and C0 negative; D235 aggregator rejects skip/fail-closed requirement |
| EVID-6 | Evidence | High | T4/nightly/mutation/HIL/coverage ratchet had no owning slice/commands | E0-7 provisions T4 jobs/coverage/mutation tooling; G3-3 owns nightly long fuzz/mutation/matrix/soak/coverage ratchet; G3-2 owns target/HIL; R1-5 requires all evidence green with no production waiver (D253; preview R1-7 separate) |
| EVID-7 | Evidence | Medium | D248 doc/context budget obligations unowned | Added E0-12 covering 64KiB budget, status cap, decisions chunks/master index/D230 index, dedup/split, skills/rules pruning, size/freshness gates + C0 negatives |
| EVID-8 | Evidence | Medium | Per-slice NFR obligations deferred to G3-1 | Added NFR declaration rule + DoD/template field; slices default non-production with unlock until G3-1/G3-2 measured evidence; phase exits verify declaration |
| EVID-9 | Evidence | Medium | Release gate/R1-5 boundary and v1 cleanup trigger ambiguous | Split R1-5 pre-publication dry-run/negative gate and R1-6 actual publication; R1-1 objective trigger predicate/command depends G3-1; R1-5 requires R1-1; explicit approval record template added |
| EVID-10 | Evidence | Medium | Production key storage/simulation mode unowned across D2-1/D2-3 | Added E0-9 contract + D2-5 production key storage/simulation-mode slice; D2-1/D2-2 tests reject production software-only keys; release/production claims require D2-5 |
| GOV-1 | Governance | High | Mega-slices violated D251 small-batch rule | Split C1-* into 14 small slices, D2-* into 8 slices (plus D1-1), B0-2 into B0-2a/b/c plus B0-3, G2-2 into framework + G2-3a/b/c profile slices, G3-2 into G3-2/G3-3; each has its own ledger row/rollback |
| GOV-2 | Governance | High | Dependency cycle E0-5/E0-6, prose/conditional deps and contract-first conflict | Fixed E0-6 -> E0-5 ordering; resolved all conditional/prose deps to explicit IDs; D239/D242 contracts precede consumers; DAG/parallel rule updated |
| GOV-3 | Governance | High | D243/D248 horizontal obligations unowned/incomplete | Added E0-12 (D248) and E0-13 (D243) with scope/acceptance/rollback/ledger/phase exit evidence and C0 negatives |
| GOV-4 | Governance | Medium/High | `D230:<slice-id>` rows mismatched D230 schema; slices could run before ledger | E0-2 now defines/validates ruling rows + slice rows (`slice:<id>` fields); all slices require E0-2 slice row before acceptance; DoD/Global Constraints updated |
| GOV-5 | Governance | High | Per-slice D247 tiers/commands/evidence incomplete, T4 ungoverned | Added full per-slice tier matrix (T0-T5 incl NA reasons), E0-7 `VERIFICATION.md`, G3-3 T4 owner, mandatory T4 all-green evidence at release, no production waiver (D253; preview R1-7 separate), task-card gate; self-review record in Appendix A |
| GOV-6 | Governance | Medium | R1-1 cleanup trigger ambiguous/contradicted first-mainline-gate trigger | Defined objective predicate = P1-2 simulator + G3-1 steel/Renode same-v2-image gate; R1-1 depends G3-1 and before R1-5; named `gate-v1-cleanup-trigger.sh` command + stale-v1 negative proof |
| GOV-7 | Governance | Medium | Reviewer matrix inconsistent; backup/continuity/periodic review under-defined | Corrected section 2 class mapping to match slices (R1-1 R-G/R-E; R1-4/R1-5/R1-6 R-G/R-S/R-E); clarified AI reviewers are not backup owners; disclosure/continuity pause + periodic reconciliation cadence added; missing risks added |
| GOV-8 | Governance | Medium | Phase 6 sequencing contradicted parallel deps; D249 checklist items omitted; release approval record absent | R1-2/R1-4 explicitly marked parallel from Phase 0/after deps; D249 items enumerated incl CMake/metadata/URLs; R1-5/R1-6 split with release approval record template and checklist |
| GOV-9 | Governance | Low | Cross-ref slip "section 4" vs section 2; stale snapshot framing; no self-review record | Fixed status card reference/baseline caveat; added pre-panel self-review record below and rev 2 review record |

### Pre-panel self-review record (writing-plans checks)

- Spec coverage: all D251 phases/enablers/rules mapped to slices and acceptance; panel identified
  missing scheduler/task-state, D192/D193, D239/D242/D243/D248/D249 ownership — fixed in rev 2.
- Step scan/task-card rule: plan-level slices intentionally defer exact TDD task cards to the
  authorization gate; rev 2 makes the task-card gate mandatory before authorization and adds
  exact command/oracle requirements, per-slice tier matrix and concrete commands where existing.
- Type/dependency consistency: dependency cycles/conditional edges/`?` found by panel — fixed in
  rev 2; every slice has explicit deps, owner/reviewer class, tiers, rollback and ledger key.
- Review Focus coverage: five failure classes each have owning slices and named negative/fuzz/
  fault-injection tests; owners updated to include D2-2/D2-5/early input slices.
- Proportion: plan is a delivery/governance DAG plan, not a code transcript; implementation task
  cards are required per slice at authorization, keeping this document a plan rather than code.

### Residual gaps, accepted risks and verification status after rev 2

- **Human backup/key-custody continuity (D252):** still absent by fact for Phase 0-2 and
  non-production development; disclosed and treated as an accepted risk with pause rule. Before
  D2-5 production key issuance/custody and R1-6 public release publication a named human
  backup/key-custody deputy and recorded dual-control approval/recovery procedure are
  mandatory; without them the project stops at non-production. If a human backup is named,
  plan amendment records person and trigger scope.
- **Exact per-slice task cards/commands/test names:** plan-level acceptance now requires the
  authorization gate to append reviewed task cards with exact commands/test names/oracles/
  expected codes before any slice starts; until then slices are not authorized. E0-7 pins tool
  matrix/commands/exclusions. This is an intentional owed step, not a waiver.
- **Unimplemented contracts/ledger/gates:** E0-* and phase prerequisites remain owed and require
  explicit per-slice approval; no code/script/contract body changed with this plan.
- **Tool/environment availability:** actual provisioning/availability of sanitizers, Miri,
  32-bit toolchains, Renode, mutation/fuzz tools remains to be proven by E0-7/E0-3 evidence;
  plan requires visible fail/skip until proven.
- **Panel process note:** parallel fresh-context subagents were used for the five roles; this
  record summarizes their frozen findings and dispositions; no substantive disagreement remains
  on acceptance of rev 2, subject to the residual task-card/contract/evidence prerequisites
  above. Re-review is recommended after E0-* tooling and before any code batch authorization.
- **Post-panel adjudication 1 (2026-12-17):** user adjudicated Adjudication 1 of 2 as C ->
  minted D252; plan sections 1/2, D2-5, R1-4/R1-6, release template, risk register and
  residual risks updated. Adjudication 2 (release waiver policy) was adjudicated C -> minted D253; R1-5/R1-6 now
  have a hard no-waiver production gate and R1-7 is the separate labeled non-production
  preview channel; release template/risk/gates/tier matrix updated.

### Post-panel scheduling adjudications (D254-D257, 2026-12-17)

User-adjudicated one by one (4/4 closed; no new adjudication items remain):

| # | Adjudication | Result | Ruling/commit | Key note |
|---|---|---|---|---|
| 1 | Execution profile model | A | D254 `c6cb85a` | one logical model; Profile U unified core scheduler mainline, Profile P explicitly preserves D135; profile per VM in D204 manifest; fail-closed/no implicit switch |
| 2 | Multi-VM host composition scope | B | D255 `888b174` | 4a dedicated thread per VM/core + 4b shared cooperative thread adopted; 4c worker-pool leases deferred with explicit unlock/provider extension |
| 3 | U native-block admission | A | D256 `3ec9358` | trusted bounded/non-blocking/cooperative-checkpoint metadata validated against image/build registry + RTA; violations fail closed 0xD5-0xD9; unbounded only P or declared non-hard-RT with outer-watchdog dependency |
| 4 | Deployment/config schema ownership | A | D257 `2a314a4` | platform.yaml/deployment.yaml schema owner (backlog L/H) owns fields (normative section `docs/contracts/deployment-config-v1.md`); D204 manifest carries per-VM profile; no parallel scheduling YAML schema; D242 validation |

Write-back: plan rev 5 integrates all four rulings into sections 1/2/3/4-10/11/12/13,
`docs/contracts/opendiads-bc-v2.md`, `docs/contracts/deployment-config-v1.md`,
`docs/architecture.md`, runtime/module READMEs, plans/docs indexes, and status/decision
notes. N0/M0 contract text freeze is recorded; P1-3 gate/C0 negative fixtures/task cards/
ledger rows remain owed with explicit code/script approval. Not entered as new adjudication:
all other review findings are mechanical application of D254-D257; 4c worker pool, N3 OS
target unlock, N5 D166 multi-core activation and actual release/publication remain deferred
with explicit unlock conditions. Queue exhausted: no remaining real-discretion items in this
scheduling review.
