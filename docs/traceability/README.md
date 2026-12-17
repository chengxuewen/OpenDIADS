# Traceability Ledger (D226/D230)

`docs/traceability/ledger.json` is the single machine-readable ruling/slice traceability
ledger. `docs/traceability.md` is the generated view; never hand-edit it (C4).

## Schema (`schema_version` 1, standard-library JSON)

Top-level keys (all required):

| Key | Meaning |
|---|---|
| `schema_version` | Must be `1`. |
| `rulings` | Array ordered by numeric ruling ID; one row per `## Dnnn` entry in `.agents/memorys/decisions.md` (D101 never minted is absent). |
| `slices` | Array of slice rows keyed `slice:<id>` (D251 plan slices and P1-1/P1-2/P1-3). |
| `defects` | Open/closed defect summary linked to ruling IDs and an evidence path. |

Ruling row fields:

| Field | Rule |
|---|---|
| `id` | `D<n>`, unique, numeric ascending; must match one decisions entry and vice versa. |
| `title` | Must equal the `## D<n>: <title>` heading title (drift fails). |
| `status` | `ruled-not-built`, `deferred`, `implemented`, `verified`, `superseded`. |
| `layer` | Non-empty layer/slice label. |
| `impl` | Array of existing repo-relative paths; non-empty for `implemented`/`verified`; absolute/`..` paths fail. |
| `tests` | Array of `{path?, name?, command}` objects; `command` non-empty; `path` if present must exist; `implemented`/`verified` need a test entry with existing path and command. |
| `evidence` | Optional string; required non-empty for `verified`. |
| `docs` | Non-empty array of existing repo-relative doc/plan pointers (owed/decision/plan for every row). |
| `unlock` | Required non-empty string only for `deferred`; null otherwise. |
| `superseded_by` | Required resolving ruling ID only for `superseded`; null otherwise. |
| `supersedes`, `amends` | Optional arrays of resolving ruling IDs. |

Slice row fields: `id` (`slice:<id>`), `owner`, `reviewer`, `deps` (resolving `slice:<id>`
list, no self), `rulings` (non-empty resolving D ID list), `status` (same enum),
`impl`, `tests`, `evidence`, `docs`, `rollback`, `unlock`, `superseded_by`.
`implemented`/`verified` slices require existing impl paths, tests with path+command, and
evidence; `verified` requires evidence; `deferred` requires unlock.

Defect row fields: `id`, `summary`, `ruling` (resolving D ID), `status` (`open`/`closed`),
`evidence` (existing path).

## Validation and generation

`scripts/traceability-check.py` (Python standard library only) validates:

- schema/keys/types/status enum, unique/ordered IDs, one-to-one D row mapping and title
  sync with `.agents/memorys/decisions.md`;
- all path pointers exist and are repo-relative (fake impl/test/doc paths fail);
- `implemented`/`verified` implementation + named test/command requirements;
- `deferred` unlock condition, `superseded` successor resolution, `supersedes`/`amends`
  link resolution;
- slice rows: resolving deps and rulings, required owner/reviewer/rollback, done rules;
- contradictory done claims: a `### Task <slice>.<n>:` card in
  `docs/plans/v2-runtime/PLAN.md` with `**Status:** implemented|verified` requires the
  corresponding slice row to be `implemented`/`verified`;
- generated view freshness (`docs/traceability.md` must equal a deterministic render).

Commands:

```bash
python3 scripts/traceability-check.py              # validate ledger + view freshness
python3 scripts/traceability-check.py --write-view # regenerate docs/traceability.md
python3 scripts/traceability-check.py --self-test  # C0 fixtures under tests/gates/fixtures/traceability
bash scripts/gate-traceability.sh                  # gate leg (self-test + validate)
```

Negative fixtures live in `tests/gates/fixtures/traceability/` and cover missing row,
orphan ID, duplicate row, unknown status, fake impl/test path, implemented without tests,
verified without evidence, deferred without unlock, superseded without successor,
slice row without a resolving ruling, contradictory task-card done claim, and generated
view drift. The static ledger gate complements (does not replace) real test execution,
`gate-ruling-evidence`, `gate-doc-recon` and `gate-memory-digest`.

## Update workflow

- Every new ruling lands with its ledger row (or explicit owed row) in the same change.
- Implementation slices update `impl`/`tests`/`evidence`/`docs` and the slice row; add the
  ruling ID to commit/plan/test links.
- Run `python3 scripts/traceability-check.py --write-view` after ledger edits and never
  edit `docs/traceability.md` by hand.
- `.agents/memorys/status.md` stays under 8000 bytes and links here instead of copying
  the matrix.
- The ledger is the export source if certification/audit later needs finer-grained
  requirements tooling (ReqIF/SaaS deferred by D226/D230).
