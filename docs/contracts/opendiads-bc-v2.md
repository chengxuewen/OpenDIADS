# The OpenDIADS bytecode contract v2

> Status: **normative home established (D201); normative content consolidation owed.**
> This file is the sole authoritative home for the complete version-2 byte-level and
> runtime contract (D157-D200 plus later third-review rulings). It is intentionally a
> scaffold now: no v2 values are invented here, and unsettled fields are never guessed
> (D171).
>
> Version map (D201): image/runtime version 1 uses the frozen v1 contract
> [`opendiads-bc.md`](opendiads-bc.md); version 2 uses this file. A v3 opens another
> versioned file; v2 rules are not appended to the v1 contract.
>
> Authority chain: this v2 contract -> `OpenDIADS-RTE/include/opendiads_bc.h` v2
> declarations (after the D171 alignment slice) -> generated bindings. Never two
> hand-written copies (T-1). Until v2 content and header are synced under D171, no v2
> implementation slice lands.
>
> Scope to consolidate here (owed, from adjudicated D-entries; section bodies and exact
> byte layouts are to be written without inventing unsettled values):
> - v2 image header, section descriptors, `image_sum`, constant table and LOADK;
> - v2 opcodes, encodings, types and typed operations (BOOL/INT/DINT/REAL/TIME/LTIME);
> - task/program/variable tables, core-id reservation, capacities and runtime caps;
> - strict TLV extensions and vendor registry rules;
> - context/runtime ABI layout and exact-pair tables (D171/D176/D200);
> - control block, accessors, force, counters, events, tick, stop/join hooks;
> - bus manifest slot/direction table, heartbeat/stale rules, safe values and readback;
> - ring v2 record/descriptor, seqlock payload protocols, error-code identifiers and zones;
> - warm update, state-preserve declarations, version epoch, boot/security boundaries;
> - host/port duties and test/acceptance evidence required by this contract.
>
> ## Error model direction (D202, normative direction; bit layout/registry owed)
>
> - v2 error identity is a canonical **32-bit unsigned extended error code**; one
>   machine-checkable registry defines every ruled v2/port/API/load/runtime rule with a
>   unique 32-bit value, C identifier/name, rule/owner, domain/class, meaning and version.
> - Low 8 bits are the compatibility projection carried by the frozen one-byte `ctx->err`
>   view; v1 error values map to canonical codes with high bits zero and unchanged low
>   byte. Upper 24 bits carry domain/class/severity, rule detail and reserved expansion
>   space (including future port/vendor categories); exact bit allocation, projection
>   policy, typedef/API signatures and registry format are to be fixed here before use.
> - New v2 codes must not silently change, alias or overload existing v1 identifiers;
>   no wildcard/shared generic codes and no fixed 16-slot per-category rationing.
> - Full 32-bit codes are returned/stored by v2 APIs, runtime/control-block/accessor
>   surfaces, ring v2, logs/audit and bindings where applicable; legacy v1 entries keep
>   one-byte behavior. First-fault latch/stop semantics use the canonical code.
