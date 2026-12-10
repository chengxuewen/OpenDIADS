# PX4 ULog — Source Research Notes

> Status: source-research, English. Analysis of a third-party format, not a translation and
> not a product claim. Peer to the other `docs/reference/` profiles; evidence caliber:
> web-retrieved this session (PX4 dev docs), first-hand format text.

**System**: PX4 autopilot (open-source flight controller). **Language**: C++ (logger
module) + Python/Rust consumers (pyulog, PlotJuggler, Foxglove). **Role**: the flight
logger format — the aircraft's black-box.

## 1. What it is

ULog is PX4's binary flight-log format: a self-describing, appendable, loss-aware record
stream written by the vehicle in flight and decoded entirely host-side. It is the
data-plane counterpart of a whole ecosystem of offline analysis (flight review, log-based
system identification, regression replay in CI).

## 2. File structure

Three sections, all little-endian, every message framed as `msg_type + u16 length +
payload`:

```
[ u8 version | u64 timestamp (start) | app name | board name | hw ver | fw ver ... ]  header
[ 'B' flag_bits ]                                       <-- compat/incompat flags + appended offsets
[ F I A ... then D D D O S M ... ]                      definition, then data stream
[ appended data offsets patched into 'B' ]              self-updating append pointers
```

- **Header section**: version, start timestamp, vehicle/app/board/firmware identity,
  then a `flag_bits` message (`'B'`) carrying 8 compat + 8 incompat flag bytes and three
  u64 appended-data offsets.
- **Definition section** (before data): `'F'` format messages (name + C-style format
  string, e.g. `int16_t a[3]; float b;`), `'I'` info (key/value strings), `'M'`
  info-multiple, `'P'` parameters, `'A'` add-logged (id + topic name), `'R'` remove-logged.
- **Data section**: `'D'` data messages (msg_id + raw struct bytes per the 'F' format),
  `'S'` sync (a full-file-position heartbeat for corruption detection), `'O'` dropout
  (duration ms of lost messages), `'L'`/`'C'` logging-mode markers, `'B'` flag bits.
- **Append discipline**: the `incompat` flag bit `DATA_APPENDED` plus the three
  appended_offsets in `'B'` let a partial file be continued/patched without rewriting —
  the reader follows offsets forward.

## 3. The design decisions worth stealing

| Decision | Shape | Why it matters to us |
|---|---|---|
| Self-describing stream | formats (`'F'`) precede data; data messages reference a msg_id | a log with no side files decodes years later — the D29/D31 discipline applied to logs |
| Loss is a first-class record | `'O'` dropout records state how much time was lost | honesty about gaps beats silent gaps (our ring's tear-discard pairs with this) |
| Sync points | `'S'` messages carry absolute file offset | corruption detection without a full checksum pass |
| Appending without rewrite | incompat flags + appended offsets in the header block | crash-safe continued logging (power-fail is a PLC-native event) |
| Padding fields special-cased | format strings may carry `_padding` fields flagged in decoding | C struct layout leaks into logs if untreated — the same discipline types.h width assertions serve |

## 4. What it does NOT solve (and we must)

- No compression, no delta encoding: every data message is full struct bytes. At scan
  cadence with 200+ signals this is heavy — hence our D35 ring is bounded memory, not an
  infinite file.
- Little-endian assumption mirrors PX4 targets; cross-endian decode is a host problem
  (same as our contract SS2 stance).

## 5. Relevance to OpenDIADS

The ULog shape is the reference for any OpenDIADS **host-side log container** (the file
the edge/simulator persona dumps when a fault latches — D32's post-mortem read): self-
describing, dropout-honest, appendable. The C89 core keeps none of it — the core's face
is the D35 ring; ULog is what the Rust L5 reader turns ring snapshots into.
