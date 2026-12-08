---
name: api-interface-design
description: "Contract-first design: define traits, protocol messages, and API boundaries BEFORE implementation; enforce backward compatibility and wire-format discipline. Use before adding a public API, a protocol message, a bytecode-contract field, or a crate-level trait."
---

# api-interface-design — Contract First

> The contract is the architecture; code is decoration.

## Surfaces in this repo

| Boundary | Form | Contract |
|---|---|---|
| Rust crate traits | `trait` signatures | trait stability |
| Protocol messages | typed enums (serde) | wire-format discipline, backward compatible |
| Bytecode contract | C ABI header (RTE repo) | frozen version + golden frames (whitepaper section 5) |
| CLI / entry | argument shape | stable verb contract |

## Protocol

1. Write the contract first (types, versions, compatibility rule).
2. Define the compatibility policy: additive is safe; a breaking change needs a hearing.
3. Golden/round-trip tests at the boundary.
4. Only then implement behind the contract.

## Rules

- Enums over open strings for closed sets; a new variant must break the build, not a `_` arm.
- Never invent minimal/speculative usage of an external API (official usage first).

## Hand-off

- Retire an old surface -> `deprecation-and-migration` (P2 skill).
- Land the contract in slices -> `incremental-implementation`.
- Verify a reference symbol -> `evidence-critic` role.