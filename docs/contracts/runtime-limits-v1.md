# Runtime input limits and canonical path/input policy v1 (D242, E0-10)

> Status: **normative D242 central numbered-limits table and canonical path/input-validation
> contract, E0-10, 2026-12-17.** The shared fixture corpus lives in
> [`tests/fixtures/input-limits/`](../../tests/fixtures/input-limits/README.md). Implementation
> helpers, strict parsers, aligned C/Rust loaders, DAP/CLI hardening and negative/fuzz tests
> land in B0-2a/B0-2b/B0-2c/B0-3/P1-2/C1-* and F1-3 under explicit slice approval; this
> document defines the policy and fixture contract those slices consume.

## 1. Trust classification (D242 item 1)

Project directories, `.st` sources, `project.yaml`, `sim.yaml`, `platform.yaml`,
`deployment.yaml`, `.hex` files, v1/v2 images, signed/unsigned manifests, DAP requests/JSON
frames, CLI arguments/paths, CSV/YAML/JSON imports and network/API payloads are untrusted
until validated at the boundary. Local OS user privilege is not file trust. Updates and
manifests additionally require D167/D204 signature/integrity verification; unsigned images
are accepted only in an explicit non-production development/simulation mode. Host/runtime
state is trusted only after boundary validation and before arming or execution.

## 2. Numbered resource limits

Limits are checked **before** any allocation, file write, launch, load/arm or frame dispatch
using overflow-safe arithmetic (checked `usize`/`u64` addition/multiplication; rejection on
overflow). Every limit is referenced by its `LIM-###` identifier from code/tests and from at
least one shared fixture case in `tests/fixtures/input-limits/cases.json`.

| ID | Area | Limit | Maximum | Enforcement point | Error |
|---|---|---|---|---|---|
| LIM-001 | Config | `project.yaml` file bytes | 262144 | read before parse/allocation | `ODI_INPUT_ERR_LIMIT` |
| LIM-002 | Config | `sim.yaml` file bytes | 262144 | read before parse/allocation | `ODI_INPUT_ERR_LIMIT` |
| LIM-003 | Config | `platform.yaml` file bytes | 262144 | read before parse/allocation | `ODI_INPUT_ERR_LIMIT` |
| LIM-004 | Config | `deployment.yaml` file bytes | 262144 | read before parse/allocation | `ODI_INPUT_ERR_LIMIT` |
| LIM-005 | Manifest | signed D204 manifest bytes | 1048576 | read before verify/parse | `ODI_INPUT_ERR_LIMIT` |
| LIM-006 | Source | `.st` source file bytes | 1048576 | read before lex/parse | `ODI_INPUT_ERR_LIMIT` |
| LIM-007 | Image | `.hex` text file bytes | 4194304 | read before decode | `ODI_INPUT_ERR_LIMIT` |
| LIM-008 | Image | `.hex` characters / decoded bytes | 4194304 chars / 2097152 bytes | before allocation/decode; odd length rejected | `ODI_INPUT_ERR_ENCODING` / `ODI_INPUT_ERR_LIMIT` |
| LIM-009 | Image | v2 image bytes | 1048576 | before loader allocation/checksum | `ODI_INPUT_ERR_LIMIT` |
| LIM-010 | Image | instructions / code bytes (D159) | 65535 / 262140 bytes | loader before arming | `ODI_BC_ERR_LOAD_SIZE` (`ODI_INPUT_ERR_IMAGE`) |
| LIM-011 | Image | constant entries / constant table bytes (D184) | 65536 / 262144 bytes | loader before allocation | `ODI_BC_ERR_LOAD_SIZE` (`ODI_INPUT_ERR_IMAGE`) |
| LIM-012 | Image | task table entries | 65535 | loader before allocation/arming | `ODI_INPUT_ERR_IMAGE` |
| LIM-013 | Image | programs per task | 65535 | loader before allocation/arming | `ODI_INPUT_ERR_IMAGE` |
| LIM-014 | Image | variable table entries (D163) | 256 | loader before allocation | `ODI_INPUT_ERR_IMAGE` |
| LIM-015 | Image | signal slots (LTIME=2 slots) (D163) | 256 | load/init caps validation | `ODI_INPUT_ERR_IMAGE` |
| LIM-016 | Image | extension records / extension bytes | 1024 / 1048576 bytes | loader before allocation/parse | `ODI_INPUT_ERR_IMAGE` |
| LIM-017 | Image | variable/task/program table total bytes | 1048576 | loader structural bounds before allocation | `ODI_INPUT_ERR_IMAGE` |
| LIM-018 | JSON | JSON/CSV/import document bytes | 1048576 | read before allocation/parse | `ODI_INPUT_ERR_LIMIT` |
| LIM-019 | JSON | JSON nesting depth | 32 | parser before recursion/allocation | `ODI_INPUT_ERR_LIMIT` |
| LIM-020 | JSON | JSON string bytes | 65536 | parser while decoding | `ODI_INPUT_ERR_LIMIT` |
| LIM-021 | DAP | DAP frame body bytes | 1048576 | frame reader before allocation/dispatch | `ODI_INPUT_ERR_LIMIT` |
| LIM-022 | DAP | DAP `Content-Length` value | 1048576 | header parser with overflow check | `ODI_INPUT_ERR_FRAME` |
| LIM-023 | DAP | DAP header line bytes / header region bytes | 8192 / 65536 | frame reader before parse | `ODI_INPUT_ERR_FRAME` |
| LIM-024 | YAML | YAML nesting depth | 32 | parser before recursion/allocation | `ODI_INPUT_ERR_LIMIT` |
| LIM-025 | YAML | keys per mapping | 256 | parser/validator before allocation | `ODI_INPUT_ERR_LIMIT` |
| LIM-026 | YAML | sequence items per sequence | 4096 | parser/validator before allocation | `ODI_INPUT_ERR_LIMIT` |
| LIM-027 | CLI | CLI arguments count | 64 | argument parsing before project load | `ODI_INPUT_ERR_LIMIT` |
| LIM-028 | CLI | CLI argument bytes | 4096 | argument parsing before project load | `ODI_INPUT_ERR_LIMIT` |
| LIM-029 | CLI | CLI `--passes` value | 1000000 | argument parsing before run | `ODI_INPUT_ERR_CLI` |
| LIM-030 | Sim | `sim.yaml` passes value | 1000000 | sim config validation before run/allocation | `ODI_INPUT_ERR_SCHEMA` |
| LIM-031 | Sim | delay queue entries | 65536 | sim/plant validation before allocation | `ODI_INPUT_ERR_LIMIT` |
| LIM-032 | Path | canonical root-relative path bytes | 4096 | boundary validation before I/O | `ODI_INPUT_ERR_PATH_CONFINEMENT` |
| LIM-033 | Path | path component bytes | 255 | boundary validation before I/O | `ODI_INPUT_ERR_PATH_CONFINEMENT` |
| LIM-034 | Path | path components count | 128 | boundary validation before I/O | `ODI_INPUT_ERR_PATH_CONFINEMENT` |
| LIM-035 | Network | network/API message/frame bytes | 1048576 | reader before allocation/dispatch | `ODI_INPUT_ERR_LIMIT` |
| LIM-036 | Network | concurrent connections | 64 | accept/connect admission before allocation | `ODI_INPUT_ERR_LIMIT` |
| LIM-037 | CSV | CSV file bytes | 16777216 | read before parse/allocation | `ODI_INPUT_ERR_LIMIT` |
| LIM-038 | CSV | CSV field bytes | 65536 | parser while parsing | `ODI_INPUT_ERR_LIMIT` |
| LIM-039 | Allocation | allocated element count per input collection | 1048576 | checked size calculation before allocation | `ODI_INPUT_ERR_OVERFLOW` |

All numeric conversions from parsed input are range- and overflow-checked before conversion
(no unchecked `as` truncation). Limits apply equally to compressed/encoded inputs after
decoding and before the decoded allocation. A limit check failure returns a structured error
with the input location (root-relative path and offset/line/field), never a panic, abort, OOM
attempt, partial write or partial arming.

## 3. Canonical path and file-confinement policy (D242 item 2)

1. **Relative only.** Every project/deployment path is relative to the confined
   project/workspace root. Reject POSIX absolute paths (`/...`), Windows drive/UNC/device
   paths (`C:\...`, `C:/...`, `\\server\share`, `\\?\...`, `\\.\...`), leading `~`, empty paths,
   NUL/CR/LF/control/format characters and any overlong path/component (LIM-032..LIM-034).
2. **Single canonical grammar.** Accept `/` as the host path separator; reject `\` on POSIX
   and reject non-canonical separators (`//`, trailing `/` unless the root itself), `.`/`..`
   components, drive colons, Windows reserved device names (`CON`, `PRN`, `AUX`, `NUL`,
   `COM1`-`COM9`, `LPT1`-`LPT9`, including with extensions) and trailing dot/space components.
   Reject overlong UTF-8 encodings and non-UTF-8 paths; reject Unicode case/normalization
   forms that resolve to a different existing entry on a case-insensitive host.
3. **Resolve-then-confine.** Lexically validate first, then resolve/open by walking components
   from a handle to the canonical workspace root with no-follow semantics
   (`openat`/`O_NOFOLLOW`/`O_DIRECTORY` on POSIX, `FILE_FLAG_OPEN_REPARSE_POINT` and reparse
   tag checks on Windows). Resolve existing targets (`realpath`/final path) and require the
   canonical resolved target to remain inside the canonical workspace root before
   reading/writing. A symlink/reparse component or junction that escapes the root is rejected
   even if its lexical name looks safe.
4. **No TOCTOU re-open.** Validate and use through the same confined handle (or re-verify
   device/inode/file-id and final path after open and before use). Outputs use exclusive/no-
   follow atomic creation in an allowed output root, never overwrite through a symlink; temp
   files stay inside the confined root and are renamed atomically.
5. **Outputs confined.** Build outputs and logs stay inside declared allowed roots. Reject
   paths that escape the root through symlinked manifests/imports or nested project entries.
   Launch/attach file paths in DAP/CLI use the same policy and approved roots.
6. **Sanitized location errors.** Report logical root-relative paths and offsets; do not leak
   sensitive absolute host paths, usernames or environment values (D241).

## 4. Strict allowlist schemas and parsers (D242 item 3)

- `project.yaml`: exactly the five D31 fields, strict allowlist types, duplicate/unknown keys,
  tabs/anchors/aliases/tags and wrong types rejected; paths relative and confined.
- `sim.yaml`, `platform.yaml`, `deployment.yaml`: YAML 1.2 block style, schema_version exact,
  duplicate/unknown keys rejected, no anchors/aliases/tabs, checked integer/bool/enum
  conversions, bounded passes/queues/plant parameters, signal indices below signal_count,
  bounded delay lengths, profile/config validation per `deployment-config-v1.md` (D257).
- Bytecode/hex/image loaders (C and Rust): validate magic/version/reserved/padding/length/
  checksum/`image_sum`/operand ranges/code checksum/D159 code cap/constant/table/extension/
  instruction bounds with identical rules and D202 error projections; C/Rust parity required.
- ST lexer/parser: never swallow lex errors; report source positions; bounded input.
- DAP/JSON: `Content-Length` decimal digits only with overflow check (LIM-022), bounded
  header/frame/JSON depth/string/duplicate keys, strict request field validation, launch path
  confinement and file-size limits.
- CSV/YAML/JSON imports and any future network/API payload: bounded sizes/depth/fields and
  allowlist schemas; transports use D241 secure defaults and fail closed.

## 5. Fail-closed error categories, exit codes and side-effect order

Input rejection happens before mutation, allocation above limits, file writes, launch or
arming, and before execution of any untrusted bytes. Structured error categories are
non-ABI input-policy identifiers (they do not move header/bindings values; loader-adjacent
failures carry the D202 canonical error where one exists):

| Category | Meaning | CLI exit | Non-CLI surface result |
|---|---|---|---|
| `ODI_INPUT_ERR_PATH_CONFINEMENT` | absolute/traversal/symlink/reparse/TOCTOU/control/overlong path rejection | 3 (config paths), 2 (CLI path argument) | structured error; no I/O outside root |
| `ODI_INPUT_ERR_SCHEMA` | unknown/duplicate/missing field, wrong type/range/enum, schema_version mismatch | 3 | structured error; no allocation/launch |
| `ODI_INPUT_ERR_LIMIT` | numbered LIM-### limit exceeded | 3 (config/manifest), 2 (CLI), 1 (source/image) | structured error; no allocation/dispatch |
| `ODI_INPUT_ERR_OVERFLOW` | integer conversion/allocation-size overflow | 3 (config), 1 (source/image) | structured error; checked arithmetic |
| `ODI_INPUT_ERR_ENCODING` | invalid UTF-8/hex/odd length/NUL or control byte | 3 (config), 1 (source/image) | structured error; no partial decode |
| `ODI_INPUT_ERR_FRAME` | malformed DAP/network frame or header (`Content-Length`, duplicate header, truncated frame) | n/a | DAP error response/close before dispatch |
| `ODI_INPUT_ERR_IMAGE` | image/loader validation rejection; includes D202 canonical code (e.g. `ODI_BC_ERR_LOAD_SIZE` 0x8A) | 1 (run/build) | loader returns D202 canonical error, unarmed |
| `ODI_INPUT_ERR_CLI` | CLI usage/invalid argument value (incl. `--passes` range) | 2 | usage message, no project load |

CLI exit codes follow the existing contract: `0` ok, `1` build/run error, `2` usage error,
`3` manifest/config/sim.yaml invalid. DAP/library surfaces return their structured error
without a CLI exit code and never mutate/arm state. Error messages are sanitized and name the
input location (root-relative path + line/offset/field).

## 6. Shared fixture corpus contract

`tests/fixtures/input-limits/cases.json` (schema_version 1) is the shared corpus consumed by
B0-3 helpers, loader/parser/CLI/DAP tests in B0-2a/B0-2b/B0-2c/P1-2/F1-3 and the contract-sync
gate. Each case declares:

- `id`: unique kebab-case case identifier;
- `tags`: one or more matrix tags covering `traversal`, `symlink`, `reparse`, `toctou`,
  `absolute`, `drive_unc`, `unicode`, `case`, `oversize`, `overflow`, `yaml`, `json`,
  `dap_frame`, `image`, `hex`, `st`, `allocation`, `network`, `schema`, `cli`, `csv`;
- `surface`: `cli`, `project`, `sim`, `platform`, `deployment`, `manifest`, `image`, `hex`,
  `st`, `dap`, `yaml`, `json`, `csv`, `network` or `loader`;
- `setup`: optional list of cross-platform setup operations (`dir`, `file`, `symlink`,
  `hardlink`, `reparse_marker`) relative to the fixture workspace root;
- `input`: payload bytes/size/argument/path/YAML/JSON described as data (no host paths);
- `expected`: `{ "outcome": "reject", "error": "<category>", "exit_code": <1|2|3|null>,
  "abi_error": "<optional D202 identifier>" }`;
- `limit_ids`: one or more `LIM-###` identifiers from section 2, or `[]` for pure
  schema/path/parser cases not tied to a numeric limit;
- `rationale`: one-line statement of the fail-closed expectation.

The gate checks schema, unique IDs/error categories, every `LIM-###` referenced by at least
one case, every required matrix tag present, valid setup/input/expected shapes and that
`ODI_BC_ERR_LOAD_SIZE` maps to `ODI_INPUT_ERR_IMAGE` when named. Symlink/reparse/TOCTOU cases
are declared as setup operations rather than committed host symlinks so the corpus is
portable across POSIX and Windows checkouts; consumers materialize the setup in a unique
temporary workspace and assert rejection before any escaping read/write.

## 7. Verification and rollout

The contract-sync gate checks this contract and corpus with C0 negative mutations. Product
code changes remain owed: B0-3 implements shared Rust/C canonical path and limit helpers and
parity tests over this corpus; B0-2a/B0-2b/B0-2c fix loader/compiler/DAP/CLI inputs using
those helpers with reproducing failures and sanitizer/fuzz evidence; P1-2/C1-*/F1-3 wire
the same checks into v2 load/config/CLI paths. No product code, header, binding or vendored
file is changed by E0-10 itself.
