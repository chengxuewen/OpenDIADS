# Contract-sync gate fixtures (E0-6/D229)

`cases.json` lists C0 negative mutations applied to temporary copies of the v1/v2 contracts,
RTE header, vendored header and generated bindings by `scripts/contract-sync-check.py
--self-test`. Each mutation must fail the projection/anchor check with the named error;
the unmutated copy must pass. The real repository files are never modified by the self-test.
