# Trice — Source Research Notes

> Status: source-research, English. Analysis of a third-party codebase, not a translation
> and not a product claim. Peer to the other `docs/reference/` profiles; evidence
> caliber: web-retrieved this session (GitHub + trice docs pages).

**System**: Trice (the EN100 tag family; repo `rokath/trice`). **Language**: C target
macros + Go host CLI. **Role**: printf-replacement with ID-encoded messages.

## 1. What it is

Source-level macro instrumentation (`trice(...)`) that emits only a trace ID and runtime
values into compact binary records; a host tool (Go) reconstitutes the human-readable
line by mapping IDs to format strings in `til.json`. Printf formats on the target; Trice
moves the format strings to the host and ships the ID + values.

## 2. Mechanism

- `trice insert` rewrites instrumented sources, assigning stable IDs to each format
  string and updating the ID<->format table (`til.json`, intentionally cumulative: old IDs
  persist so old firmware logs stay decodable).
- Runtime: a short binary record (ID + values, optional timestamp/encryption) goes out
  over SEGGER RTT, UART, USB, or a custom backend.
- Buffering modes: direct (write-through), ring buffer (deferred burst flush),
  double buffer (transfer-while-filling) — chosen per timing sensitivity, with critical
  sections for concurrent calls.
- Host: `trice -port` decodes live or from a dump; til.json is the lookup.

## 3. The design decisions worth stealing

| Decision | Shape | Why it matters to us |
|---|---|---|
| Format strings out of the firmware | ID + values only | identical to RTEdbg and our D35: records carry codes, not prose |
| Stable cumulative ID table | til.json only grows | decoding survives firmware evolution — the same discipline as our frozen opcode numbering (D30's "numbers never move again") |
| Buffer mode is a compile-time choice | direct/ring/double-buffer | persona/platform choice, not core choice (D24) |
| ID insertion is a build step | `trice insert` rewrites source | we do NOT adopt this (see 4) |

## 4. What we do not adopt

Source rewriting as an ID-assignment step is hostile to review discipline (GJB: the
code you review is not the code you run). OpenDIADS keeps IDs as an explicit part of the
record grammar, never a tool-mangled source tree. Adopted: the ID+values shape, the
cumulative table, the buffer-mode-as-compile-time-choice. Rejected: `trice insert`.

## 5. Relevance to OpenDIADS

Trice's ID discipline is the bridge between our D35 ring (raw records) and any future
**text rendering** of them: the ring's record format code is the Trice ID, the
compiler-emitted string table is the til.json. The audit face (D37 force/write logging)
will need exactly this shape: an event code plus values, rendered host-side.
