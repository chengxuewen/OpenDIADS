# Delivery-review team (orchestration intent, host-neutral)

> A team is an orchestration intent, not a host file format. The main session is the lead; there is
> no separate lead role. Members below must be existing roles. Discipline follows `expert-panel-review`
> (P2 skill): announce the lineup, independent conclusions first, keep disagreements, lead merges but
> does not review.

## Members (constant core)
- code-reviewer
- evidence-critic

## Scenario mounts (1-2, chosen from existing domain roles per the change)
Pick the mount(s) that match the delivery surface; they are lenses on the review, not new roles.
Examples: `rust-core` (crate contract), `toolchain-compiler` (bytecode contract), `release-captain`
(pin/pointer), `build-ci` (gates not weakened).

## Product
A five-axis verdict on the change plus per-finding evidence, with the gate chain confirmed green.

## Flow
1. Announce the lineup and the mounts chosen.
2. Each member forms an independent conclusion first.
3. Keep disagreements on the record.
4. The lead merges the verdict; the lead does not review its own change.