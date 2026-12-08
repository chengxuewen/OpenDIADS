---
name: adjudication-walkthrough
description: "One-at-a-time adjudication: present exactly one decision, its options, and a recommendation, then wait for the user's ruling before the next. Use when the user says 'adjudicate one by one', 'one at a time', or asks to rule items sequentially rather than as a batch."
---

# adjudication-walkthrough — Rule One Item, Then the Next

> Never dump a batch of decisions. One item, options, recommendation, wait, next.

## Protocol

1. State the single item and why it is separable from the rest.
2. Present 2-3 concrete options; mark your recommendation and the tradeoff.
3. Wait for an explicit ruling. Silence / "continue" is not a ruling.
4. Record the ruling (plan ledger row, decision, or convention) immediately.
5. Only then advance to the next item.

## Format per item

```
Item <id>: <one-line question>
  A) <option> -- <pro/cons>
  B) <option> -- <pro/cons>
  recommend: <letter> because <one line>
```

## Anti-patterns

- Listing ten decisions in one message ("here are all the questions").
- Advancing without a recorded ruling.

## Hand-off

- High-stakes single artifact needing several voices -> `expert-panel-review`.
- Whether to act at all -> `think-before-act`.