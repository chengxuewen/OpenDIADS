> Split from docs/hal-detailed-design.md (2026-07-15)

## 13. Functional Safety

### 13.1 Background and boundary

**Honest statement**: OpenDIADS is currently at the zero-code planning stage. Certification for IEC 61508 (industrial functional safety) and ISO 13849 (machine safety) requires hundreds of person-years of engineering, third-party certification bodies (TÜV, exida), safety analysis such as FMEDA/FTA/DCCA, and full life-cycle documentation.

**OpenDIADS does not pursue SIL certification**. The sole goal of this design is: **ensure the architecture does not block a future certification path**.

**The current HAL problem**: all data — emergency stop signals, safety gate limits, temperature displays, recipe parameters — is completely equivalent in the HAL and travels the same Signal / StreamChannel path.

```
E-stop button → HAL Signal "safety.estop" → Controller
Limit switch  → HAL Signal "safety.limit" → Controller
Temperature   → HAL Signal "sensor.temp"  → Panel
```

In a SIL system this is unacceptable — safety data must be isolated from non-safety data.

### 13.2 Black Channel model

The core design pattern of IEC 61508 / EN 50159: **the safety layer is superimposed on top of the non-safety channel**.

```
┌────────────────────────────────────────────────┐
│             Safety Layer (SIL 1-3)             │
│                                                │
│  ┌──────────────────────────────────────┐      │
│  │  Safety Protocol                     │      │
│  │  - CRC / sequence number             │      │
│  │  - Timestamp / timeout               │      │
│  │  - Dual-channel cross-check          │      │
│  │  - SIL 3 certified runtime           │      │
│  └──────────────┬───────────────────────┘      │
│                 │                              │
│                 │ transparent byte stream      │
│                 │                              │
└─────────────────┼──────────────────────────────┘
                 │
┌─────────────────┼──────────────────────────────┐
│                 │                              │
│  ┌──────────────┴───────────────────────┐      │
│  │  OpenDIADS HAL (non-safety)          │      │
│  │  Signal / StreamChannel / RPC        │      │
│  │                                      │      │
│  │  HAL responsibilities:               │      │
│  │  - carry bytes (Blob / Array)        │      │
│  │  - guarantee timing (Signal latency) │      │
│  │  - make no safety judgement          │      │
│  └──────────────────────────────────────┘      │
│                                                │
│  ┌──────────────────────────────────────┐      │
│  │  Transport (Zenoh/UDS)               │      │
│  └──────────────────────────────────────┘      │
└────────────────────────────────────────────────┘
```

**The black channel principle**:
- The channel (HAL + Transport) is not required to be safe — it may fail, drop packets, or delay
- The safety layer detects channel faults via CRC, sequence numbers and timeout
- On channel fault the safety layer enters the safe state (e.g. emergency stop)

### 13.3 Three things OpenDIADS does now

#### 13.3.1 Signal metadata flag `safety_integrity`

```rust
struct Signal {
    name: String,
    sig_type: HalPinType,
    readers: Vec<String>,
    writer: Option<String>,
    value: HalValue,

    // ═══ safety flag (new) ═══
    safety_integrity: SafetyIntegrityLevel,  // default SIL0
}

enum SafetyIntegrityLevel {
    SIL0,    // non-safety (e.g. temperature display, recipe parameters)
    SIL1_2,  // safety-related (e.g. safety gate monitoring, light curtain)
    SIL3,    // high safety (e.g. e-stop, safe torque off)
}
```

**What the HAL does with this flag**: routing decisions only — safety signals may get priority transmission, an independent monitoring channel, and a higher log level. **It makes no safety judgement**.

**What the HAL does not do with this flag**: no CRC checking, no redundant voting, no watchdog judgement.

#### 13.3.2 Safety signals transported transparently as `Blob`

The safety layer runtime packs safety data into binary frames with CRC + sequence number + timestamp, and the HAL transports them as `Blob`:

```rust
// safety runtime — above the HAL
let safety_frame = SafetyFrame::new(estop_state, crc, seq_num, timestamp);
let blob = safety_frame.encode();
hal.publish_blob("safety.estop_channel_1", blob)?;

// HAL — does not parse the content, only transports
// the other end:
let blob = hal.subscribe_signal("safety.estop_channel_1")?;
let frame = SafetyFrame::decode(blob)?;
if !frame.validate_crc() {
    emergency_stop();  // channel fault → safe state
}
```

The HAL does not know it is safety data — it only knows it is a `Blob`. The safety protocol is implemented entirely in the safety runtime layer.

#### 13.3.3 STO (Safe Torque Off) independent physical path

**Document statement**: safety outputs go through an independent relay or safety PLC — not through the OpenDIADS HAL.

```
┌────────────────────┐    ┌────────────────────┐
│  Safety PLC        │    │  OpenDIADS HAL     │
│  (SIL 3 certified) │    │  (SIL0)            │
│                    │    │                    │
│  E-stop button ──→ │    │  Temperature ──→   │
│  Safety gate ──→   │    │  Recipe params ──→ │
│  Light curtain ──→ │    │  Axis position ──→ │
│                    │    │                    │
│  Relay output ──→  │    │                    │
│  (physical STO)    │    │                    │
└────────────────────┘    └────────────────────┘
```

**Communication between the safety PLC and OpenDIADS is unidirectional**:
- OpenDIADS reads the safety PLC status (displays e-stop status on the HMI)
- OpenDIADS **does not write** the safety PLC outputs (STO is controlled directly by the safety PLC)

This is typical industrial practice — safety and non-safety networks are physically isolated.

### 13.4 Explicit boundary

| HAL does | HAL does not do |
|--------|---------|
| Transport the safety flag `safety_integrity` metadata | Make safety judgement based on this flag |
| Transport safety frames as `Blob` (transparent) | Parse/validate safety frame content |
| Provide deterministic transmission latency | Claim any SIL level |
| Expose an independent monitoring channel for safety signals | CRC, voting, watchdog judgement |
| Log transport events of safety signals | Safety audit trail |

### 13.5 Future certification path

When OpenDIADS matures enough to pursue SIL certification, it will need:

| Phase | Content | Effort estimate |
|------|------|-----------|
| 1 | V-Model development process based on IEC 61508-3 | full project cycle |
| 2 | FMEDA (failure mode effect and diagnostic analysis) | 6-12 person-months |
| 3 | Safety runtime development (incl. CRC, sequence number, dual-channel comparison) | 12-24 person-months |
| 4 | Third-party certification (TÜV Rheinland / exida) | 6-12 months |
| 5 | Safety manual, user guide, life-cycle documentation | ongoing |

**Advantage of the current architecture**: the HAL black channel model and the `safety_integrity` metadata are already prepared for the certification path; no structural rewrite is needed.

---