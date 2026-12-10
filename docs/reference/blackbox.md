# Betaflight/Blackbox — Source Research Notes

> Status: source-research, English. Analysis of a third-party codebase, not a translation
> and not a product claim. Peer to the other `docs/reference/` profiles; evidence
> caliber: web-retrieved this session (betaflight.com Blackbox Internals + parser
> FORMAT docs).

**System**: Betaflight (flight controller firmware; Blackbox inherited from
Cleanflight/baseflight). **Language**: C. **Role**: on-board flight logger into
blackbox/flash or SD card — the post-crash forensic record.

## 1. What it is

A log of the main loop's state, written as a frame stream with aggressive delta encoding:
intra frames carry full state periodically, inter frames carry per-loop deltas, and a
per-field predictor/encoder pair squeezes each value.

## 2. Frame grammar

| Frame | Role |
|---|---|
| `H` | headers: field names, rates, unit scalars (`vbatref`, `gyro_scale`, `looptime`, `I interval`/`P interval`) |
| `I` | intra frame: every field absolute, at the `I interval` (256 loops in tested logs) — the resync point |
| `P` | inter frame: per-loop deltas from the previous frame |
| `S` | slow frame: values that change ~once a minute (flight mode, failsafe), logged only on change, always intra-coded (a damaged inter-S would poison minutes of state) |
| `G`/`H-GPS` | GPS frames |
| `E` | event frame: markers incl. the 0xFF "End of log\0" end marker (payload defeats random data faking a marker) |
| start/end markers | log-begin key, optional end event |

- **Per-field pipeline**: predictor (e.g. `predict last value`, `predict home point`,
  `predict line`) subtracts from the raw value; encoder (`unsigned 32-bit`, `signed
  variable`, `Elias delta signed 32-bit` with ZigZag first) writes the bytes.
- **Validation**: a frame is rejected if loopIteration/time leap unreasonably or move
  backwards — cheap corruption detection; one bad byte can poison deltas until the next
  intra frame (bounded by `I interval` = 256 frames).

## 3. The design decisions worth stealing

| Decision | Shape | Why it matters to us |
|---|---|---|
| Intra/inter split | absolute every 256th frame, deltas otherwise | scan-cadence signals barely move — delta logging is the honest bandwidth answer for our D35 ring drain (host-side, never in C89 core) |
| Slow frame discipline | rare state logged on change, always intra-coded | the corollary of D32: pass-constant state (halted/err/latched) changes rarely — log on change, not per pass |
| End marker with payload string | defeats random-data false positives | a torn/power-fail log end is the PLC-native case (RETAIN/backlog I context) |
| Time/iteration monotonicity as the validity oracle | reject backwards time | D27's wrap-safe compare is the same idea in the core; here it validates the log |
| Corruption poisoning is bounded by design | intra interval = resync | tear-discard (D35) is the RAM-side sibling; this is the file-side sibling |

## 4. What it does NOT solve

- No whole-file integrity: validation is heuristic (time/order sanity), not
  cryptographic/CRC — for forensics-grade archives we pair with MCAP-style CRCs.
- Fixed field set per firmware version: headers name fields, but the grammar is not
  self-describing to ULog's degree.

## 5. Relevance to OpenDIADS

Blackbox is the reference for **delta-encoded scan logging**: the ring records
pass-boundary events (D32) and rare-state changes (slow-frame discipline), the host
drains to a file with intra/inter framing, and validation rides D27-style monotonic
time checks. The predictor/encoder machinery lives in the Rust drain (L5), never the
C89 core — the core only keeps writing fixed records.
