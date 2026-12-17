# OpenDIADS Runtime Upgrade Strategy

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.
>
> OpenDIADS ruling overlay (D191/D199/D204-D212/D221/D225): this donor upgrade/hot-swap
> material is host/L5 reference input only and is superseded where it conflicts with the
> v2 rulings. D199/D208/D209 replace in-place hot-swap with a whole-controller tick-boundary
> prepare/commit/abort restricted to layout/role-compatible images; incompatible layouts
> require stop+full reload; preallocated resources are reused; compatible updates
> automatically preserve signal array/force/tick/boot-token/control fields while resetting
> per-task/program/module internals and D213 pool generation; image/version epoch changes.
> D204 makes the deployment manifest a separate signed artifact bound to the exact image
> hash/version/epoch through the D167 trust chain; D205 adds an independent monotonic
> security-version floor advanced only after persisted trial-window health confirmation
> with rollback only to previous known-good in the trial window (old lower-security images
> rejected unless re-signed higher); D206 requires a single-use prepared capability bound to
> image/manifest/old image/epoch/boot token/session/nonce/expiry, commit-time revalidation/
> fencing, gateway serialization, immutable/staged verification, and durable write-ahead
> audit commit-intent before swap/commit-result after (post-swap audit failure => stopped/
> safe state, no mixed image); D212 protected boot token/epoch/reset cause fences stale
> capabilities/caches; D207 privileged audit is synchronous durable fail-closed and never
> dropped (donor async batched audit here is diagnostic-only); D225 timeline/clock mapping
> and loss counters apply to diagnostic telemetry. D94/D148/D179/D211 govern post-commit
> fault/join-timeout/safety-supervisor paths; no automatic rollback/ping-pong after a
> post-swap fault. Exact schemas/APIs/checkers/tests/port implementations remain owed.


> Generated: 2026-07-15
> Design goal: Define the full-chain Runtime upgrade mechanism without interrupting production operation — from FlatBuffers schema changes, YAML config migration, Runtime hot-swap, Agent brownout mode, device firmware OTA, through to rollback strategy. A unified SemVer contract across the whole chain.

---

> **D227-D251 ruling sync (2026-12-17, informative; implementation owed):** D245 requires the
> independent safety supervisor to stay active and enforce safe outputs through all updates/OTA,
> never disabled or weakened; startup/periodic self-tests, safe-output truth table and
> fault-injection tests are acceptance items, and real outputs re-enable only after trial health
> confirmation and authorized recovery. D240 safety-stop priority applies across update
> operations; D242 treats update images/manifests/config as untrusted inputs with signed/bounded
> validation and C/Rust parity; D229/D237 require contract-first coupled slices and lockstep
> manifest/pin checks; D251 schedules update slices after the walking skeleton. D199/D204-D209/
> D212 warm-update/security/rollback rules remain in force.

## Design Principles

Upgrading an industrial control system differs from ordinary software. A Runtime that is controlling the temperature of a reaction vessel cannot be restarted after SIGTERM. Upgrades must take in-place hot operation as the preferred path, with brownout mode as the fallback.

1. **Forward compatibility** — A new Runtime must load old configs and old schemas (the read path is fully compatible)
2. **In-place upgrade** — Runtime hot-swap is the default path; the process is not restarted
3. **Atomic switch** — hot-swap completes at a single Config Barrier boundary, with no intermediate state
4. **Rollback capability** — every upgrade automatically retains the previous recoverable checkpoint
5. **Degrade without downtime** — on upgrade failure the system enters brownout mode and maintains basic signal output

Reference: D24 (YAML + FlatBuffers), D17 (Config Barrier), D28 (redundancy reservation)

---

## 1. SemVer Strategy

All Runtime components share one unified semantic version number:

```
MAJOR.MINOR.PATCH[-build_metadata]
  │      │     │
  │      │     └─── PATCH: bugfix, 100% forward compatible, no hot-swap needed
  │      └───────── MINOR: new functionality, read path compatible, goes through hot-swap
  └──────────────── MAJOR: breaking change, requires downtime upgrade
```

| Contract | MAJOR trigger condition | MINOR compatible range |
|----------|------------------------|------------------------|
| FlatBuffers Schema | remove field / change type / rename | add optional field (filled with default value) |
| YAML config | remove key / change nesting structure | add key (old versions ignore it) |
| HAL RPC interface | change signature / remove method | add method (does not break existing calls) |
| Signal/StreamChannel topic | change topic / payload type | add topic (does not affect existing subscriptions) |
| Runtime ABI | change trait method signature | add method (default implementation as fallback) |

PATCH changes do not trigger hot-swap; they follow the standard Config Barrier path.

---

## 2. FlatBuffers Schema Versioning

### file_identifier registration

Every `.fbs` file declares a 4-byte magic:

```
// hal_value.fbs —─→ file_identifier "HV01";
// signal.fbs    —─→ file_identifier "SG01";
```

`runtime/schema-registry.yaml` records all historical versions:

```yaml
- file: hal_value.fbs, identifier: HV01, since: v0.1.0,
  compatible_until: v1.2.0, removed_in: v2.0.0
- file: signal.fbs, identifier: SG01, since: v0.1.0,
  compatible_until: null     # no deprecation plan
```

### Runtime version detection

```
FlatBuffer load → identifier matches registry?
  ├── ✅ → normal load
  └── ❌ → look up compatibility map table runtime/schema-migrations/
       ├── mapping exists → runtime copy conversion (MINOR-level changes handled automatically)
       └── no mapping → refuse to load + record error (MAJOR level requires downtime)
```

The compatibility map table registers migration functions:

```rust
// hal_value_v1_to_v2.rs
// newly added optional field: velocity (F32, default 0.0)
impl SchemaMigration for HalValueV1ToV2 {
    fn migrate(&self, src: &[u8]) -> Vec<u8> {
        // flatc builder + old data + new field default value
    }
}
```

Automatic runtime migration is forbidden for MAJOR versions.

Reference: D39 (FlatBuffers Schema hand-written .fbs + flatc generation)

---

## 3. YAML Config Migration

### Two-phase chained migration

```
YAML file → Phase 1: extract version field
                  → Phase 2: migration pipeline executes chained
                      v0.1 → v0.2 → v0.3 → ... → current
                  → JSON Schema validation → load into memory
```

Each MINOR version registers a migration YAML under `runtime/config-migrations/`:

```yaml
# v0.2-to-v0.3.yaml
version: 0.3
migrations:
  - path: runtime.engine.scheduling
    action: rename_key
    from: scan_mode
    to: scheduling_mode
  - path: runtime.logging.level
    action: map_value
    mapping: {"0": "error", "1": "warn", "2": "info", "3": "debug"}
  - path: runtime.hal.signal_pool_size
    action: remove
```

The migration pipeline guarantees idempotency — the same version is not executed twice. The migrated YAML must pass validation against the current version's JSON Schema; non-conforming configs raise an error and prompt for manual intervention.

---

## 4. Runtime Hot-Swap (donor reference; superseded by D199/D208/D209 overlay above)

The controller is the Runtime's execution unit (funct_list + config context). hot-swap replaces the running Runtime without restarting the process.

### Trigger conditions

Agent RPC `controller.hot_swap(id, new_wasm)`, Studio OTA pushes a new component, YAML config upgrade, rollback operation.

### Three-step protocol

```
prepare_swap(ctrl_id, binary, checksum)
  → background load of new binary into staging area
  → verify checksum + ABI signature
  → reply swap_ready

commit_swap(ctrl_id)
  → Config Barrier queueing
  → executed at the next cycle boundary:
      freeze() —— stop the old controller
      migrate_state() —— FlatBuffers serialize → compat mapping → deserialize
      load() —— mount the new controller
      unfreeze() —— continue execution
  → reply swap_result(OK/FAIL)
```

### Atomicity guarantee

All operations complete within a single Config Barrier. If `load()` fails, it rolls back automatically:

```
freeze() → migrate_state() → load() ❌ → unfreeze(old) + record error
```

The old controller's data structures reside in memory after `freeze()` until `unfreeze()` confirms.

Reference: D17 (Config Barrier design)

---

## 5. Agent Brownout Mode

When an upgrade fails or a critical component becomes unavailable, the Agent does not go down; it degrades its operation.

### Trigger scenarios

Runtime hot-swap failure (load returns Err and rollback also fails), OTA firmware verification failure, config migration validation failure, critical subprocess crash, resource exhaustion.

### Degraded behavior

- RT cycle keeps running; existing Signal/Stream outputs continue
- New RPCs are rejected (only the `rollback` command is accepted)
- hot-swap and OTA are suspended
- Outputs hold their last valid value
- Signal `runtime.brownout` is published
- Log warning repeats every 5s
- Watchdog 30min timeout → safe halt (outputs safe-state values)

### Exit conditions

Manual Agent `resume` command → reload from the last good checkpoint. Rollback succeeds → automatically exit brownout.

---

## 6. Device Firmware OTA (donor reference; D167/D204/D205/D211/D212 overlay above governs)

The Runtime pushes firmware updates to HAL devices over StreamChannel, transferring in chunks to avoid blocking the RT cycle.

### Protocol parameters

| Parameter | Value | Description |
|-----------|-------|-------------|
| Chunk size | 64 KB | matches a typical MCU Flash page |
| Checksum | SHA-256 | per chunk independently + whole-image verification |
| Signature | Ed25519 | signed by Studio, verified by Runtime |
| Max concurrent | 4 | upper limit of devices upgraded simultaneously |
| Timeout | 30s per chunk | automatically aborts on timeout |
| Rollback | device retains the previous version | RPC-triggered fallback |

### Flow

```
Studio → firmware_push(binary, dev_id) → Runtime verifies signature
  → chunking (64KB) → stream: dev.ota.chunk[i] → device ack
  → all acks → stream: dev.ota.commit → device verify + switch
  → Runtime replies status(OK/FAIL)
```

### Device constraints

A/B Flash partitioning is supported (at least 2× firmware size), and the watchdog does not trigger during the upgrade. HART multi-channel devices are mounted as a single OTA endpoint via HAL IO Mapping, with each channel upgraded independently.

---

## 7. Rollback Strategy (donor checkpoint snapshot reference; D205/D208/D209 controlled-switch rollback overlay governs)

After every successful upgrade (hot-swap / OTA / config migration), the Runtime saves a snapshot under `runtime/checkpoints/`:

```
runtime/checkpoints/
├── v0.1.0/
│   ├── schema-registry.snapshot
│   ├── config.validated.yaml
│   ├── controllers.manifest
│   └── firmware-manifest
└── current -> v0.2.0
```

### Rollback flow

```
rollback(version=v0.1.0):
  1. verify checkpoint exists → suspend new RPCs (enter brownout)
  2. restore v0.1.0 config → hot_swap(old binary) for each controller
  3. dev.ota.rollback(previous firmware) for each device
  4. update current symlink → v0.1.0 → exit brownout
  5. record RollbackEvent
```

### Limits

At most 3 checkpoints are retained (disk space control). No rollback across MAJOR versions (schema incompatible). Rollback is a full replacement; no diff apply is performed.

---

## 8. Upgrade Event Audit (donor diagnostic file reference; D191/D206/D207 durable audit overlay governs)

All upgrade, rollback, and brownout events are written to `runtime/audit/upgrade-events.log`:

```json
{"ts":"2026-07-15T10:00:00Z","event":"hot_swap","ctrl_id":"pid-loop-01","from":"v0.1.0","to":"v0.2.0","result":"ok"}
{"ts":"2026-07-15T10:05:00Z","event":"brownout_enter","reason":"config_migration_validation_failed"}
{"ts":"2026-07-15T10:06:00Z","event":"rollback","from":"v0.2.0","to":"v0.1.0","result":"ok"}
```

---

## 9. Per-Phase Support Matrix

| Feature | Phase 1 | Phase 2 | Phase 3 |
|---------|---------|---------|---------|
| FlatBuffers schema version detection | ✅ identifier verification | ✅ compatibility map table | ✅ automatic degraded read |
| YAML config migration | ✅ chained YAML scripts | ✅ JSON Schema validation | ✅ interactive migration preview |
| Runtime hot-swap | ✅ single Config Barrier | ✅ state migration | ✅ A/B dual-version parallel |
| Agent brownout | ✅ basic mode | ✅ configurable safe state | ✅ intelligent degradation strategy |
| Device firmware OTA | ❌ | ✅ limited HART devices | ✅ EtherCAT + batch |
| Rollback checkpoint | ✅ 3 checkpoints | ✅ intelligent cross-MINOR merge | ✅ distributed checkpoints |
| Audit log | ✅ JSON file | ✅ structured log query | ✅ integrated into Studio |

---

## References

- D17: Config Barrier and LockLevel — `docs/modules/hal/config-barrier-design.md`
- D24: YAML + FlatBuffers config format — `docs/architecture.md` §2
- D28: StreamChannel redundancy reservation — `docs/modules/hal/hal-protocol-design.md`
- D39: FlatBuffers Schema hand-written strategy — `.agents/memorys/decisions.md`