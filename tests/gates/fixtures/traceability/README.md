# Traceability gate fixtures (E0-2/D230)

`base.json` is the positive fixture used by `scripts/traceability-check.py --self-test`.
`negative/*.json` are fail-closed negative cases derived from it (missing row, orphan ID,
duplicate row, unknown status, fake implementation/test path, implemented without tests,
verified without evidence, deferred without unlock, superseded without successor,
slice row without a resolving ruling). `plan_contradictory.md` proves a task-card done
claim that contradicts the slice row fails. The self-test writes and tampers a view in a
temporary fixture file to prove generated-view drift detection.
