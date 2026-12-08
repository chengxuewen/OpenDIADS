# Unity — Source Research Notes

> Status: source-research, English. An analysis of a third-party codebase, not a
> translation and not a product claim. Peer to `docs/reference/`.

**Repo**: `.refinfo/Unity` — Unity Test, a unit testing framework for C, by ThrowTheSwitch
(Mike Karlesky, Mark VanderVoord, Greg Williams).
**Version**: 2.7.2. **Language**: C. **Size**: 6,697 lines across `src/` + `extras/`.
**License**: MIT — **compatible** with this project's Apache-2.0.

## 1. What it is

Unity is a unit testing framework built for C, focused on embedded toolchains. It tests
code targeting microcontrollers big and small. The core is a single C file and a pair of
headers, designed to be dropped into any existing build without disrupting it.

Its role in the corpus is different from the others: it is the **test harness peer**, the
proof that "one C file + a pair of headers" is a deployable shape for a testing layer.
That is directly relevant to OpenDIADS's gate design.

## 2. Architecture — one file, two headers

```
src/unity.c          the whole implementation
src/unity.h          the public assertions API
src/unity_internals.h  the internal types (not for direct include)
extras/
├── fixture/         test fixture pattern
├── memory/          memory leak detection harness
└── bdd/             BDD-style assertions (given/when/then)
```

The hub is `unity.h`, the single public header — the same one-header discipline OpenDIADS
applies to `opendiads_bc.h`. The implementation is deliberately monolithic: the framework
is not meant to be split, because it must compile on toolchains with no build system at all
(`ceedling` is the optional build helper).

## 3. Key API surface

| Category | Symbol family | Note |
|---|---|---|
| Assertions | `TEST_ASSERT_TRUE`, `TEST_ASSERT_EQUAL`, `TEST_ASSERT_*` | ~130 assertions |
| Float compare | `TEST_ASSERT_EQUAL_FLOAT`, `TEST_ASSERT_FLOAT_WITHIN` | tolerant compare |
| Messages | `TEST_FAIL_MESSAGE`, `TEST_IGNORE_MESSAGE` | custom diagnostics |
| Runner generation | `unity.h` macros + the Ruby helper | auto test-runner |
| Leak harness | `extras/memory` | `malloc`/`free` accounting |

The `TEST_ASSERT_*` family is a **macro-table**, not function pointers — it stays in the
same GJB-compatible territory OpenDIADS pins for its gates.

## 4. What is worth reusing

| Concept | Why it matters |
|---|---|
| One-file + two-header test framework | our RTE test layer could adopt this exact shape |
| `TEST_ASSERT_*` macro discipline | matches our gate macro style |
| The `extras/` layering (fixture/memory/bdd as optional extras) | a pattern for optional test capabilities without bloating the core |
| Auto test-runner generation | how to keep the runner in sync with the suite |

Because Unity is **MIT**, unlike the GPL rows above, the code itself is reusable — but the
value here is mostly the shape, not the lines.

## 5. What is NOT to reuse

- The Ruby-based test-runner generator adds a Ruby dependency at build time; OpenDIADS
  keeps its generator layer in the existing `scripts/agents/*.py` (Python), so the Rust/
  C side should not pick up a Ruby requirement. Keep the *shape*, not the runner.

## 6. License boundary

MIT is compatible with Apache-2.0. We may reuse code and design. Attribution is required
in the notice file. This is the one repo in this batch with a green light.

## 7. Bottom line

Unity is the proof that a testing framework can be a single C file and a pair of headers,
MIT, and usable in embedded toolchains. It is the reference shape for our test layer, not a
source to port line-for-line.