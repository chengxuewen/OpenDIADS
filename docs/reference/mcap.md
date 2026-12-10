# MCAP — Source Research Notes

> Status: source-research, English. Analysis of a third-party format, not a translation
> and not a product claim. Peer to the other `docs/reference/` profiles; evidence
> caliber: web-retrieved this session (mcap.dev spec + ecosystem articles).

**System**: MCAP (Foxglove / ROS 2 ecosystem). **Role**: a container format for
multichannel robotics logging — the "rosbag successor" standard.

## 1. What it is

A self-contained, indexed, optionally chunk-compressed log container: magic bytes at
both ends, a header record first, a data section, an optional summary section with
indexes, and a footer with a summary CRC.

## 2. File structure

```
<magic> Header
  data section: Schema, Channel, Message, Chunk (LZ4/Zstd, optional CRC), 
                MessageIndex, Attachment, Metadata, DataEnd
  summary section (optional): ChunkIndex, AttachmentIndex, MetadataIndex,
                Statistics, SummaryOffset
<magic> Footer (summary start/len/offset, CRC32 of summary)
```

- Records everywhere: `opcode u8 + length u64 + payload`; sections restrict which record
  types may appear.
- Messages reference channels; channels reference schemas (encoding + schema text) —
  topics are self-describing.
- Chunks batch messages for compression and chunk-local CRCs; the summary indexes
  support seeking without a full scan; statistics carries message counts/duration.
- Readers must tolerate missing summary (index-less files are valid) — graceful
  degradation, with seeking only possible when indexes exist.

## 3. The design decisions worth stealing

| Decision | Shape | Why it matters to us |
|---|---|---|
| Self-describing channels + schemas | the file teaches the reader its own data types | same as ULog's 'F' formats; our log container would embed the record grammar version |
| CRC at chunk and summary level | localized integrity, not whole-file | cheaper than one whole-file checksum for big logs (our D33 check is load-time, this is archive-time) |
| Optional indexes, still readable | graceful degradation | a torn log still decodes its data section — pairs with the D35 tear-discard |
| Footer + magic at both ends | detect truncation, find end-of-summary | the D33 checksum stance, applied to archives |

## 4. What it does NOT solve

- It is a *container*, not a *recorder*: no stance on how a bounded-RAM target feeds it;
  the writer is assumed to have a filesystem (ROS 2's world). For bare-metal, the D35
  ring feeds a host that writes MCAP — the ring and MCAP are the two halves, not rivals.
- Chunk compression needs LZ4/Zstd host-side; an MCU never touches this (fine: our
  compressor is L5/Rust too).

## 5. Relevance to OpenDIADS

If the P2 edge/simulator personas need shareable, tool-rich session logs (Foxglove
ecosystem for free), MCAP is the interop container: the Rust host drains the D35 ring
into MCAP, channels mapped from signal slots, schemas from the compiler symbol table
(D37's source). It is the "consumer-grade" face; ULog is the "vehicle-native" face; the
ring is the C89 producer for both.
