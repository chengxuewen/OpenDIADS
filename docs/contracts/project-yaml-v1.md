# `project.yaml` v1 — the field values, beneath the schema

> Status: normative for `opendiads-cli` (D54 P1-7) and the ST compiler's entry point.
> D31 rules the **shape**: single file, five fields, no platform dimension, an `includes`
> hook. This page rules the **values**: what each field may contain, and which of them the
> validator rejects. Where D31 and this page disagree, D31 wins; where D31 is silent, this
> page is the answer.
>
> Ruling sync (D227-D257): D229 makes versioned contracts the sole normative text; this is the normative `project.yaml` value contract. D242 treats project/config files as untrusted input (allowlist schema, checked numeric/path conversion, path confinement before I/O, centralized resource limits, C/Rust parity, fuzz/negative tests owed). D250 user-facing schema docs/examples remain owed.



> Deployment/platform scheduling configuration is not part of `project.yaml`: its minimal
> scheduling/profile field contract lives in
> [`deployment-config-v1.md`](deployment-config-v1.md) under the existing planned
> platform.yaml/deployment.yaml schema owner (D257), with the per-VM profile carried in the
> signed D204 deployment manifest; no parallel scheduling YAML schema is introduced.

## 1. The file

One file at the project root, named `project.yaml`. YAML 1.2, block style, no anchors, no
tabs. The parser accepts a superset of what the validator allows: structure errors and
value errors are reported separately, so a caller learns "this is not YAML" and "this
field is wrong" as distinct messages.

## 2. The five fields

| Field | Type | Domain | Rejected when |
|---|---|---|---|
| `name` | string | matches `^[A-Za-z_][A-Za-z0-9_]*$` | empty, starts with a digit, or carries `-`, `.`, spaces |
| `version` | string | `MAJOR.MINOR.PATCH`, each a decimal integer, no pre-release/build suffix | a missing part, a non-numeric part, or a leading `v` |
| `opendiads_version` | string | a semver *requirement*: `MAJOR.MINOR.PATCH` or `>=MAJOR.MINOR.PATCH` | a bare `*`, an empty string, or a malformed range |
| `target.runtime` | string | exactly `opendiads-vm` | any other value (see §3) |
| `paths.*` | mapping | exactly the four keys in §4, each a relative path | a missing key, an absolute path, or a `..` escape |

`target` is a mapping with exactly one key, `runtime`. Any other key under `target` is a
value error, not a warning: D31 ruled that no platform field exists, and a validator that
silently accepted `target.platform` would re-open the question that ruling closed.

## 3. `target.runtime`: why the one value is `opendiads-vm`

D31 says "the v1 domain has exactly one runtime id" without naming it. The name is
`opendiads-vm`, chosen because it names the *thing the image runs on* (the bytecode VM),
not the tier it runs in. A future second runtime — a hardware interpreter, a
distributed node — is a different id, and its arrival is a schema version question.

The validator rejects anything else **by name in the message**, so the fix is legible:

```text
project.yaml: target.runtime is "linux-arm" but v1 has exactly one runtime id: opendiads-vm
```

## 4. `paths.*`: the four keys

D31 says "four source dirs with the F-4 includes hook" without naming them. The four are:

| Key | What lives there | Required |
|---|---|---|
| `src` | the `.st` programs | yes |
| `include` | additional `.st` files pulled in by the `includes` hook | yes (may be empty) |
| `build` | output directory: the `.hex` and any sidecar artifact | yes |
| `tests` | `.st` fixtures and their expected outputs | yes (may be empty) |

All four are **required keys** even when a directory is empty, because a missing key is
ambiguous ("forgot it" versus "intentionally empty") and the validator cannot tell them
apart. Relative paths only: an absolute path bakes a machine into a manifest, which is the
same mistake as a platform field.

## 5. A complete example

```yaml
name: g001_if_while
version: 0.1.0
opendiads_version: ">=0.1.0"
target:
  runtime: opendiads-vm
paths:
  src: src
  include: include
  build: build
  tests: tests
```

## 6. The five validation rules, and their messages

Each rule names its field, so a user can find it without reading this page.

| # | Rule | Message shape |
|---|---|---|
| 1 | all five fields present | `project.yaml: missing field 'target.runtime'` |
| 2 | `name` is an IEC identifier | `project.yaml: name "1abc" is not an IEC identifier` |
| 3 | `version` is semver triple | `project.yaml: version "1.0" is not MAJOR.MINOR.PATCH` |
| 4 | `target.runtime` is the one v1 id | `project.yaml: target.runtime is "x" but v1 has exactly one: opendiads-vm` |
| 5 | the four `paths` keys exist and are relative | `project.yaml: paths.build is absolute; v1 requires a relative path` |

A file that fails rule 1 is reported once with the first missing field, not once per
missing field: the D31 manifest is small enough that a user fixes them one at a time.

## 7. What is deliberately not validated

- **Whether the paths exist.** A manifest describes intent; the build creates `build/`
  and reports a missing `src/` at compile time with the directory named. Validating
  existence here would make a fresh checkout fail before anything is compiled.
- **Whether `opendiads_version` matches the running toolchain.** That is a resolution
  question (semver ranges, pre-releases), and v1 has one toolchain. It becomes a check
  when a second one exists.
- **`includes` hook contents.** The hook is F-4's; it resolves at compile time, not at
  manifest validation.
- **Anything about signals, deployment, or resources.** Those live in `platform.yaml`
  (D41) and the deploy artifact (V5), never here (D31's platform boundary).