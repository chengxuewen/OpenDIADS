---
name: security-hardening
description: "Security audit and hardening: OWASP top 10, hardcoded secrets/ports/URLs, auth flow, unsafe/FFI boundaries, untrusted input. Phase 1 is a quick hardcode scan. Use before commits touching auth, input, crypto, FFI, or file/network boundaries."
---

# security-hardening — Boundary Audit

> Security is a trust boundary, checked at every crossing.

## Phase 1 — quick hardcode scan

```bash
grep -rn "sk-\|api_key\|password=\|BEGIN.*PRIVATE" --include="*.rs" --include="*.ts" crates/ 2>/dev/null || true
```

Any real secret -> STOP, rotate, then fix.

## Phase 2 — boundary audit (OWASP top 10 lens)

- Input validation at every external boundary (user, network, file, FFI).
- AuthN / AuthZ verified; no bypass path.
- Injection (SQL / shell / template) prevented.
- Unsafe / FFI: pointers and lengths validated at the boundary; every `unsafe` block has `// SAFETY:`.
- Error messages do not leak secrets or internal detail.
- Dependencies audited (`cargo audit` or manual review when absent).

## Response protocol

Found an issue -> STOP, fix CRITICAL first, rotate exposed secrets, sweep for the same class.

## Hand-off

- Full code verdict -> `code-review-and-quality`.
- Record the lesson -> `lesson-review`.