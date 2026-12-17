# OpenDIADS Runtime Audit Log Persistence Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.

> OpenDIADS ruling overlay (D191/D206/D207/D212/D225): the privileged-audit and async/fsync
> parts of this donor design are superseded for the OpenDIADS runtime by the two-channel rule.
> **Privileged audit (D191/D206/D207)** is a synchronous durable append-only tamper-evident
> channel: every privileged operation (allowed or denied) produces its required audit record
> (D206 warm-update commit uses durable write-ahead `commit-intent` before swap and
> `commit-result` after swap) before it takes effect/completes; records are never overwritten/
> dropped/truncated while unarchived; disk-full/fsync/retention failure blocks new privileged
> operations and raises an explicit alarm; records carry principal/role/session/source,
> action, target/before/after, host time + controller tick + timeline/epoch identity
> (D180/D186/D212/D225), result/reason and no secrets; read-only access for authorized
> auditors; storage/keys/tamper-evidence/anchoring/retention/backend are host/gateway-owned.
> **Diagnostic/telemetry logs (D207/D225)** are the asynchronous RT-safe droppable channel:
> batched fsync, sampling/rate limiting, buffered drops with explicit loss counters/alerts
> are allowed here, but they can never serve as privileged-audit evidence. The donor
> JSONL/SQLite/syslog/UI backend material below remains reference input for that diagnostic
> channel or host management plane; any conflict is resolved by the D-rulings and
> `docs/contracts/opendiads-bc-v2.md`. This design is not the privileged-audit implementation.


> Generated: 2026-07-20
> Design goal: build a persistent audit log system on top of the existing InMemoryAuditLog to meet IEC 62443 tamper-resistance requirements
> Related design: [IPC security design](./ipc-security-design.md) §6, D17 Config Barrier, D46 error model

---

> **D227-D251 ruling sync (2026-12-17, informative; implementation owed):** D240 rules that
> local/safety-supervisor/timeout safety-stop paths always enter the D210 stop and drive safe
> outputs, bypassing gateway auth and fail-closed audit availability; an audit failure is
> recorded/alarmed, never forged, and must not block the stop, while restart, mutation and
> remote stop remain authenticated/audited fail-closed. D241 excludes secrets/restricted data
> from audit records and requires access control/retention/rotation/deletion/resource limits;
> D239 supplies key/session/identity semantics; D238's threat model scopes the audit trust
> boundary; D247 requires negative/failure tests; D251 links audit slices to D230 rows and
> enablers. The D191/D206/D207 two-channel rule stands.

## Design Principles

1. **Tamper-evident**: once an audit log is written, it cannot be modified or deleted afterwards — meets IEC 62443-3-3 SR 2.8; for privileged audit this is D207 tamper-evident + fail-closed + never dropped, not donor retention cleanup
2. **Do not block the RT path; split the channels (D207)**: privileged-audit durability is synchronous with the privileged gateway operation (the operation fails closed if the durable record cannot be committed), while only diagnostic/telemetry logging is asynchronous and droppable with loss counters
3. **Gradual evolution**: Phase 1 is lightweight JSONL + hash chain, Phase 2 upgrades to SQLite WAL, without changing the AuditLog trait
4. **Compatible with the existing architecture**: the `runtime-common::AuditLog` trait stays stable; the persistence implementation is a replaceable backend

---

## 1. Existing Infrastructure

### 1.1 AuditLog trait (`crates/opendiads-runtime-common/src/types.rs`)

```rust
/// Persistent audit log for security events.
pub trait AuditLog {
    /// Record a new audit event.
    fn log(&mut self, event: AuditEvent);

    /// Query audit events for a specific source, newest first, limited.
    fn query(&self, source: &SourceId, limit: usize) -> Vec<AuditEvent>;

    /// Query all audit events, newest first, limited.
    fn query_all(&self, limit: usize) -> Vec<AuditEvent>;
}
```

```rust
pub struct AuditEvent {
    pub timestamp: TimestampMs,
    pub actor: SourceId,
    pub action: String,       // e.g. "config.write", "token.revoke"
    pub target: String,       // e.g. "module.controller", "token.abc123"
    pub result: AuditResult,
}

pub enum AuditResult {
    Allowed,
    Denied(String),
    Failed(String),
}
```

### 1.2 InMemoryAuditLog — Current State

All audit logs are currently stored in `InMemoryAuditLog` (`Vec<AuditEvent>`) and **are lost on process restart**. This means:

- Agent crash → all audit records vanish; configuration changes made before the incident cannot be traced
- An attacker can erase intrusion traces by restarting the process
- Violates IEC 62443-3-3 SR 2.8 (audit logs must not be tampered with or deleted)

### 1.3 AuditLog in hal-core (`crates/opendiads-hal-core/src/middleware.rs`)

hal-core has another, more minimal AuditLog trait:

```rust
pub trait AuditLog: Send + Sync {
    fn log(&self, event: AuditEvent);             // &self (not &mut self)
    fn query(&self, since: SystemTime) -> Vec<AuditEvent>;
}
```

The two traits coexist but differ in semantics: hal-core targets middleware-layer configuration-change auditing (`&self`, thread-safe), while runtime-common targets IPC security auditing (`&mut self`, append writes). **This document covers runtime-common's AuditLog and extends its persistence capability. The persistence strategy for hal-core's AuditLog is the same, and the same backend can be used.**

---

## 2. Storage Backends

### 2.1 Phase 1: Append-only JSONL Files

Phase 1 chooses JSONL (JSON Lines) as the persistence format:

```
/var/log/opendiads/
├── audit/
│   ├── audit-2026-07-20.jsonl        # current log file
│   ├── audit-2026-07-20.jsonl.hash   # hash chain tail (last hash after the previous write)
│   ├── audit-2026-07-19.jsonl.gz     # rotated, compressed
│   └── audit-2026-07-19.jsonl.hash.gz
```

**Why JSONL**:
- Append writes, no random IO, SSD-friendly
- Human-readable, queryable directly with standard tools such as `jq` and `grep`
- Git-diffable — log changes can be tracked by external version-management tools (consistent with the YAML strategy of D24)
- Zero dependencies — no database runtime is introduced; lowest operational complexity for Phase 1

**JSONL limitations** (solved in Phase 2):
- Full scans for queries, O(n), no index — poor performance over large audit histories
- No concurrent-write support (but the OpenDIADS audit log is single-writer — only the Agent writes)

### 2.2 Phase 2: SQLite + WAL Mode

Phase 2 upgrades the backend to SQLite with WAL (Write-Ahead Logging) mode enabled:

| Property | JSONL (Phase 1) | SQLite WAL (Phase 2) |
|------|:---:|:---:|
| Write performance | O(1) append | O(1) WAL append |
| Query performance | O(n) full scan | O(log n) indexed query |
| Time-range query | Requires full deserialization | B-tree index, millisecond-level |
| Aggregation by actor | Manual grep/jq | SQL GROUP BY |
| Dependencies | Zero | `rusqlite` (crates.io, already precedented) |
| File size | Rotates after 100MB | Configurable page_size, no upper bound |

WAL mode guarantees: reads do not block writes, and writes do not block reads — audit event appends are unaffected even while a query is executing.

### 2.3 Replaceable Backend Design

The persistence backend is abstracted behind a trait; the `log`/`query`/`query_all` interface of the AuditLog trait stays unchanged:

```rust
/// Persistence backend for audit log storage.
trait AuditStorage: Send + Sync {
    fn append(&mut self, event: &AuditEvent) -> Result<()>;
    fn query(&self, source: Option<&SourceId>, limit: usize) -> Result<Vec<AuditEvent>>;
    fn rotate(&mut self) -> Result<()>;    // trigger log rotation
    fn verify_chain(&self) -> Result<bool>; // verify hash chain integrity
}

struct JsonlStorage { /* Phase 1 */ }
struct SqliteStorage { /* Phase 2 */ }
```

---

## 3. Log Rotation

### 3.1 Rotation Policy

| Parameter | Default | Description |
|------|--------|------|
| `max_file_size` | 100 MB | Upper bound for a single log file before rotation is triggered |
| `retention_days` | 90 days | Retention period for compressed files |
| `compress` | gzip | Automatically compress to `.gz` after rotation |
| `max_total_size` | 10 GB | Upper bound for the total size of all audit log files (hard limit) |

### 3.2 Rotation Flow

```
1. audit-2026-07-20.jsonl reaches 100MB of writes
2. Close the current file, rename it to audit-2026-07-20.jsonl
3. Asynchronous gzip compression → audit-2026-07-20.jsonl.gz
4. Create a new file audit-2026-07-20-0001.jsonl (second rotation on the same day)
5. Save the hash chain tail to the .hash file; the new log continues from that tail
6. Background cleanup of .gz files older than 90 days
```

Rotation **does not create a new hash chain** — the chain runs from the first entry to the last, across file boundaries. The `.hash` file stores the last hash value; the new file loads the `.hash` file and continues extending the chain.

### 3.3 Disk Space Guard (diagnostic telemetry only; D207 privileged audit is fail-closed)

> D207 rule: this deletion/"do not block the Runtime" behavior applies only to the droppable
diagnostic channel. Privileged-audit records are never deleted while unarchived without a
declared retention/archive rule; disk-full/retention failure blocks new privileged operations
and raises an explicit alarm.

When `max_total_size` is reached:
1. Delete the oldest compressed logs (even if younger than 90 days)
2. Write a `system.audit_log_overflow` event recording this deletion
3. If space is still over the limit after cleanup → raise an `audit_log_full` alert (Prometheus metrics), reject writes but **do not block the Runtime**

---

## 4. Tamper-Resistance Mechanisms

### 4.1 SHA-256 Hash Chain

Following the blockchain-style hash chain model proposed in IPC security design §6.5:

```
entry[0]: prev_hash = "0" * 64
    hash[0] = SHA-256("0"*64 || serialize(entry[0]))

entry[1]: prev_hash = hash[0]
    hash[1] = SHA-256(hash[0] || serialize(entry[1]))

entry[n]: prev_hash = hash[n-1]
    hash[n] = SHA-256(hash[n-1] || serialize(entry[n]))
```

**Extended fields** (new in Phase 1, without modifying the existing `AuditEvent` struct — extended via a wrapper type):

```rust
/// Extended audit event with hash chain fields.
/// Ponytail: wrap rather than modify runtime-common::AuditEvent, keeping the trait stable
struct PersistentAuditEntry {
    /// Base audit event (existing fields unchanged)
    inner: AuditEvent,
    /// Monotonically increasing sequence number, starting at 1
    sequence: u64,
    /// SHA-256 of the previous log entry (64 '0's for the first entry)
    prev_hash: String,
    /// SHA-256 of this entry (prev_hash + serialization of all fields of this entry)
    hash: String,
}
```

### 4.2 Integrity Verification

Verification flow (at startup + manual trigger by an administrator):

```rust
fn verify_log_chain(entries: &[PersistentAuditEntry]) -> Result<bool, Vec<usize>> {
    let mut prev = "0".repeat(64);
    let mut tampered: Vec<usize> = vec![];
    for (i, entry) in entries.iter().enumerate() {
        if entry.prev_hash != prev {
            tampered.push(i); // chain broken
        }
        let computed = sha256(&prev, &serialize(&entry.inner));
        if entry.hash != computed {
            tampered.push(i); // content tampered with
        }
        if entry.sequence != (i + 1) as u64 {
            tampered.push(i); // sequence discontinuous (possible deletion)
        }
        prev = entry.hash.clone();
    }
    if tampered.is_empty() { Ok(true) } else { Err(tampered) }
}
```

### 4.3 Security Boundaries

| Threat | Mitigation |
|------|---------|
| Tampering with an existing log entry | Hash chain detection — modifying any entry breaks all subsequent hashes |
| Deleting an intermediate entry | Discontinuous sequence number detection |
| Truncating the log tail | The `.hash` file records the chain tail; verified on recovery |
| Replacing the entire log file | External syslog export + log file signing (Phase 2 HMAC) |
| An attacker with root rewriting the logs | TLS transport to a remote syslog server (Phase 3) |

The hash chain provides **detection**, not **prevention** — an attacker with root privileges can rewrite the entire log file and recompute the hash chain. Phase 2 adds HMAC signing (the signing key lives in TPM/HSM); Phase 3 adds real-time remote syslog push.

---

## 5. Config Barrier Integration (D17)

### 5.1 Timing of Configuration-Change Auditing

D17 requires all configuration changes to be applied in batches at RT cycle boundaries. The audit log should record once before and once after this boundary:

```
cycle boundary apply_pending_config():
  1. Audit log: record "config.barrier.pre_apply" — snapshot before the change
     - list all pending commands
     - record the current config.generation

  2. Drain the pending_config queue, apply all changes
     - rebuild Arc<HalConfig>
     - update the generation

  3. Audit log: record "config.barrier.post_apply" — snapshot after the change
     - list the commands actually applied
     - record the new config.generation
     - include the affected component/signal list
     - before/after value comparison (nonce-level diff)
```

### 5.2 Audit Event Example

```jsonl
{
  "timestamp": 1721462400000,
  "actor": {"process_name": "supervisor", "pid": 1234},
  "action": "config.barrier.pre_apply",
  "target": "generation:42",
  "result": "Allowed",
  "sequence": 156,
  "prev_hash": "a1b2c3...",
  "hash": "d4e5f6...",
  "metadata": {
    "generation": "42",
    "pending_count": "3",
    "commands": "loadComponent:sensor-temp, configureComponent:controller-main, linkPin:sensor-temp.temp->controller-main.input1"
  }
}
```

### 5.3 LockLevel Auditing

Every LockLevel change (D17) should be audited:

| Change | Audit action | Audit level |
|------|-----------|---------|
| Configure → Run | `lock_level.transition` | Critical |
| Run → Configure | `lock_level.transition` | Warning (the operator must hold the Engineer role) |
| RPC received at Run level | `lock_level.rpc_blocked` | Warning |

---

## 6. Log Entry Schema (Extended)

### 6.1 Complete Fields

| Field | Type | Required | Description |
|------|------|:---:|------|
| `timestamp` | u64 (ms) | Yes | Event time, ordered by CLOCK_MONOTONIC |
| `actor.process_name` | String | Yes | Originating process (supervisor/controller/hmi/debug) |
| `actor.pid` | u32 | Yes | Process PID |
| `actor.role` | String | No | Operator role (Operator/Engineer/Agent/Auditor/System) |
| `action` | String | Yes | Operation type (see §6.2) |
| `target` | String | Yes | Operation target |
| `result` | String | Yes | Allowed / Denied(reason) / Failed(error) |
| `sequence` | u64 | Yes | Monotonically increasing sequence number |
| `prev_hash` | String | Yes | SHA-256 of the previous log entry |
| `hash` | String | Yes | SHA-256 of this log entry |
| `metadata` | BTreeMap\<String,String\> | No | Extended context (before/after values, failure reason, etc.) |

### 6.2 Audit Event Categories

| Category | action prefix | Examples | Recorded when |
|------|-----------|------|---------|
| Authentication | `auth.` | `auth.success`, `auth.failure`, `auth.token_issued`, `auth.token_revoked` | Every connection/authentication operation |
| Authorization | `authz.` | `authz.action_denied`, `authz.domain_mismatch` | Permission denied |
| Configuration | `config.` | `config.component_loaded`, `config.barrier.pre_apply`, `config.barrier.post_apply`, `config.lock_level.transition` | All configuration changes |
| Signals | `signal.` | `signal.write` | Writes only to signals bound by Role::Engineer or Role::HMI buttons (D64) |
| Sessions | `session.` | `session.created`, `session.revoked`, `session.expired` | Session lifecycle |
| System | `system.` | `system.startup`, `system.shutdown`, `system.audit_log_overflow`, `system.log_chain_broken` | Runtime lifecycle events |
| Security | `security.` | `security.cert_expired`, `security.crl_updated`, `security.rate_limit_hit` | Security infrastructure events |

### 6.3 Audit Levels

| Level | Meaning | Default action |
|------|------|---------|
| Critical | Security-critical event: LockLevel raised to Run, audit log tampering detected | Write + raise a Prometheus alert |
| Warning | Abnormal event: authentication failure, permission denied, session revocation | Write |
| Info | Normal event: authentication success, configuration change | Write |
| Debug | Development debugging: detailed parameters, RPC request/response | Written only in development mode |

---

## 7. Performance Design

### 7.1 Asynchronous Writes (diagnostic telemetry only; superseded for privileged audit)

> D207/D206 rule: privileged-audit writes are synchronous/durable with the gateway operation
> and are never dropped; the asynchronous writer below is the diagnostic telemetry channel only.

Audit log writes must be asynchronous and **never block an RT cycle**:

```
RT thread                  audit writer thread
    │                          │
    ├─ apply_pending_config()  │
    │  ├─ build AuditEvent     │
    │  ├─ ring_buffer.push() ──┼─► drain ring_buffer
    │  │                 O(1)   │  ├─ compute hash chain
    │  └─ continue              │  ├─ JSONL serialization
    │                          │  ├─ fsync write
    │  next cycle...            │  └─ update .hash file
```

### 7.2 Ring Buffer (diagnostic telemetry only; privileged audit never drops)

Use `crossbeam::channel` or the `ringbuf` crate as the write buffer:

```rust
/// Audit log async writer
struct AsyncAuditWriter {
    /// Ring buffer: the RT thread sends via tx, the writer thread receives via rx
    tx: crossbeam::channel::Sender<AuditEvent>,
    rx: crossbeam::channel::Receiver<AuditEvent>,
    /// Persistence backend
    storage: Box<dyn AuditStorage>,
    /// Current hash chain tail
    chain_tail: String,
    /// Sequence counter
    sequence: u64,
}
```

**Capacity planning**:
- Ring buffer capacity: 1024 events
- In the worst case (10ms RT cycle + 100 events/cycle) the buffer is filled within 100ms
- Policy when the buffer is full (diagnostic telemetry only, D207): drop oldest events + increment explicit loss counters/write alert; for privileged audit this donor "drop oldest" policy is forbidden — privileged audit fails closed instead of dropping
- Recommended configuration: buffer capacity = max_event_rate × max_io_latency_ms × 2

### 7.3 Writer Thread fsync Policy (diagnostic telemetry only; privileged audit is durable per D207)

| Policy | Latency | Reliability | Use case |
|------|------|--------|---------|
| fsync per entry | ~1ms/entry | Highest | Critical security events |
| Batched fsync (every 100ms) | ~0.01ms/entry | High | Ordinary configuration changes |
| Batched fsync (every 1s) | ~0.001ms/entry | Medium | High-throughput Info level |

For diagnostic telemetry the donor Phase 1 default (batched fsync every 100ms) is reference input; for privileged audit D207/D206 forbid batched-loss semantics: the required durable record must be committed before the privileged operation takes effect/completes (D206 warm-update commit uses `commit-intent` before swap and `commit-result` after swap; post-swap append failure enters stopped/safe state).

---

## 8. Retention and Cleanup (diagnostic telemetry; privileged audit follows declared D207 retention/archive rules)

### 8.1 Retention Policy

| Storage tier | Retention | Format | Description |
|--------|--------|------|------|
| Local JSONL | 90 days | Compressed .gz | Primary storage |
| External syslog | Per organizational policy (typically 1-7 years) | RFC 5424 | Long-term archive |
| Security event export | Permanent | JSONL → external audit system | Critical events |

### 8.2 Cleanup Flow

Cleanup is triggered by a scheduled task inside the Agent (cron-style, run hourly):

```
1. Scan /var/log/opendiads/audit/*.gz
2. Parse the date in the filename → compute the file age
3. age > retention_days → delete
4. Record a "system.audit_cleanup" event: which files were deleted
```

### 8.3 syslog Export

Phase 2 supports real-time forwarding of audit events to an external syslog server via the RFC 5424 syslog protocol:

- Format: `{timestamp} {hostname} opendiads-audit[{pid}]: {structured_data} {msg}`
- Structured data uses `SD-ID` = `opendiads@32473` (the OpenDIADS private enterprise number)
- Sensitive fields (such as token hashes) are redacted before export

### 8.4 Manual Export

An administrator can export the audit log via an IPC command:

```
IPC method 0x18: EXPORT_AUDIT_LOG
  Request:  { since: TimestampMs, until: Option<TimestampMs>, format: "jsonl"|"csv" }
  Response: { path: String, entry_count: u64, verified: bool }
  Role:     Auditor
```

---

## 9. Integration with the Existing IPC Security Framework

### 9.1 Authentication Event Auditing

After a SO_PEERCRED connection is established (see `ipc-security-design.md` §2):

```rust
// After the Agent accepts
let cred = peer_cred(&stream)?;
let hashed_token = sha256(&token_bytes);  // the audit log never stores plaintext tokens

self.audit.log(AuditEvent {
    timestamp: TimestampMs::now(),
    actor: SourceId { process_name: "uds".to_string(), pid: cred.pid },
    action: "auth.success".to_string(),
    target: format!("uid:{}", cred.uid),
    result: AuditResult::Allowed,
});
```

### 9.2 Authorization Denial Auditing

Record the full denial context when authorization is denied (see `ipc-security-design.md` §5):

```rust
self.audit.log(AuditEvent {
    action: "authz.action_denied".to_string(),
    target: resource.to_string(),
    result: AuditResult::Denied(format!(
        "role={:?} requires {:?}, resource scope check failed",
        role, action,
    )),
    ..
});
```

### 9.3 Auditing the Audit Log

> D207/D225 note: the durable privileged-audit channel records privileged audit operations
> (allowed or denied) with host time + controller tick + timeline/epoch identity and no
> secrets through the D191 gateway; diagnostic-channel drops/overflow are counted/alarmed on
> the droppable channel and are never privileged-audit evidence. Timeline/epoch and clock
> mapping follow D212/D225.

Operations of the audit log system itself also need auditing (self-auditing):

| Operation | Audit action |
|------|-----------|
| Audit log rotation | `system.audit_rotate` |
| Audit log export | `system.audit_export` |
| Hash chain verification failure | `system.audit_chain_broken` |
| Buffer overflow | `system.audit_buffer_overflow` |
| Out of disk space | `system.audit_disk_full` |

---

## 10. Phase Roadmap

| Capability | Phase 1 | Phase 2 | Phase 3 |
|------|:-------:|:-------:|:-------:|
| JSONL persistence | Yes | Yes (migrated on switchover) | Yes |
| SHA-256 hash chain | Yes | Yes | Yes |
| Asynchronous writes (ring buffer) | Yes | Yes | Yes |
| Log rotation + compression | Yes | Yes | Yes |
| SQLite WAL backend | No | Yes | Yes |
| Time-range queries | No (full scan) | Yes (indexed) | Yes |
| HMAC signing (TPM/HSM) | No | Yes | Yes |
| External syslog export | No | Yes | Yes |
| Real-time remote syslog push | No | No | Yes |
| AuditLog trait self-auditing | Yes | Yes | Yes |
| IPC export command (0x18) | No | Yes | Yes |

---

## 11. Design Decision Record (donor reference for diagnostic telemetry; privileged audit superseded by D191/D206/D207)

| Decision | Rationale |
|------|------|
| Phase 1 chooses JSONL over SQLite | Zero-dependency deployment, human-readable, consistent with the project's Phase 1 minimization philosophy. JSONL append-write performance is no worse than SQLite; it only degrades to full scans on query |
| Hash chain rather than database-built-in integrity | The hash chain guarantees tamper resistance at the file level and is decoupled from the storage backend. Even if the SQLite file is replaced, the hash chain still detects it |
| Extend via a wrapper type rather than modifying AuditEvent | Not modifying `runtime-common::AuditEvent` keeps the trait stable (the "do not change the existing AuditLog trait" constraint) |
| Asynchronous writes + ring buffer | Audit log writes may involve disk IO (ms-level latency) and must not enter the RT path (SCHED_FIFO threads must not block) |
| Batched fsync rather than per-entry fsync | A 100ms batch window suffices in 99.9% of scenarios — the risk of losing 100ms of audit logs on an Agent crash is acceptable (the Agent itself is a supervised process) |
| Dual auditing before and after the Config Barrier | Provides complete snapshots before and after a change, so audit records can answer both "who did what" and "what the state was before it took effect" |
| Self-auditing (auditing the audit log) | Operations of the audit system itself must be traceable; otherwise an attacker could delete evidence through rotation/export operations |

---

## 12. Constraints

1. **Do not modify the 3 method signatures of the existing `AuditLog` trait** — the persistence implementation is a new struct implementing the same trait
2. **Do not introduce a new crate as a Phase 1 requirement** — JSONL uses `std::fs::File` + `serde_json` (existing dependencies)
3. **Single-writer model** — only the Agent process writes the audit log (Runtime/HMI trigger audit events indirectly via RPC)
4. **The audit log path is configurable** — default `/var/log/opendiads/audit/`, overridden via the environment variable `OPENDIADS_AUDIT_DIR`
5. **Audit logs cannot be deleted** — no API or CLI command deletes audit logs (automatic rotation cleanup only, retaining 90 days)