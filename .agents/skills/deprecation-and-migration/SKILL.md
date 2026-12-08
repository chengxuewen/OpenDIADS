---
name: deprecation-and-migration
description: "Deprecate and migrate a surface safely: mark the old, publish a migration path, keep an alias until consumers move, then remove it behind a guard. Use when retiring an API, flag, config key, or crate surface."
---

# deprecation-and-migration — Retire Without Breaking

> Old surface stays working until every consumer has moved, then a guard proves it is dead.

## Phases

1. **Mark**: annotate the old surface as deprecated with the replacement and a target.
2. **Migrate**: publish the path (doc + example); keep the old behaviour identical meanwhile.
3. **Alias**: route old -> new so consumers keep working.
4. **Remove**: delete behind a guard (a test/gate that fails if the old surface is still used).
5. **Record**: supersede the decision/convention; never rewrite history.

## Anti-patterns

- Removing a public surface in the same change that announces its deprecation.
- Deleting the alias before consumers have moved.

## Hand-off

- Design the new contract -> `api-interface-design`.
- Release the removal -> `shipping-and-launch`.