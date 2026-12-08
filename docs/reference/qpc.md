# QPC — Source Research Notes

> Status: source-research, English. This is an analysis of a third-party codebase, not a
> translation and not a product claim. It is peer to `docs/reference/` (which holds
> translated donor prose); this directory holds our own architectural reading of source.

**Repo**: `.refinfo/qpc` — QP/C Real-Time Event Framework (RTEF), by Quantum Leaps, LLC.
**Version**: QP/C 8.1.7. **Language**: C (C11). **Size**: 6,697 lines of C across
`src/` + `include/` (16 port layers).
**License**: Dual — GPL (open-source) **and** commercial. See section 7.

## 1. What it is

QP/C is a lightweight implementation of the asynchronous, event-driven **Active Object**
(Actor) model of computation, aimed at real-time embedded systems (MCUs). It is both:

- a **software infrastructure** for building applications as Active Objects, and
- a **runtime environment** that executes those Active Objects deterministically.

The framework also supports **Hierarchical State Machines** (UML statecharts, UML 2.5) to
specify the behavior of Active Objects. QP/C can be viewed as a modern, asynchronous,
event-driven real-time operating system (RTOS).

## 2. Architecture — the four-module split

```
src/
├── qf/   framework core: active object, event queue, time events, state machine base
├── qk/   kernel (non-preemptive run-to-completion scheduler)
├── qs/   software tracing (QS)
└── qv/   QV kernel — simpler, cooperative kernel variant
include/
└── qpc.h  the public umbrella header (only include permitted)
```

The **hub is `qpc.h`** — the single interface. This is the same "one public header, frozen
surface" discipline OpenDIADS applies to `opendiads_bc.h`, which is why it is worth
studying.

## 3. Key API surface (what a reader must know)

| Concept | Symbol family | Note |
|---|---|---|
| Active object base | `QActive_ctor`, `QActive_start` | one per async actor |
| Event | `QEvt`, `QEvt_ctor`, `QTimeEvt` | plain struct, no RTTI |
| State machine | `QHsm_top`, `QHsm_init`, `QHsm_dispatch` | hierarchical, `QState` returns |
| Scheduler | `QF_run`, `QK_onIdle`, `QV_onIdle` | run-to-completion |
| Port | `qep_port.h`, `qk_port.h`, `qf_port.h` | 16 ports: arm-cm, posix, win32, ... |

The **machine model that matters**: a state machine returns a `QState` and the dispatch
loop drives transitions. There is **no function-pointer dispatch table for events** — the
state handler is a `switch` on signal. This is the same choice OpenDIADS pins in `vm.c`
(GJB forbids function-pointer arrays), so the precedent is directly relevant.

## 4. Ports — cross-platform strategy

16 port directories (`arm-cm`, `arm-cr`, `embos`, `freertos`, `msp430`, `posix`,
`posix-qv`, `qep-only`, `qube`, `risc-v`, `threadx`, `uc-os2`, `win32`, `win32-qv`,
`zephyr`, `zephyr`), each a **compiler/OS adaptation layer** that includes the same
`qpc.h` and supplies `qep_port.h`/`qk_port.h`/`qf_port.h`.

This is the same shape OpenDIADS uses: **one frozen contract, N thin adaptation layers**.
The port is a `#include` shim, never a fork of the core. Worth copying the idea; the code
is GPL, so copy the idea only.

## 5. What is worth reusing (concepts only)

| Concept | Why it matters to OpenDIADS |
|---|---|
| Single umbrella header (`qpc.h`) | matches our `opendiads_bc.h` "one header, frozen" discipline |
| Switch-on-signal state dispatch | corroborates our no-function-pointer-array ruling |
| Run-to-completion kernel | our scan cycle is RTC-shaped; the kernel invariant transfers |
| Port = include shim | our STM32 adaptation should be a shim, never a core fork |
| Time events as first-class | our timer event tier can follow the same model |

## 6. What NOT to reuse

- **C11 baseline.** QP/C targets C11; our C89 baseline forbids `stdint`-era conveniences.
  The state-machine *idea* transfers, the source does not.
- **The commercial safety add-ons** (`SafeQP/C`, "Certification Kits") are a separate
  licensed product; nothing here is usable.

## 7. License boundary (CRITICAL)

QP/C is **dual-licensed GPL + commercial**. GPL is **incompatible** with this project's
Apache-2.0. Therefore:

- We may read this source to learn architecture.
- We may **not** copy any line of QP/C code into OpenDIADS.
- Any resemblance must be re-derived from the idea, in our own C89, under Apache-2.0.

## 8. Bottom line

QP/C is the closest C-language precedent in the corpus for "one frozen header + N port
shims + switch-on-signal state machine + RTC kernel." It is **reference architecture**, not
source. Study sections 2–5, copy nothing.