# OpenDIADS Runtime IPC Security Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.
>
> OpenDIADS ruling overlay (D191/D204/D206/D207/D212): this donor IPC-security design is
> host/gateway reference input, not the OpenDIADS security ruling surface. D191 requires all
> privileged operations (force/clear, variable write, pause/resume/step/breakpoints, stop/
> restart, reload, D165/D199/D206/D208 warm update, D167 boot update/slot switch, security/
> deployment configuration changes) to pass through an authenticated/authorized/replay- and
> freshness-protected host/transport gateway with least-privilege roles, secure channel/
> integrity, default-deny exposure, explicit local-trust/non-production simulation mode, and
> fail-closed behavior; the core stays crypto-free/security-agnostic. D207 splits privileged
> audit (synchronous durable append-only tamper-evident fail-closed, never dropped, allowed
> and denied operations, host time + controller tick + timeline identity, no secrets) from
> asynchronous droppable diagnostic/telemetry logs (loss counters/alerts, never privileged
> audit evidence). D204 signed deployment manifest and D205 anti-rollback floor bind to the
> D167 hardware-root boot chain; D206 warm-update commit capability/fencing/serialization/
> durable write-ahead audit; D212 protected boot token/epoch/reset cause fences stale
> sessions/caches/capabilities. Exact role matrix/token/transport configs and implementations
> remain host/L5 work pending explicit code authorization.


> Generated: 2026-07-15
> Design goal: define the security model for Runtime inter-process communication, covering UDS authentication, Zenoh transport encryption, ConfigCommand permission control, and audit trails

---

> **D227-D251 ruling sync (2026-12-17, informative; implementation owed):** D238 requires a
> maintained versioned threat model (assets, trust boundaries, data flows, STRIDE + ICS/OT
> threats, controls/gaps/residual risk, review triggers); D239 defines one versioned key/
> session/authn contract (key hierarchy/lifecycle, high-entropy nonces/sequence freshness,
> binding/expiry, replay protection, rotation/revocation/zeroization, production hardware key
> storage vs explicit simulation, fail-closed behavior); D240 makes safety-stop paths bypass
> gateway auth/fail-closed audit while restart/mutation/remote stop stay fail-closed; D241
> requires secure-by-default listeners (off/loopback; non-loopback needs config+auth+TLS/mTLS+
> limits) and redacted data; D242 requires untrusted-input/path/resource limits and negative/
> fuzz tests; D244 places OPC UA/fieldbus profiles at host/L5; D247 requires layered security
> verification tests; D251 sequences implementation after enablers. Core stays security-agnostic.

## Design principles

The OpenDIADS Runtime is a multi-process architecture: the Agent (control plane), the Runtime (RT data plane), the HMI panel, and the debug bridge each run in a different process or even on a different host. The core principles of IPC security:

1. **Least privilege**: every process holds only the minimum privilege needed to do its job
2. **Defense in depth**: transport-layer authentication + message-layer authorization + operation auditing, three layers that do not depend on each other
3. **Zero trust**: no IPC peer is assumed trustworthy, including processes on the same host
4. **Zero cost on the RT path**: security checks never enter the RT data plane (the L1 path has neither authentication nor authorization)

---

## 1. IPC topology

```
┌──────────────────────────────────────────────────────────┐
│                        Same host                         │
│                                                          │
│  ┌─────────────┐  UDS + SO_PEERCRED   ┌──────────────┐   │
│  │    Agent    │ ◄──────────────────► │   Runtime    │   │
│  │ (control)   │                      │  (RT plane)  │   │
│  └──────┬──────┘                      └──────────────┘   │
│         │                                                │
│         │        UDS + HMAC Token                        │
│         ├────────────────────────────────────► HMI       │
│         │                                                │
│         ├────────────────────────────────────► Debug     │
│                                                          │
├──────────────────────────────────────────────────────────┤
│                  Cross-host (Phase 3+)                   │
│                                                          │
│  Agent ──── Zenoh mTLS ──── Zenoh Router ────►           │
│  Runtime ──── Zenoh mTLS ──── remote Agent ────►         │
└──────────────────────────────────────────────────────────┘
```

Same-host communication uses Unix Domain Socket; cross-host communication uses Zenoh over mTLS. The two paths use different authentication mechanisms but share one authorization model and one audit framework.

---

## 2. UDS transport-layer authentication: SO_PEERCRED

### Principle

The Linux UDS `SO_PEERCRED` option lets the server obtain the peer process's PID, UID, and GID right after accept. This is an unforgeable identity credential supplied by the kernel — more reliable than an application-layer token.

```rust
use std::os::unix::net::UnixStream;
use std::os::unix::io::AsRawFd;

/// Get the peer process credentials from a UDS connection
fn peer_cred(stream: &UnixStream) -> Result<(u32, u32, u32)> {
    // libc::getsockopt returns (pid, uid, gid)
    // the kernel guarantees: an unprivileged process cannot forge them
    let cred = unsafe {
        let mut cred: libc::ucred = std::mem::zeroed();
        let mut len = std::mem::size_of::<libc::ucred>() as u32;
        let ret = libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            &mut cred as *mut _ as *mut libc::c_void,
            &mut len,
        );
        if ret != 0 {
            return Err(io::Error::last_os_error());
        }
        cred
    };
    Ok((cred.pid, cred.uid, cred.gid))
}
```

### Permission mapping table

The Agent keeps a static process whitelist that defines which UIDs may act in which roles:

```yaml
# /etc/opendiads/security.yaml
roles:
  controller:
    allowed_uids: [0]                 # only root may run the RT Runtime
    allowed_paths: ["/usr/lib/opendiads/controller"]
  supervisor:
    allowed_uids: [0, 1000]           # root or the opendiads user
    allowed_paths: ["/usr/lib/opendiads/supervisor"]
  hmi:
    allowed_uids: [1000, 1001]        # operator users
    allow_unauthenticated: false      # anonymous connections are not allowed
  debug:
    allowed_uids: [1000]              # developer user only
    max_connections: 3                # cap the number of debug connections
```

### Connection verification flow

```
1. Peer connects to the UDS
2. Agent calls SO_PEERCRED right after accept()
3. Read (pid, uid, gid)
4. Verify through /proc/<pid>/exe that the executable path matches the whitelist
5. Check whether the uid is in the role's allowed_uids
6. Check whether the connection count exceeds the limit (e.g. debug allows at most 3)
7. All checks pass -> issue a SessionToken (HMAC signed, with an expiry time)
8. Subsequent messages carry the SessionToken, avoiding a repeated SO_PEERCRED
```

---

## 3. HMAC SessionToken

SO_PEERCRED is only available while the connection is being established. Subsequent messages use an HMAC-SHA256 signed SessionToken, which both cuts system calls and supports message-level replay protection.

```rust
use hmac::{Hmac, Mac};
use sha2::Sha256;
use rand::Rng;

type HmacSha256 = Hmac<Sha256>;

struct SessionToken {
    pub token: Vec<u8>,       // HMAC signature
    pub expires_at: u64,      // expiry timestamp (ms)
    pub role: Role,
    pub session_id: u64,      // randomly generated session ID, used for revocation
}

#[derive(Clone, Debug, PartialEq)]
enum Role { Runtime, Agent, Hmi, Debug }

struct TokenManager {
    secret: Vec<u8>,          // generated from /dev/urandom at process startup
    issued: Mutex<HashMap<u64, SessionInfo>>,
}

impl TokenManager {
    fn issue(&self, role: Role, ttl_ms: u64) -> SessionToken {
        let session_id = rand::thread_rng().gen::<u64>();
        let expires_at = now_ms() + ttl_ms;
        let mut mac = HmacSha256::new_from_slice(&self.secret).unwrap();
        mac.update(&session_id.to_le_bytes());
        mac.update(&(role.clone() as u8).to_le_bytes());
        mac.update(&expires_at.to_le_bytes());
        let token = mac.finalize().into_bytes().to_vec();

        self.issued.lock().insert(session_id, SessionInfo {
            role: role.clone(),
            expires_at,
        });

        SessionToken { token, expires_at, role, session_id }
    }

    fn verify(&self, token: &SessionToken) -> Result<Role> {
        // 1. check expiry
        if now_ms() > token.expires_at {
            return Err(AuthError::Expired);
        }
        // 2. check revocation
        let issued = self.issued.lock();
        if !issued.contains_key(&token.session_id) {
            return Err(AuthError::Revoked);
        }
        // 3. verify the HMAC signature
        let mut mac = HmacSha256::new_from_slice(&self.secret).unwrap();
        mac.update(&token.session_id.to_le_bytes());
        mac.update(&(token.role.clone() as u8).to_le_bytes());
        mac.update(&token.expires_at.to_le_bytes());
        mac.verify_slice(&token.token).map_err(|_| AuthError::InvalidSignature)?;
        // ponytail: HMAC signature verification is O(1) and never enters the RT path
        Ok(token.role.clone())
    }
}
```

### Token TTL

| Role | Default TTL | Notes |
|------|---------|------|
| Runtime | Unlimited (process lifetime) | an RT process restart means a new connection, no expiry needed |
| Agent | 24h | control-plane process, stable connection |
| HMI | 1h | operator session, auto sign-out on timeout |
| Debug | 15min | debug session, short lived |

### Revocation mechanism

The Agent supports revoking a specific session_id over RPC, used for security incident response:

```rust
fn revoke_session(&self, session_id: u64) -> Result<()> {
    self.issued.lock().remove(&session_id);
    // record an audit event
    self.audit.record(AuditEvent {
        action: "session_revoked",
        resource: format!("session:{:x}", session_id),
        result: AuditResult::Success,
        ..Default::default()
    });
    Ok(())
}
```

---

## 4. Zenoh mTLS (cross-host transport)

Phase 3 cross-host communication uses Zenoh's mTLS transport layer. Each node holds a certificate issued by the OpenDIADS CA, with the role embedded in the certificate.

### Certificate structure

```yaml
# Zenoh mTLS certificate extensions
subject:
  commonName: "controller-01.factory-a"
  organization: "OpenDIADS"
  organizationalUnit: "Runtime"

x509_extensions:
  # custom X.509 v3 extension: role claim
  opendiads_role: "controller"    # supervisor | controller | hmi | debug
  opendiads_node_id: "ctrl-01"
  # constraint: only connections to a specific domain are allowed
  opendiads_domain: "l1.control.reactor_a"
```

### Zenoh configuration

```yaml
# zenoh-mtls.yaml
mode: peer
transport:
  tls:
    # mTLS: mutual certificate verification
    client_auth: required
    trusted_ca: /etc/opendiads/ca.crt
    client_cert: /etc/opendiads/node.crt
    client_key: /etc/opendiads/node.key
    # certificate revocation list
    crl: /etc/opendiads/ca.crl
    # cipher suite restrictions
    ciphersuites: "TLS_AES_256_GCM_SHA384:TLS_CHACHA20_POLY1305_SHA256"
    # minimum TLS version
    min_tls_version: "1.3"
```

### Connection verification hook

Zenoh allows registering a connection verification callback, run after the TLS handshake completes and before data exchange starts:

```rust
// pseudocode: Zenoh mTLS connection verification hook
fn verify_peer_cert(cert: &x509::Certificate) -> Result<()> {
    // 1. standard X.509 chain verification (CA signature + validity + CRL)
    cert.verify_chain(&trusted_ca)?;

    // 2. extract the OpenDIADS custom extensions
    let role = cert.extension("opendiads_role")?;
    let domain = cert.extension("opendiads_domain")?;

    // 3. role match check
    //    Runtime may only connect to an Agent in the same domain
    //    HMI may only connect to the control plane (never the RT path)
    match (local_role, remote_role) {
        (Role::Controller, Role::Supervisor) if domain_matches(local_domain, remote_domain) => Ok(()),
        (Role::Supervisor, Role::Controller) if domain_matches(local_domain, remote_domain) => Ok(()),
        (Role::Supervisor, Role::Hmi) => Ok(()),
        _ => Err(AuthError::RoleMismatch),
    }
}
```

---

## 5. ConfigCommand authorization model (donor reference; D191 gateway/replay/roles overlay above governs)

Every configuration command sent over RPC (`loadComponent`, `configureComponent`, `linkPin`, etc.) must pass an authorization check. The authorization model is based on RBAC (Role-Based Access Control); the permission matrix is:

### Permission matrix

| Action | Runtime | Agent | HMI | Debug |
|------|:----------:|:----------:|:---:|:-----:|
| `loadComponent` | No | Yes | No | No |
| `unloadComponent` | No | Yes | No | No |
| `configureComponent` | Yes (self only) | Yes | No | Yes (debug components only) |
| `linkPin` | No | Yes | No | No |
| `activateComponent` | Yes (self only) | Yes | No | No |
| `deactivateComponent` | Yes (self only) | Yes | No | Yes (debug components only) |
| `getSnapshot` | Yes (self only) | Yes | Yes (restricted view) | Yes |
| `readSignal` | Yes | Yes | Yes (monitor domain only) | Yes |
| `writeSignal` | Yes (OWN type only) | Yes | No | Yes (debug Signals only) |
| `revokeSession` | No | Yes | No | No |

### Authorization implementation

```rust
struct Authorizer {
    role_map: HashMap<Role, HashSet<Action>>,
}

impl Authorizer {
    fn check(&self, role: &Role, action: &Action, resource: &str) -> Result<()> {
        // 1. does the role hold the base permission for this action
        if !self.role_map.get(role).map_or(false, |actions| actions.contains(action)) {
            return Err(AuthorizationError::ActionDenied {
                action: action.clone(),
                role: role.clone(),
            });
        }
        // 2. resource scope check
        match (role, action, resource) {
            // HMI may only read Signals in the monitor domain
            (Role::Hmi, Action::ReadSignal, res) if !res.starts_with("monitor.") => {
                return Err(AuthorizationError::ResourceDenied { resource: res.to_string() });
            }
            // Runtime may only configure its own components
            (Role::Controller, Action::ConfigureComponent, res) if !res.starts_with("self.") => {
                return Err(AuthorizationError::ResourceDenied { resource: res.to_string() });
            }
            _ => {}
        }
        Ok(())
    }
}
```

### Security domain restriction

A ConfigCommand must also match the current node's Security Domain (see `hal/industrial-qos-design.md` §5). A cross-domain configuration command is silently rejected:

```rust
fn check_domain(cmd: &ConfigCommand, node_domain: &str) -> Result<()> {
    let cmd_domain = cmd.metadata.get("domain").unwrap_or("default");
    if cmd_domain != node_domain && !node_domain.starts_with("admin.") {
        return Err(AuthorizationError::DomainMismatch {
            cmd_domain: cmd_domain.to_string(),
            node_domain: node_domain.to_string(),
        });
    }
    Ok(())
}
```

---

## 6. Audit event model (donor reference; D191/D206/D207/D225 channel split/durability overlay above governs)

Every security-sensitive operation (authentication success/failure, authorization denial, configuration change, session revocation) must record an audit event. The audit log cannot be modified and cannot be deleted.

### Audit event schema

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
struct AuditEvent {
    /// ISO 8601 timestamp, ordered with CLOCK_MONOTONIC
    pub timestamp: String,
    /// event sequence number (monotonically increasing, used to detect log tampering)
    pub sequence: u64,
    /// event origin: process PID + node ID
    pub source: SourceId,
    /// acting subject
    pub actor: Actor,
    /// operation type
    pub action: ActionKind,
    /// operation target
    pub resource: String,
    /// operation result
    pub result: AuditResult,
    /// extended metadata (e.g. failure reason, request parameter digest)
    pub metadata: BTreeMap<String, String>,
    /// SHA-256 of the previous event (blockchain-style integrity chain)
    pub prev_hash: String,
    /// SHA-256 of this entry (prev_hash + all fields of this entry)
    pub hash: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct SourceId {
    pub node_id: String,
    pub pid: u32,
    pub role: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
enum Actor {
    User { uid: u32, username: String },
    Process { pid: u32, role: String },
    System,  // operation triggered internally by the Runtime
}

#[derive(Clone, Debug, Serialize, Deserialize)]
enum AuditResult {
    Success,
    Denied { reason: String },
    Failed { error: String },
}
```

### Integrity chain

The audit log uses a blockchain-style hash chain to prevent after-the-fact tampering:

```rust
struct AuditLog {
    entries: Vec<AuditEvent>,
    last_hash: String,
}

impl AuditLog {
    fn append(&mut self, mut event: AuditEvent, prev_hash: &str) {
        event.sequence = self.entries.len() as u64 + 1;
        event.prev_hash = prev_hash.to_string();
        // compute the SHA-256 of this entry
        let serialized = serde_json::to_string(&event).unwrap();
        event.hash = {
            let mut hasher = Sha256::new();
            hasher.update(prev_hash.as_bytes());
            hasher.update(serialized.as_bytes());
            hex::encode(hasher.finalize())
        };
        self.last_hash = event.hash.clone();
        self.entries.push(event);
    }

    /// verify the integrity of the whole log
    fn verify(&self) -> bool {
        let mut prev = "0".repeat(64);
        for entry in &self.entries {
            if entry.prev_hash != prev { return false; }
            let serialized = serde_json::to_string(entry).unwrap();
            let mut hasher = Sha256::new();
            hasher.update(prev.as_bytes());
            hasher.update(serialized.as_bytes());
            if entry.hash != hex::encode(hasher.finalize()) { return false; }
            prev = entry.hash.clone();
        }
        true
    }
}
```

### Audit event categories

| Category | Event | Record level | Notes |
|------|------|---------|------|
| Authentication | `auth_success` | Info | UDS connection authenticated |
| Authentication | `auth_failure` | Warning | UDS authentication failed (whitelist mismatch) |
| Authentication | `token_issued` | Info | HMAC SessionToken issued |
| Authentication | `token_revoked` | Warning | session revoked (security incident response) |
| Authorization | `action_denied` | Warning | operation denied for insufficient permission |
| Authorization | `domain_mismatch` | Warning | cross-security-domain operation rejected |
| Configuration | `component_loaded` | Info | component loaded |
| Configuration | `component_unloaded` | Info | component unloaded |
| Configuration | `config_changed` | Info | parameter changed |
| Security | `cert_expired` | Error | mTLS certificate expired |
| Security | `crl_updated` | Info | certificate revocation list updated |
| Security | `rate_limit_hit` | Warning | connection rate limit triggered |

---

## 7. Phase 1 minimum security set

Phase 1 does not implement every security mechanism, only the minimum viable subset:

| Mechanism | Phase 1 | Phase 2 | Phase 3+ |
|------|:-------:|:-------:|:--------:|
| SO_PEERCRED authentication | Yes | Yes | Yes |
| Process whitelist | Yes (hardcoded) | Yes (YAML config) | Yes |
| HMAC SessionToken | No (SO_PEERCRED only) | Yes | Yes |
| Permission matrix | Yes (simplified) | Yes (full) | Yes |
| Audit log (in memory) | Yes | Yes | Yes |
| Audit log (persistent) | No | Yes (syslog) | Yes (journald) |
| Audit integrity chain | No | Yes | Yes |
| Zenoh mTLS | Not applicable | Not applicable | Yes |
| Certificate revocation | Not applicable | Not applicable | Yes |
| Rate limiting | No | Yes | Yes |

---

## 8. Design decision record

| Decision | Rationale |
|------|------|
| SO_PEERCRED as the basis of UDS authentication | an unforgeable credential supplied by the kernel, more reliable than an application-layer token. No extra network overhead |
| HMAC SessionToken supplementing SO_PEERCRED | avoids a system call (getsockopt) on every message, and adds message-level replay protection |
| Zenoh mTLS as cross-host transport security | Zenoh supports mTLS natively, no extra tunnel needed. The certificate embeds role information, so one handshake completes authentication + authorization |
| Permission matrix based on RBAC | industrial scenarios have fixed roles (Runtime/Agent/HMI/Debug), RBAC is enough, no need for the flexibility overhead of ABAC |
| Audit log using a blockchain-style hash chain | industrial compliance requires the audit log to be tamper-proof. A SHA-256 hash chain costs very little (one O(1) hash per entry), optional in Phase 1 |
| Security checks never enter the RT data plane | the RT thread (SCHED_FIFO) must not carry authentication/authorization overhead. All security checks complete on the control plane, the RT path only moves pure data |
| Certificate revocation uses CRL rather than OCSP | OCSP needs a real-time network request and causes authentication failure when the industrial network is interrupted. CRL freshness is sufficient (certificate change frequency is low in industrial environments) |