# Scheduling-contract gate fixtures (P1-3/D254-D257 N0/M0)

`cases.json` lists C0 negative mutations applied to temporary copies of the v2 contract,
deployment/platform config contract, project.yaml contract, architecture and PLAN by
`scripts/scheduling-contract-check.py --self-test`. Each mutation must fail the checker with
the named error; the unmutated copies must pass. Named negatives include missing profile
error ID, missing profile matrix row, 4c accepted claim, unbounded U native block admission,
parallel scheduling schema accepted, implicit profile fallback/default accepted, deleted D204
manifest profile anchor, missing worker_pool rejection, and missing cross-references. The real
repository files are never modified by the self-test.
