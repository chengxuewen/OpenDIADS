# Verification-baseline gate fixtures (E0-7/D238/D247)

`cases.json` lists C0 negative mutations applied to temporary copies of the threat model,
verification baseline, hermetic runner, nightly workflow/script, tool-matrix pins and doc
links by `scripts/verification-baseline-check.py --self-test`. Each mutation must fail the
validation with its named error; the unmutated copy must pass. The real repository files are
never modified by the self-test.
