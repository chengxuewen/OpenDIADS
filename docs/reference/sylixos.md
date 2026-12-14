# SylixOS — Source Research Notes

> **Source analysis**, not translated prose. Read directly from the vendor's own published
> archive and documentation site, not from a donor translation.
>
> | Field | Value |
> |---|---|
> | Product | SylixOS large-scale embedded real-time operating system |
> | Vendor | ACOINFO (翼辉信息) <!-- c1:allow:trigger -->, Beijing |
> | Version read | v1.8.3 base source archive (`sylixos-base-v183.zip`) |
> | Where obtained | `http://www.sylixos.com/download/sylixos-base-v183.zip`, fetched 2026-12-11 |
> | Archive size | 57,107,460 bytes, 10,439 files, 149,177,029 bytes unpacked |
> | Licence | See §7. Dual-licensed commercial + open source; the archive carries the terms |
> | Role here | Reference for time/space partitioning, SMP, priority design, safety editions |

## 1. What it is

A POSIX-compatible large embedded RTOS, used by the vendor in aerospace, military, rail,
power and industrial-controller products. The archive is the "base" source tree: the kernel
plus its bundled third-party libraries (OpenSSL, lua, pcap, tcpdump, ffi, expat, gtest,
readline, sunrpc, pciutils, unfsd, sqlite3) and a **VxWorks compatibility layer**.

Two facts about the delivery matter for anyone reading this file:

1. **The archive is the kernel source.** `libsylixos/SylixOS/` holds it: 4,128 entries,
   295 `.c` files under `kernel/`, and about 158,800 lines across `kernel/`, `include/`
   and `api/`. This is not a header-only SDK.
2. **The source comments are GBK-encoded Chinese**, so a UTF-8 reader sees mojibake in the
   prose while the code itself reads normally. Everything cited below was either read from
   code or converted with `iconv -f GBK`. This matters operationally: a future reader who
   greps the archive for Chinese design notes must convert first.

## 2. Architecture — kernel and what sits on it

```
libsylixos/SylixOS/
├── kernel/            the real-time kernel proper
│   ├── core/          295 .c files' worth of mechanism (scheduler, locks, IPC, heap)
│   ├── cache/  vmm/   cache and virtual-memory management
│   ├── list/  tree/   intrusive containers
│   ├── include/       private kernel headers (k_*.h)
│   └── show/          diagnostics: thread/stack/heap dumps
├── include/           public headers (sched.h, sched_rms.h, …)
├── api/               Lw_Api_* wrapper layer
├── arch/              per-architecture BSP and assembly, including bspSmp.c
├── config/kernel/     static configuration (kernel_cfg.h and friends)
├── fs/  net/  drv/    file systems, network stack, drivers
└── posix/             POSIX conformance layer
```

Design points visible in the code, not inferred from marketing:

- **The scheduler is one file.** `kernel/core/_Sched.c` is 518 lines and carries the whole
  dispatch path, with a 20-year changelog in its header (SMP support added 2009-04-29,
  interrupt-context scheduling 2011-02-22, cross-core IPI notification 2013-07-17,
  CPU-stop 2014-07-21).
- **The ready set is a two-level bitmap.** `kernel/core/_CandTable.c` (515 lines) keeps a
  per-CPU ready bitmap plus a global one, and picks the next thread with `_BitmapHigh` —
  the classic constant-time highest-priority lookup. A separate "candidate" (PCBB) table
  caches the per-priority queue head so the common path does not walk a list.
- **SMP is a first-class mode, not an afterthought.** `_SmpSpinlock.c` (512 lines),
  `_SmpSpinlockKernel.c`, and `_SmpIpi.c` (425 lines) implement per-CPU spinlocks and
  inter-processor interrupts. The IPI path has its own lock and a trace hook
  (`LW_IPI_LOCK` / `LW_IPI_UNLOCK`, `_SmpIpi.c:40-56`).
- **Lock types are graded by what a caller may do while holding one.** The spinlock
  changelog records three separate introductions: an IRQ-safe form, a "Task" form that
  permits blocking calls, and a "raw" form for atomic variables
  (`_SmpSpinlock.c`, header changelog 2015-05-15/16, 2016-04-26).

## 3. Scheduling model (the part most relevant to a PLC runtime)

### 3.1 Priority numbering — lowest number is highest priority

`kernel/include/k_priority.h` states the range and the comparison rule:

| Item | Value | Anchor |
|---|---|---|
| Highest priority | `0` | `LW_PRIO_HIGHEST` |
| Lowest priority | `255` | `LW_PRIO_LOWEST` |
| Comparison | `LW_PRIO_IS_HIGH(p1,p2)` is `(p1 < p2)` | `kernel/include/k_internal.h:487` |

The same header defines a **priority banding scheme** so that applications stay out of the
kernel's reserved range:

| Band | Value | Intended occupant |
|---|---|---|
| `LW_PRIO_EXTREME` | 0 | highest; 0-9 is reserved for user tasks with extreme real-time needs (since 3.6.0) |
| `LW_PRIO_T_EXCPT` | 10 | the exception thread (`t_except`) |
| `LW_PRIO_T_TICK` | 20 | the tick thread (`t_tick`) |
| `LW_PRIO_T_ITIMER` | 30 | the interval timer thread (`t_itimer`) |
| `LW_PRIO_CRITICAL` | 50 | critical processing |
| `LW_PRIO_REALTIME` | 100 | real-time processing |
| `LW_PRIO_HIGH` | 150 | high |
| `LW_PRIO_NORMAL` | 200 | normal |
| `LW_PRIO_LOW` | 250 | low |
| `LW_PRIO_IDLE` | 255 | idle |

Named kernel threads sit ABOVE the reserved range and below or inside the bands: the exception,
tick and interval-timer threads at 10, 20 and 30; network, bus and job threads at 110; the shell
and service threads at 150 and 160; hot-plug at 250; cache write-back at 252, reclaim at 253 and
power management at 254. The header's own comment states that since 3.6.0 the system keeps
priorities 0-9 for user tasks with extreme real-time needs and no longer uses them itself. Interrupt priorities have their own 0–255 range.

**Take-away for this project**: the "0 is highest" direction that D92 chose matches a
production RTOS with 20 years of history. The banding is NOT "reserve the lowest numbers for the
kernel": the kernel keeps 0-9 free for the user and puts its own threads at 10 and above. D92,
which lets a task declare 0, therefore agrees with this vendor rather than departing from it
(D97). Correction 2026-12-14: an earlier version of this section placed the kernel threads at 0,
10 and 20 and read the banding as a kernel reservation; the vendor header says otherwise.
band reserved for the scheduler itself.

### 3.2 Time slice and policy

- `LW_CFG_SLICE_DEFAULT` is **10 ticks** (`config/kernel/kernel_cfg.h:112`).
- Preemption is implied by the candidate table: the bitmap lookup runs on every
  ready-set change, and the IPI path exists precisely so one core can tell another that a
  higher-priority thread became ready.
- Rate-monotonic scheduling exists at **two levels**, and the POSIX one was read: a kernel RMS
  object (`kernel/interface/RmsCreate.c`, `API_RmsCreate`, gated by `LW_CFG_RMS_EN`) and a POSIX
  helper (`posix/sched/sched_rms.c`, `sched_rms_init` / `sched_rms_period`). The helper sets the
  thread to FIFO policy only (`sched_rms.c:47`); `sched_rms_period` reads `CLOCK_MONOTONIC`, sleeps
  the remainder of a fixed-period budget and returns `EOVERFLOW` when the body overran its period
  (`sched_rms.c:91-124`). It converts nothing into a priority; the caller assigns priorities that
  match periods. The kernel object's own body (`_RmsLib.c`) was **not** read.

### 3.3 What the kernel provides around the scheduler

Confirmed present by file, not by claim: kernel semaphores, message queues, work queues,
interrupt bottom halves (`kernel/` plus `drv/concurrency_and_synchronization/`), priority
inheritance (a `LW_PRIO_DEF_CEILING` default of `LW_PRIO_REALTIME` is defined for system
mutexes), and a documented priority-inversion topic in the manual set.

## 4. Time and space partitioning — a separate product, not a kernel mode

This is the finding that most affects our D93 item 8.

The vendor **does not** implement ARINC-653-style partitioning inside SylixOS. It sells it
as a distinct product on the same product page:

| Product | What it is (per the vendor's own site navigation) |
|---|---|
| SylixOS | the general large RTOS described above |
| **SylixOS 安全认证版** <!-- c1:allow:trigger --> | a safety-certified edition of SylixOS |
| **Matrix653 分时分区操作系统** <!-- c1:allow:trigger --> | a time-and-space-partitioned OS, a separate product |
| QuickAMP | mixed multi-OS |
| QuickVisor | hypervisor |

So partitioning is delivered by **a different operating system (Matrix653) or by a
hypervisor (QuickVisor)**, not by a flag in SylixOS. That is the strongest available
evidence for the position D93 took: partitioning is not a scheduler feature you switch on,
it is a different product with a different certification story.

**Not verified**: Matrix653's internal design, its partition scheduling algorithm, or
whether SylixOS itself gained partitioning in a version newer than the 1.8.3 archive.
See §8.

## 5. Safety and certification

- A **safety-certified edition** is sold (`SylixOS 安全认证版` <!-- c1:allow:trigger -->), which is the vendor's own
  statement that certification is a product line, not a build flag.
- The archive read here is the **base** tree. It contains no certification evidence package,
  no DO-178C/EC-61508 artefacts, and no test suite keyed to a standard.
- **No certificate number, no SIL/ASIL level claim, and no standards list were verified
  from a primary document this session.** Anything stronger than "a certified edition
  exists" would be a guess. See §8.

## 6. Multi-core

- SMP support is real code, not a claim: per-CPU ready bitmaps
  (`LW_CPU_RDY_BMAP` in `_CandTable.c`), cross-core IPIs (`_SmpIpi.c`), and per-CPU
  spinlocks (`_SmpSpinlock.c`).
- The scheduler distinguishes a **local** dispatch decision from a **global** one:
  `_CandTableSeek` first looks at the current CPU's bitmap, and only consults
  `LW_GLOBAL_RDY_BMAP` when the local one is empty (`_CandTable.c:40-77`). That is a
  deliberate design for cache locality: most decisions never touch the global structure.
- **Affinity decides which table a thread enters, and this corrects an earlier reading of
  this file.** `_ReadyTableAdd` inserts a thread whose `TCB_bCPULock` is set into **its own
  CPU's** bitmap and only falls back to the global table for unbound threads
  (`kernel/core/_ReadyTableLib.c:36-44`; the same branch in `_ReadyTableDel` at `:59-67`).
  So SylixOS is not "a global ready set for everyone" against our D77 "no sharing": it is a
  **dial**. A core-affine thread — which is what a period-bound PLC task is — never touches
  the global structure and never triggers the cross-core notify. D77 sits at one end of a
  spectrum the vendor already implements, not in opposition to it.
- A second BSP path exists per architecture (`arch/x86/bsp/bspSmp.c`, `arch/ppc/bsp/bspSmp.c`),
  and `arch/mips/mpcore/mipsMpCoreAsm.S` shows assembly is confined to the arch layer.

**Compare with D77/D82**: our ruling binds a task to one core at configuration time and
gives each core its own scheduler with no shared state. SylixOS instead keeps a global
ready bitmap that any core may consult, and pays for it with spinlocks and IPIs. Both are
coherent; they optimise different things. Ours avoids locks by forbidding migration;
theirs avoids migration limits by locking. **The consequence for us is that D93's input
snapshot remains the right answer only while we have no shared scheduler state** — the
moment a global ready set appears, the snapshot's "no lock in the core" property is gone.

## 7. Licence boundary (CRITICAL)

- The archive is the vendor's **published base source**, dual-licensed: a commercial licence
  and an open-source licence, with the specific open-source terms carried in the archive and
  on the vendor site. **The precise open-source licence text was not read this session** —
  do not assume GPL or Apache either way.
- **Do not copy code.** Nothing in this project may take a line from `libsylixos/`. The
  licence question is unresolved, and even a permissive reading would not justify importing
  a kernel whose coding standard (two-space indent, GBK comments, `LW_` prefixes) is unlike
  ours.
- **What may be taken is the shape**: the priority banding table, the two-level ready
  bitmap, the graded spinlock taxonomy, and — most valuable — the *product split* that keeps
  partitioning in a separate OS rather than a kernel mode.
- The `libVxWorks/target/h/` compatibility headers show the vendor treats VxWorks API
  compatibility as a shim layer of headers plus glue, not a fork. That is the same
  "port is an include shim, never a core fork" discipline our D24 already holds.

## 8. What was NOT verified (read this before citing this file)

| Claim | Status |
|---|---|
| Matrix653's partition-scheduling algorithm | **Not read.** Only its existence and product name were confirmed from the vendor site. |
| The open-source licence text and its exact terms | **Not read.** The archive carries terms; they were not opened. |
| Certification level (SIL/ASIL/DO-178C DAL) and certificate numbers | **Not verified.** Only that a certified edition is sold. |
| `_RmsLib.c` body — how the kernel RMS object schedules | **Not read.** The POSIX helper `sched_rms.c` was read (section 3.2); the kernel object's own body was not. |
| Real-time figures (latency, jitter, context-switch cost) | **Not measured and not quoted.** No benchmark was run and no vendor number was copied. |
| Whether newer versions add partitioning to SylixOS itself | **Not checked.** Only v1.8.3 was read. |
| The documentation site's prose | **Not readable statically.** `wiki.sylixos.com` and the vendor product pages render their body with JavaScript; the archive and the code were used instead. |
| The `IGC` PLC products mentioned on the vendor site | **Not investigated.** They are a separate product line that happens to run this OS. |

## 9. Bottom line

SylixOS is the most directly comparable reference this project has found for the questions
D91–D96 were deciding, because it is a **production RTOS whose kernel source we can read**
rather than a PLC application layer over an opaque OS.

Three of its choices corroborate rulings we made on thinner evidence:

1. **0 is the highest priority number** (`k_priority.h`, `k_internal.h:487`) — D92's
   direction is the industry direction, not a local convention.
2. **Its time slice is a DURATION, and ours is a COUNT.** `LW_CFG_SLICE_DEFAULT` is 10
   **ticks** (`kernel_cfg.h:112`). D93's quantum is a number of **instructions**, because D83
   forbids the scheduler a clock ("a count is not a duration", D80 item 2). The number 10
   therefore does **not** transfer: SylixOS can convert duration to a scheduling decision
   because it owns a tick interrupt; our core cannot. Do not paste 10 into an instruction
   budget.
3. **Partitioning is a separate operating system, not a kernel switch** (vendor product
   line) — D93 item 8 deferred it on hardware grounds; SylixOS defers it on *product*
   grounds, which is a stronger argument than ours.

One of its choices initially looked like a challenge and turned out to be a corroboration:
it keeps a global ready bitmap **for threads that are not core-bound**, and gives a
core-bound thread a per-CPU bitmap with no global access and no cross-core IPI
(`_ReadyTableLib.c:36-44`). Our D77 forbids migration outright, which puts every task in the
cheap case. The dependency D93 does not state is this: the input snapshot is only defensible
while the scheduler has no shared state, so **if a global ready set ever appears, the
snapshot's "no lock in the core" property is gone with it.**
