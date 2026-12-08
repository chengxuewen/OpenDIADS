---
name: source-driven-development
description: "Ground every external dependency decision in official docs/source/examples before using it; no invented or minimal speculative usage. Use when integrating any external crate, protocol, SDK, or build tool."
---

# source-driven-development — Official Usage First

> When using a library, follow its official docs, source, and examples. Inventing a minimal
> interface is a defect (C18-class lesson).

## Procedure

1. Locate the official source for the exact version in use (docs + repo + examples).
2. Confirm the API shape and version-specific behaviour from that source.
3. Prefer the documented usage; only deviate with a stated reason.
4. Record the source (URL or vendored path) next to the integration.

## Anti-patterns

- Reconstructing an API from memory or from another version.
- Trimming a dependency to a "minimal interface" that drops required semantics.
- Trusting a blog over the official docs for a versioned API.

## Hand-off

- Contract design -> `api-interface-design`.
- Verify a claim -> `evidence-critic` role.