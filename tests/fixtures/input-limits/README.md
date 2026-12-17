# Shared input-limits fixture corpus (E0-10, D242)

`cases.json` is the shared negative-input corpus defined by
[`docs/contracts/runtime-limits-v1.md`](../../../docs/contracts/runtime-limits-v1.md). It is
consumed by:

- B0-3 shared Rust/C canonical-path and numbered-limit helpers and parity tests;
- B0-2a/B0-2b/B0-2c loader, compiler, DAP and CLI input-hardening tests;
- P1-2/C1-* v2 load/config paths and F1-3 CLI/input examples;
- `scripts/contract-sync-check.py` (C0 schema/reference coverage gate).

Every case is data only. `setup` operations (`dir`, `file`, `symlink`, `hardlink`,
`reparse_marker`) are materialized inside a unique temporary workspace by the consumer;
the corpus never ships host symlinks or absolute paths, so it works on POSIX and Windows
checkouts. `expected` fixes the fail-closed error category (section 5 of the contract) and
CLI exit code where applicable; loader cases name the D202 `abi_error` projection. Every
`LIM-###` in the contract table is referenced by at least one case and every required
matrix tag appears at least once. The contract-sync self-test mutates temporary copies of
the contract and corpus to prove the gate fails closed.
