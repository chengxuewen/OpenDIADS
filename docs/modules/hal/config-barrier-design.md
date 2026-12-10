# OpenDIADS Config Barrier and LockLevel Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> Generation date: 2026-07-09
> Design goal: allow runtime configuration changes under the premise of RT safety, without relying on developer discipline

---

## Design Principles

LinuxCNC's LockLevel assumes that developers will not initiate structural changes while the RT thread is running — that is trust-based safety. OpenDIADS's Supervisor may issue configuration commands via RPC at any time, so we cannot rely on that trust.

Two mechanisms cooperate to guarantee safety:

1. **Config Barrier**: all configuration changes are queued and applied only at RT cycle boundaries — it is physically impossible to inject mid-cycle
2. **LockLevel enforcement**: the `Run` level rejects all RPC configuration requests, without waiting for the barrier

---

## 1. Config Barrier

### Problem scenario

```
Supervisor via RPC: loadComponent("new-sensor")
                          │
  RT thread mid-cycle:    │
    read()  ──────────┐   │
    update() ───┐     │   │
    write() ───┐│     │   │   ← is new-sensor injected here?
               ▼▼     ▼   ▼
              funct_list modified → segfault / reading half-initialized data
```

### Solution: configuration queue + batch application at cycle boundaries

```
   RT cycle boundary ──┐
                       ▼
┌──────────────────────────────────────────┐
│  apply_pending_config()                  │
│  ├─ drain pending_config queue           │
│  ├─ rebuild Arc<FunctList>               │
│  └─ publish Signal "config.applied"      │
├──────────────────────────────────────────┤
│  read_barrier()                          │
│  for func in funct_list { func.read() }  │
│  for func in funct_list { func.update() }│
│  for func in funct_list { func.write() } │
│  write_barrier()                         │
├──────────────────────────────────────────┤
│  sleep_until(next_period)                │
└──────────────────────────────────────────┘
```

**Key guarantees**:
- Configuration changes happen only in `apply_pending_config()` — **before** `read_barrier()`
- Throughout the RT cycle `funct_list` is read-only (`Arc<T>`)
- The Supervisor confirms that a change has taken effect via a Signal at the start of the next cycle

### Implementation

```rust
struct HalCore {
    /// Currently effective configuration. The RT thread only reads it.
    config: Arc<HalConfig>,

    /// Queue of configuration commands pending application. Supervisor RPC → tx, RT thread drains.
    pending_config: crossbeam::channel::Receiver<ConfigCommand>,
    config_tx: crossbeam::channel::Sender<ConfigCommand>,
}

/// Safely clonable configuration snapshot
struct HalConfig {
    components: Vec<Arc<dyn HalComponent>>,
    funct_list: Vec<FunctEntry>,
    signals: HashMap<String, SignalDef>,
    threads: Vec<HalThread>,
    lock_level: LockLevel,
    generation: u64,  // incrementing, used by the Supervisor to confirm
}

enum ConfigCommand {
    LoadComponent { name: String, comp_type: String, config: Value },
    ConfigureComponent { name: String, params: Value },
    UnloadComponent { name: String },
    LinkPin { pin: String, signal: String },
    UnlinkPin { pin: String },
    AddFunction { component: String, function: FunctionSlot, thread: String, position: Option<String> },
    RemoveFunction { component: String, function: FunctionSlot, thread: String },
    SetLockLevel { level: LockLevel },
}

impl HalCore {
    fn rt_cycle(&mut self) {
        // Phase 0: apply all queued configuration changes
        let mut new_config = None;
        for cmd in self.pending_config.try_iter() {
            new_config = Some(self.apply_config_command(
                new_config.unwrap_or_else(|| (*self.config).clone()),
                cmd,
            ));
        }
        if let Some(cfg) = new_config {
            self.config = Arc::new(cfg);
            // notify the Supervisor that the configuration has taken effect
            // publish_signal("config.generation", HalValue::U64(self.config.generation));
        }

        // Phase 1–4: normal RT cycle
        self.read_barrier();
        for entry in &self.config.funct_list {
            match entry.function {
                FunctionSlot::Read   => entry.component.read(),
                FunctionSlot::Update => entry.component.update(),
                FunctionSlot::Write  => entry.component.write(),
            }
        }
        self.write_barrier();
    }

    fn apply_config_command(
        &self,
        mut cfg: HalConfig,
        cmd: ConfigCommand,
    ) -> HalConfig {
        match cmd {
            ConfigCommand::SetLockLevel { level } => {
                cfg.lock_level = level;
            }
            ConfigCommand::LoadComponent { name, comp_type, config } => {
                // check lock_level
                if cfg.lock_level >= LockLevel::Run {
                    log::error!("Cannot load component in Run mode");
                    return cfg;
                }
                let component = self.instantiate_component(&name, &comp_type, &config);
                cfg.components.push(component);
            }
            ConfigCommand::LinkPin { pin, signal } => {
                if cfg.lock_level >= LockLevel::Params {
                    log::error!("Cannot link pins in Params/Run mode");
                    return cfg;
                }
                // rebuild the signal mapping...
        cfg.generation += 1;
        cfg
    }

    /// Batch atomic application: all-or-nothing semantics
    /// If any single command fails, the entire batch rolls back to the current Arc<HalConfig>
    /// success → return a new Arc<HalConfig> replacing the old value via RCU
    /// failure → keep the old Arc<HalConfig>, return PartialFailure
    fn apply_config_batch<const N: usize>(
        &self,
        cmds: [ConfigCommand; N]
    ) -> Arc<HalConfig> {
        let mut new_cfg = (*self.config).clone();
        new_cfg.generation += 1;
        let mut failures = Vec::new();

        for cmd in &cmds {
            match Self::apply_single(&mut new_cfg, cmd) {
                Ok(_) => {}
                Err(e) => {
                    failures.push((cmd.name(), e));
                }
            }
        }

        if failures.is_empty() {
            Arc::new(new_cfg)
        } else {
            // ponytail: all-or-nothing rollback → keep old Arc, notify Supervisor
            self.notify_supervisor(ConfigStatus::PartialFailure {
                generation: self.config.generation + 1,
                attempted: N,
                succeeded: N - failures.len(),
                failures,
            });
            Arc::clone(&self.config)  // rollback: keep the old configuration
        }
    }

    /// The Supervisor calls this method to initiate a configuration change
    fn submit_config(&self, cmd: ConfigCommand) -> Result<ConfigStatus> {
        self.config_tx.send(cmd)
            .map(|_| ConfigStatus::Pending {
                current_generation: self.config.generation,
            })
            .map_err(|_| Error::ConfigQueueFull)
    }
}

#[derive(Serialize)]
enum ConfigStatus {
    /// Enqueued, waiting for application in the next cycle
    Pending { current_generation: u64 },
    /// Applied (confirmed via the config.generation Signal)
    Applied { generation: u64 },
    /// Rejected (hardware/permission/CAPABILITY insufficient)
    Rejected { reason: String },
    /// Batch partly failed: all-or-nothing rollback (keep the old configuration)
    PartialFailure {
        generation: u64,
        attempted: usize,
        succeeded: usize,
        failures: Vec<(String, Error)>,
    },
}
```

---

## 2. LockLevel: configuration permission tiers

Retain LinuxCNC's LockLevel concept, but change the semantics from "runtime lock" to "configuration permission tiers".

```rust
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
enum LockLevel {
    None   = 0,   // unrestricted. Forbidden in production.
    Load   = 1,   // allow structural changes: loadComponent, unloadComponent
    Config = 2,   // allow configuration: configureComponent, linkPin, addFunction
    Params = 3,   // allow parameter changes only: configureComponent (parameter part only)
    Run    = 4,   // read-only. Rejects all RPC configuration requests.
    All    = 5,   // special: fully locked. Even configureComponent parameter changes are rejected.
}
```

### LockLevel execution path

```
Supervisor RPC: configureComponent("motion", { "max_vel": 1000 })
                          │
                          ▼
              ┌───────────────────────┐
              │ lock_level >= Run?    │
              │  YES → reject (immediate)  ← bypasses queue, no pending
              │  NO  → enqueue        │
              └───────────────────────┘
                          │
                          ▼
              ┌───────────────────────┐
              │ Config Barrier        │
              │  applied at next      │
              │  cycle boundary       │
              └───────────────────────┘
```

**Comparison with LinuxCNC**:

| | LinuxCNC | OpenDIADS |
|---|---|---|
| `Run` level | Only structural changes prohibited; parameter changes allowed | Rejects all RPC configuration (even parameter changes) |
| Execution timing | Immediately on call (requires developer discipline) | At the Config Barrier boundary (enforced) |
| Downgrade method | `hal_set_lock(LOCK_NONE)` → modify → `hal_set_lock(LOCK_RUN)` | `deactivateComponent` → `setLockLevel(None)` → modify → `setLockLevel(Run)` → `activateComponent` |
| Overreach handling | Return an error code (trust-based) | MarshaError (enforced) |

### LockLevel state machine

```
                         setLockLevel(All)
                         ┌──────────────────┐
                         ▼                  │
  None ──► Load ──► Config ──► Params ──► Run ──► All
    ▲        ▲        ▲          ▲          ▲        │
    │        │        │          │          │        │
    └────────┴────────┴──────────┴──────────┴────────┘
                    setLockLevel(lower)
             (allowed only after deactivateComponent)
```

---

## 3. Config Generation confirmation

How the Supervisor confirms that the configuration has taken effect:

```
Supervisor                                     HalCore (RT)
    │                                              │
    │── RPC: loadComponent("new-sensor") ────────►│
    │◄── { status: "pending", generation: 42 } ────│
    │                                              │
    │── subscribe Signal "config.generation" ────►│
    │                                              │
    │                                              │── [RT cycle boundary]
    │                                              │── apply_pending_config()
    │                                              │── config.generation = 43
    │                                              │── publish Signal "config.generation" = 43
    │◄── Signal: config.generation = 43 ───────────│
    │                                              │
    │── RPC: getSnapshot ────────────────────────►│
    │◄── { components: [..., "new-sensor"] } ──────│
    │                                              │
    │   ✅ confirmed: "new-sensor" is in effect     │
```

---

## 4. Relation to the Scan Barrier

Config Barrier and Scan Barrier are two independent yet cooperating mechanisms:

| | Config Barrier | Scan Barrier |
|---|---|---|
| **Purpose** | Safely apply configuration changes | I/O image consistency |
| **Execution timing** | RT cycle boundary (before read_barrier) | Within the RT cycle (read → ... → write) |
| **Protected objects** | funct_list, signals, threads | I/O image table, Signal values |
| **LockLevel interaction** | LockLevel ≥ Run → reject enqueue | Irrelevant |
| **Origin** | LinuxCNC hal_set_lock + concurrency safety | OpenPLC bufferLock |

```
RT cycle timeline:

  [apply_config] [read_barrier] [functions...] [write_barrier] [sleep]
   ▲ ▲           ▲
   │ │           └── Scan Barrier begins
   │ └── Config Barrier: safety boundary. Mid-cycle entry forbidden.
   └── Configuration queue drained, Arc<HalConfig> rebuilt
```

---

## 5. Design decision record

| Decision | Rationale |
|------|------|
| Config Barrier rather than real-time application | Mid-cycle configuration change = segfault risk. Queue + batch application at cycle boundaries is the minimal safety guarantee |
| LockLevel from runtime lock → permission tiers | LinuxCNC's LockLevel relies on developers calling it at the right moment; OpenDIADS as a multi-process system must enforce |
| `Run` level rejects all RPC (including parameter changes) | LinuxCNC allows parameter changes in Run (hal_set_pin), but that is the safety default of a single-process model. A multi-process Supervisor must explicitly downgrade to `Params` to allow it |
| Config Generation increment + Signal confirmation | An asynchronous system must be observable — the Supervisor cannot rely on "probably took effect". The G number increments + Signal provides deterministic confirmation |
| pending_config uses a bounded channel | Prevents the Supervisor from piling up configuration commands without limit. Queue full → ConfigQueueFull error (the Supervisor retries on its own) |
| Downgrade path forces deactivateComponent | Prevents lowering the lock during runtime from letting half-initialized components enter the RT cycle — stop all components first, then change the configuration |