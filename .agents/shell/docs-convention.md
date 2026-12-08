# docs Convention (C45-style)

> Scope: every add / move / archive under `docs/`. Read before placing any file there.
> Basis: ADR status lifecycle (never delete, only supersede); PEP/RFC (numbers permanent, a proposal
> is a record); Diataxis (classification); scratch separated from deliverables.

## 1. Directory placement

| Content | Location | Naming |
|---|---|---|
| Living architecture narrative | `docs/architecture.md`, `docs/modules/<domain>/<doc>.md` | kebab; edited in place |
| Living reference (lookup) | `docs/reference/` | kebab; register in `reference/README.md` |
| Research archive | `docs/reference/research/<field>/` | frozen once written |
| Round plan (incl. ruling ledger / evidence) | `docs/plans/<slug>/PLAN.md` (+ `evidence/`) | one directory per round, one main doc |
| Delivered-round archive | `docs/plans/_archive/<slug>/` | `git mv` within the closeout commit |
| Temporary process artifacts | `.cache/tmp/` (gitignored) | never under docs/, never git add |

## 2. Status lifecycle (never delete; change status + archive)

```
planned -> active -> delivered (git mv -> _archive/)
                 -> superseded (name the successor, also into _archive/)
                 -> withdrawn (state the reason, into _archive/)
```

The single source of status is the `docs/README.md` index table; a file header status line is only a
redundant anchor.

## 3. Naming and format

- All kebab-case; no date prefix in file names (time goes in the index + header line).
- PLAN.md required sections in order: status board -> architecture/design -> ruling ledger ->
  retirement list -> completed history (commit anchors) -> open items -> recovery anchor.

## 4. Update protocol

Adding / moving / archiving a docs file -> update the `docs/README.md` index table in the same commit
(a missing registration is a violation). Evidence files live alongside the plan in `evidence/`.

## 5. Inspection

```bash
for d in docs/plans/*/; do n=$(basename "$d"); grep -q "$n" docs/plans/README.md || echo "missing index: $n"; done
```