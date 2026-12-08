# Rust Security

> This file extends [common/security.md](../common/security.md) with Rust-specific content.

## Untrusted input boundaries

- Validate and bound every external byte stream before parsing (the compiler input, bytecode frames,
  protocol messages). Explicit `sizeof + NULL`-style bounds checks map to Rust slice ranges.
- No panics on untrusted input; return typed errors.

## Unsafe / FFI

- Every `unsafe` block carries `// SAFETY:` naming the invariant.
- FFI surfaces (C ABI, napi, ctypes) validate pointers/lengths at the boundary; never trust a caller.

## Secrets

```bash
grep -rn "sk-\|api_key\|password=" --include="*.rs" crates/ 2>/dev/null || true
cargo audit 2>/dev/null || echo "cargo audit not installed"
```