# Code Review Standards

> The review-verdict authority is the `code-review-and-quality` skill (Blocking / Optional / Nit /
> FYI; Approve / Request Changes / Needs Discussion). This file is a checklist projection.

## When to review

- After writing or modifying code
- Before any commit to shared branches
- On security-sensitive code (auth, payments, user data)
- Before merging pull requests

## Five axes

correctness, safety (security), clarity (maintainability), test coverage, gate health.

## Severity ladder

| Level | Meaning | Action |
|---|---|---|
| CRITICAL | security vulnerability or data-loss risk | BLOCK -- fix before merge |
| HIGH | bug or significant quality issue | WARN -- should fix before merge |
| MEDIUM | maintainability concern | INFO -- consider fixing |
| LOW | style or minor suggestion | NOTE -- optional |

## Review checklist (before marking complete)

- [ ] Readable, well-named; functions < 50 lines; files < 800 lines
- [ ] No deep nesting (> 4 levels)
- [ ] Errors handled explicitly; `unwrap()` absent in production Rust
- [ ] No hardcoded secrets (run the security scan)
- [ ] Tests exist and pass; coverage judged (not a bare zero count without a positive control)

## Workflow

1. `git diff` to understand the change
2. Security checklist first
3. Quality checklist
4. Run the relevant tests
5. Use the `code-reviewer` role for a five-axis verdict; every finding carries a reproducible command