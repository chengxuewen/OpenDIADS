# OpenDIADS ROS2 Actions Mapping Design

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> Generated: 2026-07-09
> Design goal: implement ROS2 Action semantics by composing the existing three primitives (RPC + StreamChannel + Signal), without introducing a fourth primitive

---

## Design Principles

A ROS2 Action is not a new **communication pattern** but an **orchestration pattern** — it combines four phases: Goal (initiate), Feedback (periodic progress), Result (final outcome), and Cancel (abort).

The three OpenDIADS HAL primitives already provide every communication capability an Action needs:
- **RPC**: Goal initiation, Cancel, Result retrieval
- **StreamChannel**: periodic Feedback stream
- **Signal**: status change notification (running / done / cancelled / error)

Adding a fourth primitive would grow the amw trait by 5 methods, while the semantics are fully assemblable from the existing primitives.

---

## 1. Action Semantic Decomposition

```
                    ┌─────────────────────────┐
                    │      ROS2 Action         │
                    └───────────┬─────────────┘
                                │
        ┌───────────────────────┼───────────────────────┐
        │                       │                       │
        ▼                       ▼                       ▼
┌───────────────┐    ┌─────────────────────┐    ┌──────────────┐
│     RPC       │    │    StreamChannel     │    │    Signal    │
│               │    │                     │    │              │
│ start_action  │    │ action.{id}.feedback │    │ action.{id}. │
│   → action_id │    │  periodic progress   │    │   status     │
│               │    │                     │    │              │
│ cancel_action │    │ "homing 60% done"    │    │ running /    │
│               │    │ "current axis: Y"    │    │ done /       │
│ get_result    │    │                     │    │ cancelled /  │
│   → result    │    │                     │    │ error        │
└───────────────┘    └─────────────────────┘    └──────────────┘
```

### Sequence Diagram

```
Client                          ActionServer                       HAL
  │                                  │                              │
  │── start_action(goal) ──────────►│                              │
  │                                  │── RPC: home_axis.start ────►│
  │                                  │◄── { action_id: "H001" } ───│
  │◄── { action_id: "H001" } ───────│                              │
  │                                  │                              │
  │                                  │── Signal: action.H001.status│
  │◄── Signal "running" ────────────│   = "running"               │
  │                                  │                              │
  │                                  │── Stream: action.H001.fb ──►│
  │◄── Stream { progress: 0.4 } ────│── Stream { progress: 0.4 } ─│
  │◄── Stream { progress: 0.8 } ────│── Stream { progress: 0.8 } ─│
  │◄── Stream { progress: 1.0 } ────│── Stream { progress: 1.0 } ─│
  │                                  │                              │
  │                                  │── Signal: action.H001.status│
  │◄── Signal "done" ───────────────│   = "done"                  │
  │                                  │                              │
  │── get_result(H001) ────────────►│                              │
  │                                  │── RPC: home_axis.get_result►│
  │                                  │◄── { success: true } ───────│
  │◄── { success: true } ───────────│                              │
```

### Cancellation Sequence

```
Client                          ActionServer                       HAL
  │                                  │                              │
  │── cancel_action(H001) ─────────►│                              │
  │                                  │── RPC: home_axis.cancel ───►│
  │                                  │◄── { accepted: true } ──────│
  │◄── { accepted: true } ──────────│                              │
  │                                  │                              │
  │                                  │── Signal: action.H001.status│
  │◄── Signal "cancelled" ──────────│   = "cancelled"             │
  │                                  │                              │
  │                                  │── Stream: action.H001.fb ──►│
  │◄── Stream { progress: 0.5 } ────│── Stream { progress: 0.5 } ─│
  │    (final feedback)              │                              │
```

---

## 2. Industrial Scenario Mapping

| Industrial scenario | Goal | Feedback | Result | Cancel | Typical duration |
|----------|------|----------|--------|--------|----------|
| **Homing** | "home axis X" | current position, phase (fast/slow) | success + home offset | emergency stop | 5–30s |
| **Tool change** | "tool number 3" | magazine rotation angle | success + tool offset | stop rotation | 2–10s |
| **Calibration** | "sensor calibration" | sampling progress, residual | calibration parameters | keep old parameters | 10–120s |
| **Firmware upgrade** | "hex file path" | write progress, sector number | checksum + version | rollback | 30–300s |
| **Trajectory execution** | "G-code file path" | current line number, axis position | completion + executed lines | pause → cancel | variable |
| **Preheat** | "target temperature 200°C" | current temperature, power | reached and stable | stop heating | 30–600s |

---

## 3. ActionBuilder (Application-Layer Convenience API)

ActionBuilder **is not part of the HAL protocol** — it is an optional library in `packages/hal-action/` that composes RPC + StreamChannel + Signal to implement Action semantics.

```rust
/// Application-layer Action builder composing the three HAL primitives
pub struct ActionBuilder {
    amw: Arc<dyn AmwMiddleware>,
}

/// Action handle — returned after start
pub struct ActionHandle {
    pub action_id: String,
    feedback_rx: Box<dyn StreamReader>,      // StreamChannel feedback
    status_sub: Subscription,                 // Signal status changes
    result_pending: oneshot::Receiver<Result<Vec<u8>>>,
}

impl ActionBuilder {
    /// Start an Action
    ///
    /// Internally:
    /// 1. RPC: {method}_start → obtain action_id
    /// 2. subscribe Signal: action.{action_id}.status
    /// 3. open StreamChannel: action.{action_id}.feedback
    pub async fn start(
        &self,
        action_name: &str,         // "home_axis"
        goal: &[u8],               // FlatBuffers-serialized Goal
        timeout_ms: u64,
    ) -> Result<ActionHandle> {
        // 1. Initiate Goal
        let rpc_method = format!("{}.start", action_name);
        let response = self.amw.call_rpc(&rpc_method, goal, timeout_ms)?;
        let action_id = parse_action_id(&response)?;

        // 2. Subscribe to the status Signal
        let status_signal = format!("action.{}.status", action_id);
        let status_sub = self.amw.subscribe_signal(&status_signal, |val, _ts| {
            if let HalValue::S32(status) = val {
                match status {
                    0 => log::info!("Action started"),
                    1 => log::info!("Action completed"),
                    2 => log::warn!("Action cancelled"),
                    3 => log::error!("Action error"),
                    _ => {}
                }
            }
        })?;

        // 3. Open the feedback StreamChannel
        let feedback_stream = format!("action.{}.feedback", action_id);
        let feedback_rx = self.amw.open_stream(&feedback_stream)?;

        // 4. Park the Result wait (internally: Signal done → RPC get_result)
        let (tx, rx) = oneshot::channel();
        // ... background task listens for status=done, then calls get_result ...

        Ok(ActionHandle {
            action_id,
            feedback_rx,
            status_sub,
            result_pending: rx,
        })
    }

    /// Cancel an Action
    pub async fn cancel(
        &self,
        action_name: &str,
        action_id: &str,
    ) -> Result<bool> {
        let rpc_method = format!("{}.cancel", action_name);
        let response = self.amw.call_rpc(
            &rpc_method,
            &serde_json::to_vec(&json!({"action_id": action_id}))?,
            5000,
        )?;
        let result: CancelResponse = serde_json::from_slice(&response)?;
        Ok(result.accepted)
    }

    /// Retrieve the Action result
    pub async fn get_result(
        &self,
        action_name: &str,
        action_id: &str,
        timeout_ms: u64,
    ) -> Result<Vec<u8>> {
        let rpc_method = format!("{}.get_result", action_name);
        self.amw.call_rpc(&rpc_method, &serde_json::to_vec(
            &json!({"action_id": action_id})
        )?, timeout_ms)
    }
}
```

### ActionServer Side (Component trait extension)

```rust
/// Action-capable Components implement additional RPC methods
trait ActionComponent: HalComponent {
    /// List the Actions this component provides
    fn list_actions(&self) -> Vec<ActionDefinition> {
        vec![]
    }

    /// Handle an Action RPC
    fn handle_action_rpc(&self, method: &str, params: &[u8])
        -> Result<Vec<u8>>
    {
        Err(Error::NotSupported)
    }
}

struct ActionDefinition {
    name: String,           // "home_axis"
    goal_schema: String,    // FlatBuffers schema name
    result_schema: String,  // FlatBuffers schema name
    is_cancellable: bool,
}
```

### HomeAxis Action Implementation Example

```rust
impl ActionComponent for HomeAxisComponent {
    fn list_actions(&self) -> Vec<ActionDefinition> {
        vec![ActionDefinition {
            name: "home_axis".into(),
            goal_schema: "HomeAxisGoal".into(),
            result_schema: "HomeAxisResult".into(),
            is_cancellable: true,
        }]
    }

    fn handle_action_rpc(&self, method: &str, params: &[u8])
        -> Result<Vec<u8>>
    {
        match method {
            "home_axis.start" => {
                let goal: HomeAxisGoal = flatbuffers::from_slice(params)?;
                let action_id = format!("home_axis_{}", uuid::Uuid::new_v4());

                // Start the background RT homing task
                self.start_homing(action_id.clone(), goal.axis, goal.speed);

                Ok(serde_json::to_vec(&json!({
                    "action_id": action_id,
                    "accepted": true
                }))?)
            }
            "home_axis.cancel" => {
                let req: CancelRequest = serde_json::from_slice(params)?;
                self.cancel_homing(&req.action_id);
                Ok(serde_json::to_vec(&json!({"accepted": true}))?)
            }
            "home_axis.get_result" => {
                let req: ResultRequest = serde_json::from_slice(params)?;
                let result = self.get_homing_result(&req.action_id)?;
                Ok(flatbuffers::to_vec(&result)?)
            }
            _ => Err(Error::MethodNotFound(method.into())),
        }
    }
}
```

---

## 4. Naming Conventions

```
action.{action_id}.status     # Signal: Action status
action.{action_id}.feedback   # StreamChannel: Action progress
{component}.{action}.start    # RPC: Goal initiation
{component}.{action}.cancel   # RPC: cancellation
{component}.{action}.get_result # RPC: result retrieval
```

**Status codes** (Signal `S32`):

```
0 = running     # Action in progress
1 = done        # completed successfully
2 = cancelled   # cancelled
3 = error       # execution failed
```

---

## 5. Differences from ROS2 Actions

| | ROS2 Action | OpenDIADS Action (Option B) |
|---|---|---|
| Abstraction layer | dedicated primitive (rmw + rclcpp action client/server) | composed primitives (RPC + StreamChannel + Signal) |
| Service discovery | automatic via DDS | registered via amw HalDiscovery |
| Message format | ROS2 `.action` IDL | FlatBuffers schema |
| Cancel mechanism | built-in cancel service | separate RPC |
| Timeout | depends on DDS QoS | `timeout_ms` parameter of `call_rpc` |
| Dependency | requires ROS2 | optional (`packages/hal-action/`) |

---

## 6. Design Decision Record

| Decision | Rationale |
|------|------|
| No fourth primitive | Action = RPC + StreamChannel + Signal composition. A new primitive would bloat the amw trait by 5 methods |
| ActionBuilder in packages/ rather than HAL Core | Action is an application-layer concept and must not be forced into the HAL protocol layer |
| Status via Signal instead of StreamChannel | Status is a single value (latest-value-wins), not a stream. Signal semantics match exactly |
| Feedback via StreamChannel instead of Signal | Feedback needs the full time series (progress tracking); intermediate values must not be dropped |
| ActionComponent trait separate from HalComponent | Not every Component supports Actions. PLC scan and servo thread do not need Action |
| action_id generated by the Server (UUID v4) | Avoids Client collisions and supports idempotent deduplication |