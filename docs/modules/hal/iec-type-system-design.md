# OpenDIADS HAL Type System: IEC 61131-3 Type Mapping

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> Generation date: 2026-07-09
> Design goal: fully map IEC 61131-3 types to OpenDIADS HAL, with reasonable trade-offs for text/temporal types

---

## 1. IEC 61131-3 Complete Type List

| IEC type | Semantics | Bit width | Purpose |
|----------|------|------|------|
| `BOOL` | boolean | 1 | switching value, contact, coil |
| `SINT` | short integer (signed) | 8 | small counter |
| `USINT` | short integer (unsigned) | 8 | byte |
| `BYTE` | bit string (8-bit) | 8 | raw byte |
| `INT` | integer (signed) | 16 | analog value, counter |
| `UINT` | integer (unsigned) | 16 | address, ID |
| `WORD` | bit string (16-bit) | 16 | bit mask |
| `DINT` | double integer (signed) | 32 | position, velocity |
| `UDINT` | double integer (unsigned) | 32 | large address, hash |
| `DWORD` | bit string (32-bit) | 32 | long mask |
| `LINT` | long integer (signed) | 64 | high-precision count |
| `ULINT` | long integer (unsigned) | 64 | large value |
| `LWORD` | bit string (64-bit) | 64 | extra-long mask |
| `REAL` | floating point (single precision) | 32 | analog value, PID |
| `LREAL` | floating point (double precision) | 64 | high-precision computation |
| **`STRING`** | ASCII/UTF-8 string | variable length | alarm message, device name, recipe name |
| **`WSTRING`** | UTF-16 string | variable length | multi-language HMI text |
| **`TIME`** | duration | 32 (ms) | timer preset, period |
| **`DATE`** | calendar date | 16 (days) | production date |
| **`TIME_OF_DAY`** | time of day | 32 (ms) | shift start, timed start/stop |
| **`DATE_AND_TIME`** | date+time | 64 (ms) | event timestamp, log |

---

## 2. Classification Decisions

### 2.1 Numeric/bit types (11) → all directly mapped ✅

| IEC type | OpenDIADS HAL type | Rationale |
|----------|-----------------|------|
| BOOL | `Bool` | 1:1 |
| SINT | `S8` | semantically equivalent |
| USINT / BYTE | `U8` | USINT=value, BYTE=bit string, same width |
| INT | `S16` | semantically equivalent |
| UINT / WORD | `U16` | same as above |
| DINT | `S32` | semantically equivalent |
| UDINT / DWORD | `U32` | same as above |
| LINT | `S64` | semantically equivalent |
| ULINT / LWORD | `U64` | same as above |
| REAL | `F32` | semantically equivalent |
| LREAL | `F64` | semantically equivalent |

**Total: 11 IEC types → 11 OpenDIADS scalar types, not one missing.**

---

### 2.2 String types → add STRING only, do not add WSTRING ✅

**Why add STRING:**

STRING is a **first-class type** in the PLC ecosystem. HMI panels directly display STRING variable values coming from the PLC: alarm messages, device names, recipe names, operation prompts. This information must pass through HAL to reach the HMI/Panel, so HAL needs to know "this is displayable text".

If semantics are not distinguished as with Blob, the HMI does not know, after receiving `Blob`, whether it should be displayed as text or discarded as a binary frame.

**Typical scenarios**:
```
Signal<STRING> "conveyor.alarm.message"   →  HMI Panel displays directly
Signal<STRING> "batch.recipe_name"        →  Studio editor displays
Signal<Blob>   "camera.jpeg_frame"        →  image decoder consumes (HAL unaware)
```

STRING and Blob share the same bit layout (`u32 length + u8[] data`), but the **semantic tag differs** — the consumer side treats them differently on that basis.

**Why not add WSTRING:**

- OpenDIADS uniformly uses UTF-8 encoding (ASCII-compatible + supports Chinese/Japanese/Korean)
- Scenarios that need UTF-16 (Windows legacy COM interfaces etc.) are converted by the consumer side itself
- Reduces the type explosion across the three layers FlatBuffers schema / Rust HalType / Thin Client

---

### 2.3 Temporal types → all mapped with existing numeric types, no additions ❌

**Core insight**: TIME, DATE, TOD, DT are all **encoded integers** at runtime; the HAL transport layer does not need to be aware that they are "time".

| IEC type | Internal storage | OpenDIADS mapping | Precision | Rationale |
|----------|---------|-------------|------|------|
| TIME | i32 (ms) | `S32` | 1ms | OpenPLC uses `unsigned long long common_ticktime__` (ns), TwinCAT uses 100ns ticks. Different runtimes represent it differently; HAL should not bind to a single interpretation |
| DATE | u16 (days since 1984-01-01) | `U32` | 1 day | sufficient |
| TOD | u32 (ms since midnight) | `U32` | 1ms | sufficient |
| DT | u32 date + u32 tod | `U64` (Unix epoch ms) | 1ms | a unified epoch avoids vendor confusion (Rockwell uses 1970, Siemens uses 1990, B&R uses 2000) |

**Why there is no native temporal type**:

1. Different PLC runtimes represent TIME/DATE internally differently (IEC 61131-3 specifies behavior only, not bit layout)
2. If a TIME type is added at the HAL layer, then FlatBuffers schema, Rust HalType, Python Thin Client, Node.js Thin Client all need new serialization/deserialization logic — and all of this only to move an encoded integer equivalent to `S64`
3. Type-conversion logic should be handled uniformly by the IEC runtime layer (`TIME → S64(ns) → TIME`), not scattered across every layer of HAL
4. If you need to display "T#500ms" instead of "500000000" in Studio, that is Studio's rendering responsibility, not HAL's transport responsibility

---

## 3. Final Type System: 14 types

```
HALValue (FlatBuffers union) {

  // ═══ scalars (11 types) ═══
  Bool       // IEC: BOOL
  S8         // IEC: SINT
  U8         // IEC: USINT, BYTE
  S16        // IEC: INT
  U16        // IEC: UINT, WORD
  S32        // IEC: DINT  |  LinuxCNC: HAL_S32  |  IEC TIME → S32
  U32        // IEC: UDINT, DWORD  |  LinuxCNC: HAL_U32, HAL_PORT  |  IEC DATE/TOD → U32
  S64        // IEC: LINT  |  LinuxCNC: HAL_S64
  U64        // IEC: ULINT, LWORD  |  LinuxCNC: HAL_U64  |  IEC DT → U64
  F32        // IEC: REAL  |  LinuxCNC: HAL_FLOAT
  F64        // IEC: LREAL


  // ═══ variable-length containers (3 types) ═══
  Blob       // raw byte block (format: u32 length + u8[length] payload)
             //   - OpenPLC image table
             //   - dora-rs Arrow IPC buffer
             //   - custom protocol frame (Modbus PDU, CAN frame)
             //   - binary payload
             //   Zero-copy: Zenoh SHM

  Array<T>   // homogeneous batch array (format: u32 count + T[count] elements)
             //   - ROS2 sequence<float64>
             //   - multi-axis position synchronization
             //   - high-speed sampled time series
             //   - OpenPLC rack I/O image

  String     // UTF-8 string (format: u32 byte_length + u8[byte_length], same structure as Blob)
             //   - alarm messages
             //   - device names
             //   - recipe names
             //   - operation prompts
             //   HMI/Panel consumes directly, not parsed as binary
}
```

---

## 4. Complete Mapping Table

| IEC 61131-3 | OpenDIADS HAL |
|-------------|------------|
| BOOL | `Bool` |
| SINT | `S8` |
| USINT | `U8` |
| BYTE | `U8` |
| INT | `S16` |
| UINT | `U16` |
| WORD | `U16` |
| DINT | `S32` |
| UDINT | `U32` |
| DWORD | `U32` |
| LINT | `S64` |
| ULINT | `U64` |
| LWORD | `U64` |
| REAL | `F32` |
| LREAL | `F64` |
| STRING | `String` ⬅︎ newly added |
| WSTRING | `String` unified UTF-8, consumer side converts itself |
| TIME | `S32` (ms) or `S64` (ns), mapped at the runtime layer |
| DATE | `U32` (days since epoch) |
| TIME_OF_DAY | `U32` (ms since midnight) |
| DATE_AND_TIME | `U64` (Unix epoch ms) |

---

## 5. Design Decisions

| Decision | Rationale |
|------|------|
| STRING ← newly added as an independent type | semantics differ from Blob (text vs opaque bytes); HMI needs to distinguish |
| String ← newly added | dedicated to PLC alarm messages, device names, recipe names; semantics ≠ Blob (content HAL does not parse) |
| WSTRING ← not added | unified UTF-8 encoding; convert on the consumer side when UTF-16 is needed |
| TIME/DATE/TOD/DT ← not added, use existing numerics | each PLC runtime stores them differently internally; HAL should stay encoding-agnostic; type conversion is the responsibility of the IEC runtime layer |
| BYTE/WORD/DWORD/LWORD ← not separate, use U8/U16/U32/U64 | HAL values have a type but no modifier; bit-string semantics are maintained by the consumer side |
| total type count 13 → 14 | only `String` added |
| bit-level access does not enter the HAL type system | the PLC's `%MW0.3` (WORD bit 3) is mapped by the Studio compiler to an independent `Signal<Bool>`; HAL is unaware of bit offsets |
| RETAIN variables are not at the HAL layer | persistence is managed by the Component itself (file/SQLite); HAL only transports runtime values |
