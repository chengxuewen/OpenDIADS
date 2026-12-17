# Platform and deployment configuration v1 — scheduling/profile fields

> Status: **normative schedule/profile schema section for the existing planned
> `platform.yaml` / `deployment.yaml` schema owner (backlog L/H) — D257, N0/M0 contract
> freeze, 2026-12-17.** This is not a parallel scheduling/deployment schema: it is the
> scheduling/profile section of the existing planned platform/deployment configuration schema
> family (D257). `project.yaml` remains the separate five-field project entry (D31). All
> implementation, validators, generator/UI projections, gates and negative/fuzz tests remain
> owed with explicit code/script approval.
>
> Authority chain (D229): the v2 bytecode/runtime contract
> [`opendiads-bc-v2.md`](opendiads-bc-v2.md) -> this deployment/platform configuration
> contract for scheduling/profile fields -> signed deployment manifest (D204) and
> validators/projections (Studio forms, CLI, Renode generation, CMake/deploy tooling).
> Inputs are untrusted (D242): allowlist schema, checked numeric/path conversions,
> cross-platform path confinement, numbered resource limits before allocation, C/Rust
> validator parity, negative/fuzz tests.

## 1. Files, version and allowlist rules

- `platform.yaml` owns target/port execution capability and platform/resource declarations
  (backlog L). `deployment.yaml` owns per-deployment VM instances, execution groups and
  deployment bindings (backlog H). Both are YAML 1.2 block-style files using the same parser
  restrictions as `project-yaml-v1.md` (no anchors/tags/tabs, duplicate keys rejected,
  schema allowlist, unknown fields rejected).
- Every file requires `schema_version: 1` at top level. Unknown versions, unknown fields,
  duplicate keys, non-allowlisted values and malformed/overflowing numbers reject fail-closed.
- The signed deployment manifest (D204/D257) carries the per-VM profile declaration and
  validated configuration/image binding; the unsigned `deployment.yaml` remains subject to
  D242 validation and is never a trust anchor by itself.
- Section owners beyond scheduling/profile fields stay with backlog L/H; this contract fixes
  only the minimal scheduling/profile fields and invariants for N0/M0.

## 2. `platform.yaml` — scheduling capability section

Minimal scheduling capability fields (all under the platform-owned scheduling section; other
platform fields stay owned by backlog L):

```yaml
schema_version: 1
execution:
  core_count: 1                 # integer >= 1; target logical core count
  profiles:
    U:
      enabled: true             # port supports Profile U
      providers:                # supported U execution providers
        - bare_metal            # one CPU context per core
        - os_core_thread        # one pinned OS thread per VM/core
        - shared_cooperative    # 4b shared cooperative host thread
    P:
      enabled: false            # port supports Profile P (D135)
      priority_levels: 0        # integer >= 1 when enabled (distinct OS priority capacity)
      turn_support: false       # port-declared equal-priority turn mechanism (D172)
  native_block_admission:
    u_kinds: []                 # subset of [bounded, non_blocking, cooperative_checkpoint]
    p_os_preemption: false      # true only when P OS preemption/priority policy is supported
```

Rules:
- `profiles.U.enabled` requires at least one supported U provider; `os_core_thread` and
  `shared_cooperative` require the port's seam/timer/thread capability declarations.
- `profiles.P.enabled` requires `priority_levels >= 1`; P priority mapping/capacity checks
  follow D146/D172. `turn_support` must be truthful; a port unable to provide a turn
  mechanism rejects P deployments with equal-priority peer tasks (D172).
- `native_block_admission.u_kinds` is the port's declared U admission-kind subset; it cannot
  claim a kind the port/build cannot enforce. `p_os_preemption` is a port capability, not a
  grant to U.
- `core_count` is the target logical core capacity; during D166 pre-activation the loader
  accepts only core 0 (nonzero core-id rejected with profile/config error until explicit D166
  activation and a real multi-core port).

## 3. `deployment.yaml` — VM instances and execution groups

Minimal scheduling/deployment fields:

```yaml
schema_version: 1
deployment:
  execution_groups:
    - name: group_fast
      mode: dedicated            # dedicated | shared_cooperative
      affinity_cpus: [0]         # non-empty subset of platform cores
      scheduling_class: realtime # realtime | normal (port maps to OS policy)
  vm_instances:
    - name: controllerA
      image: controllerA.bc      # relative path confined under project root
      profile: U                 # required: U | P
      core: 0                    # 0 <= core < platform.execution.core_count
      execution_group: group_fast
      manifest: controllerA.manifest.json  # signed D204 manifest path (confined)
```

Rules:
- `vm_instances[].profile` is mandatory; no default profile and no implicit U<->P fallback.
  It must equal the per-VM profile in the signed D204 deployment manifest and match the
  selected port/platform capability; missing/unknown/unsupported/mismatched values reject
  fail-closed with the canonical errors below.
- `execution_groups[].mode` is `dedicated` (one VM instance owner per VM/core, 4a) or
  `shared_cooperative` (multiple VMs on one cooperative thread time-sliced at step/tick
  boundaries with ownership fencing/barrier, 4b). `worker_pool` is **not** accepted in v1;
  it is deferred by D255 and rejects fail-closed until a later explicit ruling defines its
  lease state machine/ownership/jitter/fault-isolation contract.
- `affinity_cpus` is non-empty, unique and within `0..core_count-1`. A dedicated group owns
  exactly one VM instance per core; a shared_cooperative group may own multiple VM instances
  on one execution owner at a time. No VM/core may have two concurrent execution owners; a
  VM moves between groups/threads only at stop/reload quiescent boundaries (no hot migration).
- Each VM `name` is unique; each execution group `name` is unique; `execution_group` and
  `manifest` references must resolve inside the confined project/deployment root; path
  traversal, symlinks/reparse escape, absolute paths and out-of-root resources reject per
  D242 before I/O.
- `image`/`manifest` path binding is relative to the confined project/deployment root; the
  signed D204 manifest binds the exact image hash/version/epoch and per-VM profile/config
  identity. A config/manifest mismatch rejects the deployment before load; unsigned mode only
  under explicit non-production simulation flag (D204).
- Warm update/rollback preserves the same VM profile or requires stop+full reload or a
  separately ruled transition (D206/D208/D209/D257); changing profile/kernel/execution-group
  ownership cannot happen in a compatible warm update.
- D242 limits: file size, line/field counts, string lengths, path length, core/group/VM
  counts and all integer ranges use the centralized numbered limits table from N0/D242;
  checks occur before allocation/I/O; Rust and C validators match on shared negative fixtures.

## 4. Profile/config/native-block error identifiers (N0 freeze)

The low-byte compatibility identifiers for N0 scheduling/profile rules use the D158 reserved
load/config zone `0xD0-0xEF` (unique identifiers; `0xDA-0xEF` remain reserved for later rules).
Canonical 32-bit D202 registry entries carry these low-byte projections; upper-bit class/
severity/registry encoding is fixed in the D202 registry table before implementation. No
existing v1 or v2 value moves.

| Low byte | Identifier | Rule |
|---|---|---|
| 0xD0 | `ODI_BC_ERR_PROFILE_MISSING` | required per-VM profile absent from manifest/config or manifest/config profile omitted |
| 0xD1 | `ODI_BC_ERR_PROFILE_UNSUPPORTED` | profile not supported by port/platform capability or profile-only feature not available |
| 0xD2 | `ODI_BC_ERR_PROFILE_MISMATCH` | config vs signed manifest vs port capability/build registry/profile placement mismatch |
| 0xD3 | `ODI_BC_ERR_PROFILE_CONFIG_INVALID` | malformed/unknown schema field, invalid core/affinity/execution-group/mode/path/range/limit or `worker_pool`/unknown mode |
| 0xD4 | `ODI_BC_ERR_PROFILE_WARM_UPDATE` | profile change/incompatible execution ownership during warm update/rollback |
| 0xD5 | `ODI_BC_ERR_NATIVE_BLOCK_DECL_MISSING` | U native block lacks required trusted admission metadata declaration |
| 0xD6 | `ODI_BC_ERR_NATIVE_BLOCK_METADATA_INVALID` | malformed/unknown/expired/mismatched native-block declaration or checkpoint metadata |
| 0xD7 | `ODI_BC_ERR_NATIVE_BLOCK_BOUND_VIOLATION` | U native block exceeds declared bound/step/checkpoint budget in admitted execution |
| 0xD8 | `ODI_BC_ERR_NATIVE_BLOCK_CHECKPOINT_MISSED` | U checkpointed native block fails to reach a declared checkpoint within bound |
| 0xD9 | `ODI_BC_ERR_NATIVE_BLOCK_NOT_ADMITTED` | unbounded/unrecognized native block attempted under U hard-RT without explicit allowed mode |
| 0xDA-0xEF | reserved | future N0/load/config rules only by explicit contract assignment |

All profile/config/native-block rejection is fail-closed and records the canonical error
(identity/low-byte projection) with no partial load, no arming and no silent fallback between
profiles or between hard-RT and non-hard-RT modes.

## 5. Profile validation order and trust boundary

1. Parse/validate `platform.yaml` allowlist/schema/limits/path confinement (D242); reject
   unknown versions/fields.
2. Parse/validate `deployment.yaml` allowlist/schema/limits/path confinement; resolve unique
   names/references/cores/affinity/execution groups; reject unknown mode/worker_pool.
3. Verify the signed D204 deployment manifest (signature/hash/version/epoch/profile/config
   binding, D204/D167); reject missing/invalid/expired/anti-rollback/unverifiable manifests
   and profile mismatches.
4. Validate per-VM profile against port/platform capabilities, image/build registry and
   runtime caps; reject unsupported/misdeclared/mismatched profiles with 0xD0-0xD4.
5. Only then pass validated profile/config declarations and native-block admission table to
   the v2 loader/runtime; image/instruction/task table stays profile-neutral.

## 6. N0/M0 status and owed work

The field set, invariants, ownership, profile/error identifiers and validation order above
are the N0/M0 contract-text freeze (D254-D257, 2026-12-17). The P1-3 N0/M0 consistency gate
(`scripts/gate-scheduling-contract.sh`) and its C0 negative fixtures enforce the frozen
contract text; D242 numbered limit values are fixed in
[`runtime-limits-v1.md`](runtime-limits-v1.md) (`LIM-001..LIM-039`). Still owed with
explicit code/header approval: C/Rust validators/parsers and projections (CLI/Studio/Renode/
CMake/deploy), shared negative/fuzz fixtures beyond E0-10/E0-7, D202 canonical 32-bit
registry entries/header identifiers/bindings, D204 manifest schema/verifier fields, and
D171-aligned header/bindings/vendor updates. No code, header, binding, vendor or CI change
is made by this document freeze.
