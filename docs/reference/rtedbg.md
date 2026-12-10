# RTEdbg — Source Research Notes

> Status: source-research, English. Analysis of a third-party codebase, not a translation
> and not a product claim. Peer to the other `docs/reference/` profiles; evidence
> caliber: web-retrieved this session (RTEdbg GitHub org + third-party articles).

**System**: RTEdbg (Branko Premzel). **Language**: C89-compatible target library
(RTElib) + Windows host tools (RTEmsg/RTEfwd). **Role**: a "printf that runs on the host
instead of the embedded system".

## 1. What it is

A decoupled logging toolkit: on the target, lightweight macros append raw binary records
(format ID + raw 32-bit words + timestamp) into a RAM structure; on the host, a decoder
maps format IDs to strings and renders text/CSV/VCD. The target never formats, never
encodes, never tags beyond a format code — all heavy work is moved to the PC.

## 2. Architecture

```
target (RTElib)                          host (RTEmsg/RTEfwd)
  RTE_INSTRUMENTATION macro           read buffer image (any transport)
    -> format ID + raw data + ts          -> decode by ID
    -> RAM buffer (cyclic or linear)       -> text / CSV / VCD out
```

- A structured data block in RAM: 24-byte header + configurable buffer (linear or
  cyclic; double-buffer variant for safe transfer-while-recording).
- The header carries a sequence number and compile-time markers so the host can validate
  the image and know the buffer mode/size.
- Flash usage target-side is "a few hundred bytes" — format strings live only in
  host-side header files, so tiny MCUs (Cortex-M0+ class) can be fully instrumented.
- Data transfer is transport-agnostic: since only a memory image needs moving, UART /
  SWD / ETM / file / TCP all work; the target keeps running during transfer.

## 3. The design decisions worth stealing

| Decision | Shape | Why it matters to us |
|---|---|---|
| Format strings never on target | ID + raw words only | the exact D35 discipline: records carry a code, not prose |
| Structured RAM block with header | 24-byte header + buffer | the ring's identity block (mode/size/seq) — our D35 ring is the same shape |
| Transport-agnostic image | any media moves the buffer | persona choice, not core choice (D24) |
| Host-side decode by ID | lookup tables on PC | the L5 reader; keeps the GJB review surface small on target |
| Timing: raw timestamps in every record | monotonic counter per record | pairs with our D27 µs u32 tick |

## 4. What it does NOT solve

- No standard container: the dump is RTEdbg-specific; interop is via exported CSV/VCD.
- Host tooling is Windows-centric (Wine needed elsewhere) — for us the reader belongs in
  the Rust workspace, not a Windows binary.

## 5. Relevance to OpenDIADS

RTEdbg is the strongest C-side validation of the D35 ring: raw records + ID + timestamp
in RAM, decode entirely host-side, transport as a persona choice. Our divergence: the
record grammar (fixed-size, seq-numbered, one writer) is ruled by D35 for GJB review,
where RTEdbg's macros are configurable in shape.
