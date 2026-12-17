# docs/reference — reference corpus (English)

> Peer-product reference material in three kinds, all English only so `gate-i18n` covers this
> directory with no exemption (C1):
> 1. **Translated prose** — the donor docs tree translated from Chinese (section "Translated
>    corpus").
> 2. **Source analysis** — our own architectural reading of third-party source code
>    (section "Source analysis").
> 3. **Evidence/research notes** — verified official online documentation plus read-only source
>    findings with URL/date/evidence caliber (section "Evidence and research notes").

## Why this exists

These are **research inputs, not product claims.** Each file records what another project
does, and what (if anything) OpenDIADS takes from it. A file here never asserts that
OpenDIADS implements the described capability — see
[`../plans/product-roadmap/PLAN.md`](../plans/product-roadmap/PLAN.md) section 2 for the
present-state vs vision discipline.

Ruling sync (D243, 2026-12-17): under D243 every donor/reference document is non-normative,
scoped reference material; mandatory provenance banners, `REF-D<n>` IDs with a complete
collision mapping/erratum (earlier bare donor refs such as D119/D114 are donor IDs), a tracked
clean-clone provenance manifest independent of `.refinfo`, and historical-plan archive status
remain owed with explicit doc/gate approval. D244 layered standards/interoperability profiles
and D250 audience-separated user docs are recorded as owed; nothing in this directory is a
local ruling or a conformance claim (D238/D244).

## Translation provenance

- Source: `.refinfo/AUDESYS/docs/reference/*.md` (48 files, 40,275 lines).
- Brand words `AUDESYS` / `Weftik` are rendered as `OpenDIADS` throughout.
- Structure, tables, numbers, versions, URLs and identifiers are preserved verbatim; no
  section was added, dropped, or summarized.
- The donor tree holds two near-identical copies (`weftik` and `AUDESYS`) that differ only
  in brand word; only the `AUDESYS` copy is translated, once.
- Decision ids `D92`/`D94`/`D99` and cross-references `§3.x`/`§6.x` inside the translated
  files are the donor's decision numbers, quoted for provenance — they are not OpenDIADS
  decisions.
- **D1-D22 id collision**: the donor corpus (and the ported `docs/modules/` translations)
  cites its own decision ids in the same D1-D22 range as this repo's ledger
  (`.agents/memorys/decisions.md`), with different rulings per number (e.g. donor `D16` =
  industrial QoS vs local `D16` = dependency-license gate; donor `D22` = ST Compiler vs
  local `D22` = event-queue ordering). The ONLY source of truth for local rulings is
  `.agents/memorys/decisions.md` — a bare `D{n}` inside `docs/reference/**` or
  `docs/modules/**` translated prose is donor provenance, never a local ruling.

## Corpus (48 translated files)

| File | Source lines |
|---|---|
| [`4diac`](4diac.md) | 806 |
| [`beckhoff`](beckhoff.md) | 802 |
| [`beremiz`](beremiz.md) | 813 |
| [`canfestival`](canfestival.md) | 890 |
| [`canopennode`](canopennode.md) | 877 |
| [`codesys`](codesys.md) | 858 |
| [`dora-rs`](dora-rs.md) | 1036 |
| [`emerson-deltav`](emerson-deltav.md) | 889 |
| [`fluidnc`](fluidnc.md) | 815 |
| [`forklift-plc`](forklift-plc.md) | 808 |
| [`fuxa`](fuxa.md) | 800 |
| [`glsp`](glsp.md) | 771 |
| [`grbl`](grbl.md) | 1207 |
| [`grblhal`](grblhal.md) | 803 |
| [`hollysys`](hollysys.md) | 801 |
| [`honeywell-experion`](honeywell-experion.md) | 842 |
| [`igh-ethercat`](igh-ethercat.md) | 921 |
| [`ignition`](ignition.md) | 802 |
| [`instrument-protocols`](instrument-protocols.md) | 1022 |
| [`intouch`](intouch.md) | 1534 |
| [`kingview`](kingview.md) | 800 |
| [`klipper`](klipper.md) | 1352 |
| [`labview`](labview.md) | 1114 |
| [`ld-editor-ui-spec`](ld-editor-ui-spec.md) | 538 |
| [`linuxcnc-stm32`](linuxcnc-stm32.md) | 870 |
| [`linuxcnc`](linuxcnc.md) | 989 |
| [`machinekit`](machinekit.md) | 1056 |
| [`marlin`](marlin.md) | 915 |
| [`neuron-smart-engineer`](neuron-smart-engineer.md) | 216 |
| [`opc-ua`](opc-ua.md) | 803 |
| [`openplc`](openplc.md) | 888 |
| [`pico-ppmc`](pico-ppmc.md) | 804 |
| [`qitech-control`](qitech-control.md) | 801 |
| [`qtouch`](qtouch.md) | 849 |
| [`reprapfirmware`](reprapfirmware.md) | 875 |
| [`rmc`](rmc.md) | 871 |
| [`ros`](ros.md) | 881 |
| [`rusty`](rusty.md) | 800 |
| [`siemens`](siemens.md) | 802 |
| [`simplefoc`](simplefoc.md) | 884 |
| [`smoothieware`](smoothieware.md) | 1255 |
| [`soes`](soes.md) | 803 |
| [`supcon`](supcon.md) | 811 |
| [`theia-architecture`](theia-architecture.md) | 441 |
| [`theia-projects`](theia-projects.md) | 104 |
| [`theia`](theia.md) | 310 |
| [`trust-platform`](trust-platform.md) | 800 |
| [`vscode`](vscode.md) | 594 |

## Source analysis (12 files)

Read directly from the source trees under `.refinfo/`, not translated. Each records what
the code is, its architecture, what we may take, and the **licence boundary**.

| File | Source repo | Language, size | Licence | Role |
|---|---|---|---|---|
| [`qpc`](qpc.md) | `.refinfo/qpc` | C (C11), 6,697 LOC | **GPL + commercial** | Real-time event framework (RTEF), Active Object model |
| [`unity`](unity.md) | `.refinfo/Unity` | C, 6,697 LOC | **MIT** | Unit testing framework |
| [`openplc-runtime`](openplc-runtime.md) | `.refinfo/openplc-runtime` | C/C++ + Python, 42k LOC | **GPL-3.0-only (cited SPDX) + commercial** | Soft-PLC runtime (IEC 61131-3) |
| [`openplc-editor`](openplc-editor.md) | `.refinfo/openplc-editor` | TypeScript/TSX, 174k LOC | **GPL-3.0-only** | OpenPLC editor (React + Electron IDE) |
| [`ulog`](ulog.md) | web (PX4 dev docs) | C++ writer, format spec | **BSD (PX4)** | PX4 flight-log format: self-describing, appendable, dropout-honest |
| [`rtedbg`](rtedbg.md) | web (GitHub + articles) | C89 target lib + Win host tools | **MIT (RTEdbg)** | Host-side printf: raw records + format ID, decode on PC |
| [`trice`](trice.md) | web (GitHub + docs) | C macros + Go host CLI | **MIT (trice)** | ID-encoded printf replacement; cumulative ID table |
| [`mcap`](mcap.md) | web (mcap.dev spec) | container spec, Rust/C++/Py impls | **MIT (mcap)** | Indexed, chunk-compressed robotics log container |
| [`blackbox`](blackbox.md) | web (betaflight docs) | C (betaflight) | **GPLv3 (betaflight)** | Delta-encoded flight logger: intra/inter/slow/event frames |
| [`renode`](renode.md) | web (renode docs, antmicro, DeepWiki) | C# core + Python models | **MIT (Renode)** | Full-system simulator: platforms-as-text, Python peripherals, multi-node |
| [`sylixos`](sylixos.md) | web (vendor archive `sylixos-base-v183.zip`, 57 MB) | C, 295 kernel `.c`, ~159k LOC | **commercial + open source, terms not read** | Production RTOS: priority banding, two-level ready bitmap, SMP IPIs, partitioned OS sold separately |
| [`vxworks`](vxworks.md) | web (windriver.com product pages) | **closed source, none read** | **commercial** | Certification practice: per-program evidence, partitioning as a separate product, multi-core interference as the obstacle |

### Licence boundary (CRITICAL)

Among the four `.refinfo` source trees (`qpc`, `unity`, `openplc-runtime`, `openplc-editor`),
three are **GPL-family**, which is **incompatible** with this project's Apache-2.0:

- We may **read** them to learn architecture.
- We may **not** copy any line of their code into OpenDIADS.
- Any resemblance must be re-derived from the idea, in our own language, under Apache-2.0.

Only **Unity (MIT)** is code-compatible, and even there the value is the shape, not the
lines. The remaining rows are web docs/specs/source notes; no third-party code is copied.

## Evidence and research notes (1 file)

| File | Sources | Type | Licence | Role |
|---|---|---|---|---|
| [`plc-runtime-scheduling`](plc-runtime-scheduling.md) | official vendor docs (CODESYS, Beckhoff TwinCAT) + `.refinfo/openplc-runtime`, `.refinfo/qpc` | web docs + C/C++ source read-only | vendor docs quoted; OpenPLC cited file SPDX `GPL-3.0-only`; QP/C GPL/commercial (read-only) | Caliber-tagged scheduling research (2026-12-17): task/thread/core/blocking/native-block behavior; derived/class-level claims, withdrawn and unverified boundaries |

## Research notes

The donor `docs/research/` tree (2 files, 978 lines: `t2a8-xyflow-fallback-report.md`,
`theia-workshop-notes.md`) is **not** translated. Both are records of a Studio/IDE
investigation that decision D119 froze; they describe a UI path this project does not
take. Translate them only if the Studio lane is ever reopened.

## Upstream changes

Nothing here is upstream-synced. If a donor file gains material later, re-translate that
file rather than editing the English copy by hand — a hand edit would silently diverge
from the source and there is no gate comparing them.