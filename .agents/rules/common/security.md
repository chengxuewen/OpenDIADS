# Security Guidelines

> Always-on. Rendered into every host's resident context.

## Mandatory Security Checks (before ANY commit)

- [ ] No hardcoded secrets (API keys, passwords, tokens)
- [ ] All user inputs validated at system boundaries
- [ ] SQL injection prevention (parameterized queries)
- [ ] XSS prevention (sanitized HTML)
- [ ] CSRF protection enabled
- [ ] Authentication / authorization verified
- [ ] Rate limiting on all endpoints
- [ ] Error messages do not leak sensitive data

## Secret Management

- NEVER hardcode secrets in source; use environment variables or a secret manager
- Validate that required secrets are present at startup
- Rotate any secret that may have been exposed

## Security Response Protocol

If a security issue is found:

1. STOP immediately
2. Invoke the `security-hardening` skill
3. Fix CRITICAL issues before continuing
4. Rotate any exposed secrets
5. Review the entire codebase for similar issues

## Executable Checks

```bash
# Verify: no plaintext secrets in Rust sources
grep -rn "sk-\|api_key\|password=" --include="*.rs" crates/ 2>/dev/null || true
# Verify: dependency audit
cargo audit 2>/dev/null || echo "cargo audit not installed (native fallback: manual review)"
```