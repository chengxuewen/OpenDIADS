# VxWorks — Source Research Notes

> **Source analysis**, but a WEAKER one than the others in this directory: no VxWorks source
> tree exists under `.refinfo/`, and the product is closed-source. Everything below comes
> from vendor-published web pages, read on 2026-12-11. **No code was read.**
>
> | Field | Value |
> |---|---|
> | Product | VxWorks real-time operating system |
> | Vendor | Wind River Systems |
> | Where obtained | `windriver.com/products/vxworks` and related product pages, fetched 2026-12-11 |
> | Source code read | **None.** Closed source; no tree in `.refinfo/` |
> | Licence | Commercial, per-seat and per-project. Nothing is reusable |
> | Role here | Reference for certification practice, partitioning product split, multi-core certification |

## 0. Evidence caliber — read this first

This file is deliberately weaker than [`sylixos`](sylixos.md), [`qpc`](qpc.md) or
[`openplc-runtime`](openplc-runtime.md), all of which were written from source trees.

- Every statement below is **vendor marketing prose or vendor documentation summary**,
  not code, not a specification, and not an independent measurement.
- Where a claim would need a certificate number, a standard's clause, or a latency figure,
  it is **not stated** if the vendor page did not state it in the text that was read.
- The pages are large (100–200 KB each) and mostly navigation; the extracted sentences below
  are quoted because they were actually present in the fetched HTML, not paraphrased from
  memory.
- **Nothing here was verified against a certification body's register.**

## 1. What it is

A commercial real-time operating system for embedded and mission-critical systems, sold with
certification evidence packages. Wind River's own framing: "Safety certified RTOS with
deterministic performance and reliability for mission-critical embedded systems", and
"Build high-performance, safety-certifiable embedded systems software, where 99.9999%
reliability won't do."

## 2. Certification — the one thing this file is actually good for

Vendor-published claims, quoted:

| Claim | Vendor text | What it means for us |
|---|---|---|
| Standards named | "DO-178C / EUROCAE ED-12C, IEC 61508, IEC 62304, ISO 26262" | Four distinct domains: avionics, general functional safety, medical, automotive. Certification is domain-specific, not one badge |
| Track record | "Safety-Certifiable, 600+ Programs Certified" | Certification is a **program**, run per project, not a product attribute |
| Evidence model | "our safety variants provide the commercial off-the-shelf certification evidence you need. **Certify only the code you build**, backed by a platform that is already certified" | The OS ships *evidence*, and the customer certifies only their application. This is the commercially important idea |
| Multi-core certification | "Collins Aerospace and Wind River reduced certification risks … achieving DO-178C DAL A certification on multi-core" | **DAL A on multi-core is achievable**, which is the question our D82/D93 deferral implicitly dodged |
| Multi-core interference | "Mitigation of interference in multicore processors for A(M)C 20-193" | The hard part of multi-core certification is **interference between cores**, and there is a named guidance document for it |

**This is the single most useful finding in the file.** Our D93 item 8 deferred partitioning
"until a target with an MPU and a certified deployment". VxWorks shows the shape of that
path: certification is per-program, the OS supplies pre-built evidence, and **multi-core
interference is the named obstacle** (A(M)C 20-193), not raw hardware capability.

## 3. Time and space partitioning — again a separate product

The vendor's product line splits the same way SylixOS's does:

| Product | Position |
|---|---|
| VxWorks | the general safety-certifiable RTOS |
| **VxWorks 653** | the ARINC-653 partitioned variant, used on aircraft programmes |
| **Helix Virtualization Platform** | a mixed-criticality hypervisor letting "multiple operating systems, such as VxWorks, Linux and Android, run simultaneously on a single SoC" |

VxWorks 653 is named in the vendor's own case material: "AgustaWestland selected VxWorks 653
for its high performance" on a tilt-rotor aircraft programme.

**Two independent commercial vendors (ACOINFO with Matrix653, Wind River with VxWorks 653)
both deliver partitioning as a separate product or a hypervisor, never as a mode of the
general-purpose RTOS.** That is now a twice-confirmed industry pattern, and it is the
strongest support D93 item 8 has.

## 4. Multi-core

- SMP and AMP are both supported commercially; the vendor page for Helix speaks of
  "x86, Arm, and RISC-V architectures" with "mixed-criticality workloads" coexisting.
- The certification material treats **inter-core interference** as the central problem
  (A(M)C 20-193 mitigation), which is a different concern from scheduling policy: it is
  about proving one core's cache and memory traffic cannot make another core miss its
  deadline.
- **No scheduling algorithm, priority range, tick value or quantum is published on the pages
  read.** Those are behind the documentation portal.

## 5. What is genuinely instructive for OpenDIADS

1. **Partitioning is a product, not a flag.** Confirmed twice. D93's deferral is right, and
   its unlock condition should say "a partitioned OS or a hypervisor", not "an MPU".
2. **Certification is per-program, with the OS supplying pre-built evidence.** If this
   project ever wants a certified claim, the shape is: certify the runtime once, certify the
   application per project. That is a packaging decision long before it is a technical one.
3. **Multi-core certification is blocked by interference, not by scheduling.** Our D77
   "one scheduler per core, nothing shared" helps **one half** of that argument and not the
   other, and the distinction matters:
   - **Data-race interference** (two cores touching one word): D77's stateless schedulers
     plus D78's single-writer rule plus D93's tick snapshot remove this class structurally.
   - **Timing interference** (core A's cache and memory traffic making core B miss a
     deadline): untouched by any of our rulings. The snapshot adds a 1 KiB copy per tick,
     which is memory traffic rather than a reduction in it. This is the A(M)C 20-193
     concern, and it stays unaddressed.
   D82 builds one core, so the question is academic today. It should not be quoted as
   evidence that multi-core certification would be easy.
4. **A real-time OS can be certified and still be a general-purpose POSIX system.** The
   "safety variant" is a packaging and evidence question, not a rewrite.

## 6. Licence boundary (CRITICAL)

- **Closed source, commercial.** No code is available to read, let alone copy.
- Nothing from Wind River may enter this project in any form. There is no permissive path
  here at all — not even the "read it and re-derive" route that GPL sources allow, because
  there is nothing to read.
- What may be used is **public, published product positioning**: the fact that certification
  is per-program, that partitioning is a separate product, and that interference is the
  multi-core obstacle. Those are facts about the industry, learned from public pages.

## 7. What was NOT verified

| Claim | Status |
|---|---|
| Certification levels actually held, certificate numbers, issuing bodies | **Not verified.** The page names standards and a programme count, nothing more |
| Whether VxWorks 653 implements ARINC 653 Part 1 or Part 2, and its partition-scheduling algorithm | **Not read.** No design document was retrieved |
| VxWorks scheduling policy, priority range, tick and quantum values | **Not published on the pages read** |
| Latency, jitter, context-switch cost figures | **Not quoted.** Marketing pages carry none that were found |
| A(M)C 20-193's actual content | **Not read.** Only its existence and subject (multi-core interference) were confirmed |
| Helix's partitioning model (spatial only, or time too) | **Not verified.** The page describes coexistence, not the mechanism |
| Any VxWorks source | **None exists to read** |

## 8. Bottom line

VxWorks contributes one thing this project cannot get from a readable source tree:
**evidence that the certification path is real and what its shape is** — per-program, with
vendor-supplied evidence, and with multi-core interference as the named obstacle rather than
hardware capability.

It contributes nothing about kernel internals, because none are published. For scheduling
mechanics, [`sylixos`](sylixos.md) and [`qpc`](qpc.md) are the usable references; this file
should be cited only for certification and product-split claims.
