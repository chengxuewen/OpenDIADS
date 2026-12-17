# OpenDIADS threat model (D238, E0-7)

> Status: **versioned engineering threat model, v1, 2026-12-17 (D238/E0-7).** This document
> is an engineering security artifact, not a conformance, certification or safety-assessment
> claim. It records assets, trust boundaries and data flows, attacker capabilities and trust
> assumptions, the STRIDE + ICS/OT threat catalogue, existing controls/rulings, known gaps,
> residual risk, owners, follow-up dispositions, out-of-scope assumptions, and review
> triggers. Certification-grade IEC 62443 / IEC 61508 / ISO 13849 assessment remains
> deferred until a real certification/audit need exists.
>
> Normative input policy is in
> [`../contracts/runtime-limits-v1.md`](../contracts/runtime-limits-v1.md) (D242/E0-10);
> verification tooling/tier commands are in
> [`../plans/v2-runtime/VERIFICATION.md`](../plans/v2-runtime/VERIFICATION.md) (D247/E0-7);
> delivery slices and ledger rows are in
> [`../plans/v2-runtime/PLAN.md`](../plans/v2-runtime/PLAN.md) and
> [`../traceability/ledger.json`](../traceability/ledger.json).

## 1. Scope and version

| Field | Value |
|---|---|
| Version | 1 (2026-12-17) |
| Owner / reviewer | maintainer (accountable) / security reviewer `R-S`, reviewer `R-G`/`R-E`/`R-T` |
| Scope | main repo toolchain (ST/bytecode/compiler/CLI/DAP), RTE C89 core, generated/vendored artifacts, host extensions, update/boot/storage chain, diagnostics/export, hardware safety supervision boundary, developer/supply-chain tooling |
| Status | ruled and authored (D238); controls listed as existing are committed code/gates, controls marked owed are named slices |
| Authority | D238 ruling; linked D-rulings are normative; this model is informative for implementation design and becomes the review checklist for trust-boundary changes |

Trust boundaries and controls are updated when architecture or a trust boundary changes. A
change touching any surface in section 3 updates this document or records why no change is
needed.

## 2. Assets

| ID | Asset | Impact if compromised | Primary rulings |
|---|---|---|---|
| A1 | Safety outputs and process safety (real outputs, stop behavior) | physical harm, uncontrolled actuator/machine state, loss of process safety | D210, D211, D240, D245 |
| A2 | Program/image integrity (ST sources, v1/v2 images, bytecode, constants/tables) | wrong control logic, arbitrary execution, silent process corruption | D204, D224, D229, D231, D232 |
| A3 | Force/stop/debug authority (force masks, pause/breakpoint, stop/restart, online writes) | unauthorized override of outputs or diagnostics, bypassed safety stop | D191, D207, D210, D219, D240 |
| A4 | Boot token, reset cause, keys and audit integrity | replay across reset, stale force reuse, forged audit, downgrade | D167, D197, D205, D206, D207, D212, D239 |
| A5 | Configuration/deployment manifests (`project.yaml`, `sim.yaml`, `platform.yaml`, `deployment.yaml`, signed D204 manifest, bus manifest) | path escape, malicious topology, profile downgrade, wrong deployment binding | D31, D40, D193, D204, D242, D257 |
| A6 | Diagnostic, telemetry and process data (ring records, logs, exports, DAP data, panel data) | disclosure of process/IP/secret/PII data, false operational picture | D186, D207, D225, D241 |
| A7 | Supply-chain artifacts (dependencies, tool downloads, vendored C89, generated bindings, licenses/attribution) | trojaned tool/dependency, drift between contract/header/bindings, license violation | D228, D229, D235, D237, D249 |
| A8 | Availability, timing and resource budget (controller tick, task progress, RAM/stack, bus, host service) | denial of service, missed hard-RT deadline, OOM, stalled safety stop | D196, D203, D242, D246, D247 |
| A9 | Operator/developer workstation and repository data outside the project root | local file exposure/overwrite, credential leakage via paths/logs | D241, D242 |

## 3. Trust boundaries and data flows

```text
[untrusted project/config/sim files] --(B1)--> [CLI/compiler/sim host]
[.hex/v2 images and manifests]        --(B2)--> [loaders/validators] -> [C89 RTE core]
[local CLI/DAP clients]               --(B3)--> [host/DAP adapter] -> [RTE core]
[future IPC/WebSocket/Prometheus/Panel]--(B4)--> [gateway/transport] -> [host/RTE]
[host/runtime/RTE core]               --(B5)--> [bus/field I/O and shared signals]
[host/update/storage chain]           --(B6)--> [boot container/storage/key store]
[RTE/host]                            --(B7)--> [hardware safety supervisor] -> safe outputs
[RTE/host/diagnostics]                --(B8)--> [ring/log/export/DAP/panel/network sink]
[developer/supply-chain tooling]      --(B9)--> [repository, tools, dependencies, CI]
```

| Boundary | Untrusted/trusted flow | Assumed trust state | Entry controls and rulings | Known owed implementation |
|---|---|---|---|---|
| B1 project/config/sim files | project directories, ST sources, `project.yaml`, `sim.yaml`, `platform.yaml`, `deployment.yaml`, CSV/YAML/JSON imports into CLI/compiler/sim | untrusted until validated at boundary (D242) | D31/D40/D66/D242/E0-10 limits/path contract; D242 strict schema rules; B0-2c/B0-3 fix committed defects | B0-2c/B0-3 canonical path/limit/parser helpers and negative/fuzz tests |
| B2 `.hex`/v2 images and manifests | image/hex bytes and D204 manifest/signature into loader/boot | untrusted bytes; trust only after validation/signature; unsigned only explicit non-prod mode | D167/D201/D204/D224/D229/D231/D232; D242 loaders/limits; E0-10 LIM-009..LIM-017; loader parity | B0-2a loader bounds/parity; P1-1/P1-2 v2 load; D2-1/D2-6 manifest verification |
| B3 local CLI/DAP clients | arguments, requests, launch/attach paths, debug/force/stop commands into host/DAP adapter | untrusted client; DAP local transport is not authentication | D34/D191/D219/D238/D239/D242; E0-10 path/frame limits | B0-2b DAP frame/launch fixes; D2-2 gateway/key-session; F1-2 debug API expansion |
| B4 future IPC/WebSocket/Prometheus/Panel surfaces | network frames, metrics scrapes, panel actions into gateway/host | untrusted network client; default off/loopback; non-loopback requires auth+TLS(+mTLS)+limits | D191/D238/D239/D240/D241 | D2-2 gateway, D2-8 privacy/endpoints, F1-1/F1-2/F1-3 |
| B5 host/runtime/RTE core and bus/field I/O | host calls, shared signals, bus slots, field data into RTE/plants | core trusts validated state only; bus/device data is untrusted until protocol/status checks | D78/D140/D143/D154/D173/D193/D214/D215; D242 bus limits; D239 replay/binding | C1-1/C1-6 bus/table/validator, C1-5 I/O, P1-2 minimal W1, G2-2/G2-3 adapters |
| B6 boot/update/storage chain | images/manifests/config into boot storage, update prepare/commit/rollback, key store | boot chain trusted only after D167/D204/D206 verification; storage is not trusted for integrity | D167/D197/D204/D205/D206/D208/D209/D212/D239/D257 | D2-1 boot/anti-rollback, D2-5 key storage, D2-6/D2-7 update slices |
| B7 hardware safety supervisor | heartbeat/timeout/safe-output control between host/CPU and independent supervisor | supervisor is the last-resort trusted element; host hooks are early trigger only | D148/D179/D210/D211/D245/D256 | D2-4 safety-stop/local-stop, D2-1, G3-2 real-output evidence |
| B8 diagnostics/export/logs | ring/log/export/MCAP/CSV/DAP/panel/network diagnostic data out | diagnostic data untrusted for privilege evidence; privileged audit is separate and tamper-evident | D186/D207/D225/D241/E0-11 privacy/redaction; D35/D156 ring model | F1-1 ring/timeline, D2-3 privileged audit, D2-8 scrubbers/endpoints, F1-2/F1-3 surfaces |
| B9 developer/supply-chain tooling | tool downloads, dependencies, actions, vendored/generated artifacts into repo/CI | downloaded tools/deps untrusted until checksum/signature verified; generated layers not hand-edited | D228/D229/D235/D236/D237/D249/E0-3 pinned pixi sha256/action SHAs + pixi.lock; D243/D248 docs/context rules | E0-5 lockstep, E0-8 license/attribution, E0-13 provenance manifest, R1-4 SBOM/signing/provenance |

## 4. Attacker capabilities and trust assumptions

| ID | Capability / assumption | Description | Consequence for design |
|---|---|---|---|
| AC-1 | Local unprivileged user | can read/write allowed project files, invoke CLI/DAP, create symlinks/reparse points, race paths; no root/OS admin assumed in scope | path confinement/no-follow/TOCTOU checks and sanitized errors are mandatory (D242/D241) |
| AC-2 | Malicious/corrupt image or manifest | can supply crafted `.hex`/v2 bytes, oversized/truncated sections, bad checksum, bogus profile/manifest metadata | loaders validate before allocation/arm; C/Rust parity; fail-closed D202 errors (D242/D229/D204) |
| AC-3 | Untrusted project checkout | repository/archive can contain traversal names, symlinks, duplicate/unknown YAML keys, Unicode/case tricks, huge files | strict allowlist schemas, canonical grammar and limits before I/O/allocation (D242/E0-10) |
| AC-4 | Unauthenticated local/network client | can send malformed/oversized DAP/JSON/IPC/WebSocket/Prometheus/Panel requests | frame/depth/limit checks, default-off/loopback, auth+TLS+limits outside loopback (D241/D242/D239) |
| AC-5 | Tampered update/tool download | can substitute image, manifest, tool binary or dependency/action version | D167/D204/D206 signature/anti-rollback; pinned checksums/SHAs/lockfile; fail-closed provenance (D235/D249/D167) |
| AC-6 | Same-host/bus attacker | can observe/replay shared signals/bus frames, spoof device status or inject replayed commands | explicit handshakes/seqlocks/snapshots, nonce/freshness/binding, device/manifest authentication (D140/D154/D239/D193) |
| AS-1 | Local OS user privilege is not file trust | D242 explicitly rejects trusting files because an OS user can write them | all file/config/image inputs remain untrusted at boundary |
| AS-2 | Host/runtime state trusted only after validation | parsed/validated config, loaded image, control block and task state become trusted only after boundary checks | validation precedes use/arming/execution; failed validation leaves unarmed state |
| AS-3 | Hardware root of trust and safety supervisor assumed present for production real outputs | production real-output claims require D167 root of trust and D211/D245 supervisor; simulation/mock evidence is non-production | production safety claims blocked until G3-1/G3-2 evidence (D253) |
| AS-4 | No hostile OS/admin kernel compromise in scope | kernel/privileged attacker compromise is out of scope for this engineering model | defensive checks assume an untrusted unprivileged user/client, not a compromised kernel |
| AS-5 | Network services are off by default until implemented with D241 defaults | future IPC/WebSocket/Prometheus/Panel surfaces must land default-off/loopback first | no implicit exposure before D2-8/F1-1/F1-2/F1-3 acceptance |

## 5. Threat catalogue (STRIDE + ICS/OT)

Each entry maps a threat to assets/boundary, existing controls/rulings, known gaps, residual
risk, owner and a follow-up disposition (slice or accepted residual risk). Categories use
STRIDE (Spoofing, Tampering, Repudiation, Information disclosure, Denial of service,
Elevation of privilege) plus ICS/OT concerns (Safety, Availability, Physical, Supply chain).

| ID | STRIDE / ICS-OT | Threat scenario | Boundary / assets | Existing controls / rulings | Known gaps | Residual risk | Owner | Disposition / follow-up |
|---|---|---|---|---|---|---|---|---|
| TM-001 | Tampering / Elevation of privilege | Project/config path traversal, absolute/drive/UNC path, symlink/reparse or TOCTOU escape lets untrusted checkout read/write outside workspace | B1, A2/A9 | D242 policy; E0-10 `runtime-limits-v1.md` path grammar/limits and shared corpus; D31 relative paths | committed `manifest.rs` checks only `/` segments; canonical helper not landed | High until B0-3/B0-2c | maintainer / R-S,R-C | B0-3 canonical helper; B0-2c CLI/project/sim fixtures; P1-2 path checks |
| TM-002 | Tampering / Denial of service | Malformed/oversized config, YAML/JSON/CSV/ST input causes panic, unchecked cast, OOM or partial write | B1, A2/A8/A9 | D242 strict schemas/check limits; E0-10 LIM-001..LIM-008/LIM-018..LIM-038 corpus | committed `simconf.rs`/`plant.rs` casts/OOM and ST lexer swallow-error defects open | High until B0-2b/B0-2c | maintainer / R-S,R-T | B0-3 limits/helpers; B0-2b/b2c fixes + fuzz-smoke/property tests |
| TM-003 | Tampering / Safety | Crafted/oversized/truncated image or bad checksum/index bypasses loader validation, wraps PC/code or arms malformed state | B2, A1/A2 | D224/D231/D232/D242; D159 cap/D184 checksum/D202 errors; E0-10 LIM-009..LIM-017; E0-6 contract anchors | C loader >65535 accept and missing checksum rules; Rust/C parity gaps | High until B0-2a/P1-2 | maintainer / R-C,R-T | B0-2a loader bounds/parity; P1-1/P1-2 v2 loader + negative fixtures + ASan/UBSan/32-bit |
| TM-004 | Tampering | Unsigned or tampered image/manifest is loaded as if production-trusted | B2/B6, A2/A4 | D167/D204/D257 signed manifest/trust chain; D231 unsigned only explicit non-prod mode | D2-1/D2-6 verifier/boot chain not built; unsigned-mode marker enforcement owed | Medium (non-production until D2-1) | maintainer / R-S | D2-1/D2-6/D2-7; G3-2 production evidence |
| TM-005 | Spoofing / Tampering | DAP/JSON frame `Content-Length` overflow/UTF-8 panic or arbitrary launch path launches untrusted executable/reads outside workspace | B3, A3/A9 | D242 frame/path limits (E0-10 LIM-021..LIM-023, path grammar); D34/D71 DAP control plane; D191/D219/D239 privileged actions | committed `json.rs` overflow/panic and `server.rs` arbitrary-path launch defect | High until B0-2b | maintainer / R-S,R-T | B0-2b DAP fixes/negative tests; F1-2/D2-2 gateway/auth/launch confinement |
| TM-006 | Elevation of privilege / Repudiation | Unauthenticated client or local tool forces/writes/pauses/stops/restarts a controller without authorization or leaves no privileged audit trail | B3/B4, A3/A4 | D191 gateway authn/authz/replay/freshness/fail-closed audit; D207 privileged audit split; D219/D239 | gateway/key-session/audit implementation owed; D2-2/D2-3 pending | Medium until D2-2/D2-3 | maintainer / R-S | E0-9 key/session contract; D2-2 gateway; D2-3 audit; F1-2 debug API |
| TM-007 | Safety | Safety stop path is blocked by gateway authentication/audit availability or fails to reach safe outputs | B7, A1 | D240 safety-stop always enters D210 stop bypassing gateway auth/fail-closed audit; D211 independent supervisor; D245 supervisor tests | D2-4 stop/local-stop and hardware supervisor tests/ports owed; current sim/mock evidence only | High until D2-4/G3-2 (non-production claim) | maintainer / R-S | D2-4 safety-stop implementation; D1-1 supervisor/OTA; G3-2 HIL evidence |
| TM-008 | Safety / Availability | Native block blocks/unbounded-runs or misses checkpoint under Profile U, stalling shared VM/scheduler and delaying stop | B5/B7, A1/A8 | D256 U native-block admission (trusted bounded/non-blocking/checkpoint + RTA + fail-closed 0xD5-0xD9); D114/D223; P1-3 contract freeze | native-block metadata/checkpoint ABI and admission implementation owed; G1-1 later | Medium until G1-1/C1-13 | maintainer / R-C,R-S | P1-3 gate; C1-13/14 logical scheduler; G1-1 native-block admission + RTA |
| TM-009 | Tampering / Elevation of privilege | Misconfigured/mismatched profile (U/P) or config/manifest choice silently falls back or selects unsupported execution/affinity | B1/B2/B6, A2/A8 | D254/D255/D257/D204; P1-3 N0/M0 contract + error IDs 0xD0-0xD4; D242 allowlist/limits | P1-3 gate/C0 and validators owed; profile hot-migration/warm update rules owed | Medium until P1-3 | maintainer / R-C,R-S | P1-3 gate/C0; C1-13/C1-19 profile implementations; D2-6/D2-7 warm update |
| TM-010 | Availability / Safety | Shared-cooperative 4b thread stalls, lease ownership confusion or sibling-VM fault crosses controller boundaries | B4/B5, A1/A8 | D255 4a/4b scope, 4c deferred; D210/D240 fail-closed defaults; D148/D179 timeout; N0 matrix in v2 contract | lease/ownership/no-TLS/sibling-isolation implementation and tests owed; 4c unlock required | Medium until C1-17 | maintainer / R-T,R-S | P1-3 gate; C1-17 multi-VM 4a/4b; D2-4 stop isolation tests |
| TM-011 | Repudiation / Tampering | Audit/diagnostic logs can be altered or diagnostic drop/overwrite hides who forced/wrote/stopped | B8, A4/A6 | D207 synchronous durable tamper-evident privileged audit separate from droppable diagnostics; D186/D225 ring loss accounting | D2-3 privileged audit and F1-1 timeline/loss implementation owed; ring v2 unbuilt | Medium until D2-3/F1-1 | maintainer / R-S | D2-3 privileged audit; F1-1 ring v2/timeline; F1-2 debug surfaces |
| TM-012 | Information disclosure | Secrets/PII/process data leak via ring/log/export/MCAP/DAP/network or absolute path in error messages | B8/B3, A6/A9 | D241 classification/redaction/retention policy (E0-10 path errors sanitized); D242 sanitized location errors; D241/E0-11 policy owed | shared scrubber/fixtures/endpoint policy E0-11 and D2-8/F1-1/F1-2/F1-3 implementation owed | Medium until E0-11/D2-8 | maintainer / R-S | E0-11 policy/fixtures; D2-8 privacy/endpoints; F1-1/F1-2 scrubbers; F1-3 CLI errors |
| TM-013 | Spoofing / Information disclosure | Future IPC/WebSocket/Prometheus/Panel endpoints default-open or unauthenticated beyond loopback expose control/process data | B4, A1/A3/A6 | D241 secure-default endpoint policy (default off/loopback, auth+TLS+limits outside loopback), D238 boundary inventory; D191/D239 | endpoints not implemented yet; policy/fixtures E0-11 owed; non-loopback override marker enforcement owed | Medium (no endpoints shipped) | maintainer / R-S | E0-11 policy/fixtures; D2-8/F1-1/F1-2/F1-3 endpoint implementation + negative fixtures |
| TM-014 | Denial of service / Availability | Resource exhaustion via oversized frames/files/yaml nesting/CLI args/network connections/allocations starves controller/host | B1/B3/B4, A8 | D242 numbered limits E0-10 LIM-001..LIM-039 checked before allocation; D246 NFR budgets (evidence owed) | enforcement helpers/parsers/tests not implemented; D246 NFR target evidence owed | Medium until B0-3/P1-2 | maintainer / R-T | B0-3 helpers/tests; B0-2a/b/c hardening; P1-2/C1-10 caps/RAM; G3-1 NFR evidence |
| TM-015 | Tampering / Safety | Malformed/oversized ST source or compiler bug produces wrong control logic or swallows error diagnostics | B1, A2 | D242 ST parser rules; D247 regression/fuzz; D105/D31 toolchain contract | committed ST `if/else` inversion and parser error-swallow defects; fuzz/property targets not landed | High until B0-2b | maintainer / R-C,R-T | B0-2b compiler fixes/negatives; E0-7 fuzz conventions; F1-3 CLI/docs examples |
| TM-016 | Tampering / Availability | Bus/device data spoofed, stale or replayed without freshness/binding; seqlock/multi-slot frame torn | B5, A1/A8 | D140 latest-value/handshake, D154 seqlock, D155/D193 bus manifest/status, D182/D185/D215 pairs/seqlocks; D239 replay/freshness | bus manifest validator C1-6, device authentication/anti-replay D239/C1-6/G2 adapters owed | Medium until C1-6/D2-2 | maintainer / R-T,R-S | C1-3/C1-4/C1-5/C1-6 runtime/bus slices; D2-2 security; G2-2/G2-3 adapters |
| TM-017 | Spoofing / Tampering | Stale boot token/reset cause or force cache survives reset and causes wrong force or replay after reboot | B6, A3/A4 | D197 reset clears force, D212 protected boot token/reset cause fencing, D168 force lifetime, D221 lifecycle zeroing | D2-1/D2-5/D212 storage/key implementation owed; boot tokens not present on all ports | Medium until D2-1/D2-5 | maintainer / R-S,R-T | D2-1 boot token/anti-rollback; D2-5 key/session storage; C1-8 lifecycle zeroing |
| TM-018 | Tampering / Supply chain | Update rollback/downgrade or profile/ownership change via warm update reopens patched behavior or bypasses floors | B6, A2/A4 | D205 trial-window anti-rollback floor; D206 commit capability/fencing/durable WAL audit; D208/D209 warm-update layout/profile preserve; D257 0xD4 | D2-6/D2-7 update prepare/commit implementation and tests owed; manifest verifier fields owed | Medium until D2-6/D2-7 | maintainer / R-S,R-T | D2-6 update prepare/layout; D2-7 commit/fencing/audit; P1-3 profile contract |
| TM-019 | Tampering / Supply chain | Tampered tool download/action/dependency or drifting generated/vendored layer injects code or hides contract divergence | B9, A7 | D235 pinned pixi sha256/action SHAs + pixi.lock + strict gate; D229 contract-sync; D237/D236 C4/lockstep; D228/D249 supply-chain baseline | E0-5 lockstep manifest/gate, E0-8 license/attribution, E0-13 provenance, R1-4 SBOM/signing/provenance owed; tool scripts other than pixi still need pinning | Medium until E0-5/E0-8/E0-13/R1-4 | maintainer / R-G,R-E | E0-5 lockstep gate; E0-8 license/attribution; E0-13 provenance; R1-4 supply-chain release checks |
| TM-020 | Safety / Availability | Hardware safety supervisor absent, heartbeat/liveness lost, or OTA disables/weakens supervisor so outputs stay energized | B7, A1 | D211 independent supervisor required for real outputs; D245 supervisor contract active through updates/OTA, startup/periodic self-tests; D167 root of trust | supervisor ports/self-test/fault-injection evidence and production real-output slice G3-2 owed; current evidence is mock/sim only | High until G3-2 (non-production) | maintainer / R-S | D1-1 supervisor/OTA; D2-1; G3-2 HIL/fault-injection evidence; G3-1/G3-3 |
| TM-021 | Availability / Safety | Host/controller stop hangs in OS thread join or timeout, leaving in-flight outputs/bus traffic after deadline | B5/B7, A1/A8 | D148/D179 timeout hands to outer watchdog with no safe fill/final write; D210 stop phases/cause arbitration; D220 stop readback; D240 stop priority | task scheduler/task.c and OS stop/join implementation absent; D2-4 tests owed | High until C1-7/C1-13/C1-19/D2-4 | maintainer / R-T,R-S | C1-7 stop/join/readback; C1-13/C1-15/C1-19 schedulers; D2-4 safety-stop |
| TM-022 | Tampering / Repudiation | Local attacker edits project/config/deployment or vendor files to bypass D204 manifest/profile binding or create wrong deployment composition | B1/B2/B6, A2/A5 | D204 signed manifest binding + D257 profile; D242 untrusted config allowlist/limits; D229 contract-sync projections | manifest schema/verifier fields and profile validators owed; E0-9 key/session contract owed | Medium until D2-1/D2-2/D2-6/P1-3 | maintainer / R-S,R-C | P1-3 gate; E0-9 contract; D2-1 boot/trust chain; D2-2 gateway; D2-6 manifest verification |
| TM-023 | Tampering | Verification gate or test suite is weakened/faked (skip counted ok, missing corpus passes, zero tests green, sanitizer/coverage skipped) | B9, A7/A8 | D235 strict tri-state gate/CI pins; E0-2 ledger/gate; E0-3 gate-selftest; E0-6 contract-sync; D247 verification baseline (E0-7 hermetic/coverage/tool tiers); D253 no-waiver production gates | many T3/T4 tools/jobs not yet provisioned (fail visibly); corpus/fuzz/mutation jobs G3-3 owed; coverage ratchet manual judgement until CI job lands | Medium until G3-3/R1-5 | maintainer / R-G,R-T | E0-7 VERIFICATION/tooling; G3-3 nightly campaigns; R1-5/G3-1/G3-2/G3-3 release evidence |
| TM-024 | Information disclosure / Safety | Donor/reference or historical docs leak wrong/conflicting rules or untracked provenance, causing unsafe implementation decisions | B9, A7 | D243 donor scope/banners/REF-D mapping (owed); D229 sole contract authority; E0-6 contract anchors; D248 docs budget | E0-13 provenance manifest/archive migration and D243 banners/erratum owed; D248 archive migration E0-12 owed | Low-Medium until E0-12/E0-13 | maintainer / R-G | E0-12 docs scale/archive; E0-13 provenance/banner migration; gate checks |
| TM-025 | Tampering / Physical | Real I/O, fieldbus or CNC/motion path produces unsafe motion due to wrong profile/config/motion bounds or missing target safety evidence | B5/B7, A1/A8 | D244 standards layering, D246 NFR baseline, D247 verification layers, D253 production release no-waiver gate, D256 admission | G3-1/G3-2/G3-3 NFR/HIL/steel evidence and motion/CNC host-service slices G1-2/G2-4 owed; no production real-output claim allowed | High until G3-2/G3-1 (explicitly non-production) | maintainer / R-S,R-T | G3-1 steel/NFR profiles; G3-2 target/HIL/safety evidence; G3-3 nightly/soak; G1-2/G2-4 host layers |
| TM-026 | Availability / Reproducibility | Hardware/OS/host variation or non-hermetic/flaky tests mask timing, pointer-width or target failures | B9/A8 | D247 layered verification (ASan/UBSan/Miri/32-bit/hermetic/nightly), D228/D235 artifact evidence, E0-7 deterministic harness/hermetic runner/coverage baseline | target/platform matrix jobs, long fuzz/mutation, HIL/steel and D246 NFR measurements G3-3/G3-1/G3-2 owed; hermetic runner Linux/strace scoped | Medium until G3-3 | maintainer / R-T | E0-7 harness/tools; G3-3 nightly/matrix; G3-1/G3-2 target evidence; D247 coverage judgement |

## 6. Existing-control mapping and gap disposition summary

| Control cluster | Rulings | Current evidence | Gap owner/disposition |
|---|---|---|---|
| Untrusted input path/limits/schema policy | D242, D229 | E0-10 `runtime-limits-v1.md` + 74 shared fixtures; contract-sync C0 gate | B0-3 helpers, B0-2a/b/c fixes, P1-2/C1-*/F1-3 consumers |
| Contract/header/bindings authority and supply chain | D228, D229, D235, D236, D237, D249 | E0-6 contract-sync, E0-3 strict gate/pins, E0-2 ledger, C4 generation | E0-5 lockstep, E0-8 license, E0-13 provenance, R1-4 release supply chain |
| Image/manifest trust chain | D167, D204, D205, D206, D208, D209, D257 | Contract text + N0/M0 section | E0-9, P1-1/P1-2, D2-1/D2-6/D2-7 |
| Gateway/auth/audit/safety-stop | D191, D207, D210, D211, D219, D239, D240, D245 | Rulings + partial v1 stop/ring tests | D2-2/D2-3/D2-4, D2-5, D1-1, G3-2 |
| Privacy/endpoints/diagnostics | D186, D207, D225, D241 | Ring v1 fixed 16-byte + v2 contract sections | E0-11, D2-8, F1-1/F1-2/F1-3 |
| Scheduling/profile/native-block | D254, D255, D256, D257, D223, D114 | N0/M0 contract text; P1-3 gate pending | P1-3 gate/C0, C1-13..C1-19, G1-1 |
| Verification/NFR/release gates | D246, D247, D235, D251, D252, D253 | E0-3 strict gate, E0-7 VERIFICATION/tooling/nightly skeleton, coverage baseline | G3-3 nightly/matrix, G3-1/G3-2 evidence, R1-5/R1-6 release approval |

Gaps are prioritized by phase through the D251 slice DAG; they are not waived for a
production/public release (D253). A labeled non-production preview (R1-7) cannot satisfy
production gates or use production keys.

## 7. Out of scope and assumptions

- Formal certification assessment (IEC 62443, IEC 61508, ISO 13849) and conformance claims
  are out of scope; this model does not establish conformance or replace external assessment.
- Compromise of the OS kernel, hypervisor, compiler toolchain binary itself, hardware
  silicon/fault injection beyond the declared supervisor scope, and physical tampering with
  sealed hardware are out of scope unless a later ruling adds them.
- Production real-output safety evidence is out of scope until G3-1/G3-2/G3-3 and D2-4/D1-1
  land; mock/simulator and unit evidence are non-production (D246/D253).
- Confidentiality of data at rest outside declared project/workspace/key-store roots is not
  assumed; D241/E0-11/D2-8 define retention/ACL/redaction requirements when implemented.
- The model assumes the local operator has an OS account and that clean-clone protected
  storage/hardware root of trust exist for production deployments (D167/D239/D2-5).
- Supply-chain provenance of third-party submodules is reviewed manually (R10/D237) until
  E0-5/E0-13/R1-4 tooling lands.

## 8. Lifecycle and review triggers

Review and update this document when any of the following occurs:

- architecture or trust-boundary change, or a new/changed data flow crossing B1-B9;
- new network/IPC/panel/metrics interface or transport/auth/TLS default change;
- new debug/force/stop/update/boot/storage/key/supply-chain surface;
- phase gate or pre-release readiness (R1-5/R1-6/R1-7) review;
- security incident, vulnerability report or relevant new D-ruling;
- new untrusted input class/limit/schema not covered by E0-10/E0-11;
- changes to verification/sanitizer/fuzz/tool-provisioning that alter evidence trust.

Process and ownership:

- The maintainer owns updates; security reviewer `R-S` plus `R-G`/`R-E` review trust-boundary
  changes; review records name what changed and which threat/gap rows were updated.
- A lightweight change checklist/PR reminder flags changes touching: `scripts/`, `.github/`,
  `crates/*/src/` input/loader/parser/DAP/CLI modules, `3rdparty/OpenDIADS-RTE/{include,src,ports}`,
  `docs/contracts/`, `docs/plans/v2-runtime/`, and any future gateway/transport/update/key/
  audit/diagnostic-export code. The pre-commit/CI contract-sync and traceability gates remind
  authors that a trust-boundary change needs a threat-model row or a recorded no-change note.
- Every gap in section 5 points to a D251 slice or explicit accepted residual risk; ledger rows
  in `docs/traceability/ledger.json` carry the linked ruling/slice status. Residual risk is
  re-evaluated at each phase gate.

## 9. Certification posture

Formal IEC 62443 / IEC 61508 / ISO 13849 certification-grade assessment remains deferred
until a real certification/audit need exists (D238). This document is an engineering threat
model and review checklist; it does not establish certification, conformance or production
readiness. Production/public release still requires the D253 hard no-waiver evidence gates
(D245/D247/D252/D253) and D2-5 dual-control production key custody before any production key
or publication operation.
