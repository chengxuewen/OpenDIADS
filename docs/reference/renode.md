# Renode — Source Research Notes

> Status: source-research, English. Analysis of a third-party framework, not a translation
> and not a product claim. Peer to the other `docs/reference/` profiles; evidence
> caliber: web-retrieved this session (renode.readthedocs.io, antmicro.com, DeepWiki,
> snapcraft/JEP-0010), first-hand doc text.

**System**: Renode (Antmicro). **Language**: C# core + Python/C# peripheral models.
**Role**: open-source full-system simulation framework for complex embedded systems —
the community-standard answer for CI hardware-free testing.

## 1. What it is

A whole-system simulator: CPU cores, buses, peripherals, sensors, and multi-node network
topologies — unmodified firmware (bare-metal, RTOS, or full Linux) runs on virtual
hardware. Deterministic execution, scriptable, CI-integrated. Unlike an instruction-set
simulator, it models the *platform*, not just the core.

## 2. Architecture

```
Renode process
  ├── Machine (sysbus)                the platform instance
  │     ├── CPU(s)                    TCG-style translated execution
  │     ├── peripherals               C# models (built-in library) or
  │     │                             Python/C# custom models
  │     └── analyzers / sensors       traffic + fault injection
  ├── Monitor (CLI/GUI)               commands + scripting
  └── RobotFramework / Python API      programmatic control
```

- **Custom platforms are added by writing `.repl` files** and, if needed, implementing
  peripheral models in C# or **Python via the peripheral scripting interface**.
- Multi-node: several machines in one process, networked — buses/topologies visible.

## 3. What it runs (verified this session)

| Tier | Verified examples |
|---|---|
| Architectures | x86/x86_64, RISC-V, ARM Cortex-A + Cortex-M, SPARC, POWER, Xtensa, MSP430X; KVM acceleration on x86-64/ARM64 hosts (x86-kvm.repl) |
| Bare-metal/RTOS | FreeRTOS, Zephyr, ThreadX — Cortex-M families (STM32/Nordic/NXP...) |
| Full Linux | bootloader -> kernel -> userspace (cortex-a78, rzg2l, zynqmp .resc instances); `renode-linux-runner-action` for CI |
| Peripherals library | UART/SPI/I2C/CAN/Ethernet(MAC+PHY)/USB; Nordic radio/timers, NXP LPC CAN/CTimer/USART, NPCX, OB1203A sensor; ADC/DAC/PWM; accelerometers etc. with fault injection |
| Custom peripherals | Python or C# classes + `.repl` registration (official peripheral-modeling guide) |

## 4. Install / use / GUI-or-CLI

- Install, no compilation: apt repo, snap, **portable tarball** (root-free — CI's pick),
  docker image; macOS DMG; Windows installer/portable. GitHub releases carry all forms.
- GUI: default `renode` opens the graphical monitor (serial, network analyzer, logic view).
- CLI: `renode --console` / `--disable-gui`; **`.resc` scripts** machine-setup macros
  (Load platform -> load firmware -> start); **Python / Robot Framework integration**
  for programmatic control (the CI path).

## 5. How a platform is defined and simulated

**The three artifacts (verified examples this session):**

```text
.repl  platform description  -> WHAT the hardware is (text, no code)
.resc  scenario script       -> HOW to boot it (a `reset` macro assembling the machine)
.py/.cs custom peripheral    -> HOW a custom device behaves (Python or C# class)
```

`.repl` fragment (all peripherals on one `sysbus`, from the official docs):

```text
uart0: UART.MiV_CoreUART @ sysbus 0x80000000
```

Read: name `uart0`, model `UART.MiV_CoreUART` (C# class from the built-in library),
attached to the sysbus at address 0x80000000. A platform = CPU line + a list of such
rows + `using` includes of other .repl fragments (`include @platforms/cpus/nrf52840.repl`).

Scenario `.resc` (the machine-assembly macro, verified instances: zynqmp_linux.resc,
rzg2l_linux.resc — bootloader -> kernel -> userspace):

```text
machine LoadPlatformDescription @platforms/cpus/cortex-a78.repl
sysbus LoadELF @firmware.elf
start
```

**Custom hardware/peripherals/resources (the mechanism):**

| What you customize | How |
|---|---|
| A new board/SoC | write a `.repl` — pick CPU, list peripherals at addresses; no code |
| A new peripheral device | **Python class** (peripheral scripting interface) or C#; base classes `Basic{Byte,Word,DoubleWord}Peripheral` give register plumbing; `.repl` registers it (`myperiph: MyLib.MyPeripheral @ sysbus 0x40000000`) |
| A missing inner model | the Python class stubs registers with hooks (`read`/`write` callbacks) — green-light simulation of only the interfaces you need |
| Sensors/plant physics | analytical models (built-in sensor library: accelerometers/gyros/environmental; or custom Python) — **hardware-model and analytical-model mixing is native** |
| Memory/resources | sysbus mappings in `.repl` (RAM/ROM regions, sizes) |
| Execution speed | KVM platforms (x86-64/ARM64 hosts) for near-native; else full-model pace |
| Multi-device topologies | several machines in one process, networked — multi-PLC / bus topologies |

**The principle underneath**: hardware-as-text (`.repl`) + behavior-as-script (Python/C#
models) + assembly-as-macro (`.resc`) — the *definition* and the *simulation engine* are
fully decoupled. Defining a custom PLC never touches Renode's source; you write three
text artifacts and the engine runs them. This is exactly the split our platform.yaml
(backlog L) mirrors: one definition, consumed by both the native persona (resource
limits) and the Renode backend (.repl/.resc generation).

## 6. The design decisions worth stealing

| Decision | Shape | Why it matters to us |
|---|---|---|
| Platform as text (`.repl`) | declare CPU + peripherals on the sysbus | the custom-PLC definition face: platform.yaml (backlog L) generates .repl — one definition, native + Renode consume |
| Custom peripherals in Python | scripting interface for models | process models (D39 tier 3) can be Python peripheral models — no Rust lock-in |
| Scriptable machine setup (`.resc`) | `reset` macro encapsulates assembly | CI reproducibility: one script boots the machine — the R-5 goldens' CI harness |
| Determinism | recorded execution, replay | matches our replay-persona discipline (D36 replay disables breakpoints) |
| Multi-node networking | several machines, one process | 61499 distributed personas — multi-PLC topologies in one sandbox |
| RobotFramework control | test-driven simulation | CI integration shape for `opendiads-sim`'s Renode backend |
| KVM acceleration | x86-64/ARM64 hosts | the Linux steel-tier sim runs near-native speed |

## 7. What it does NOT solve

- It does not execute our bytecode — the C89 VM does. Renode's tier-2 role is running the
  *shim builds* (ports/<plat> firmware with the C89 core inside) — it validates the
  steel persona, not the bytecode semantics (goldens do that).
- Rate-accuracy depends on model quality; `time-source`/`SetTimeSource` tuning per model
  (performance tier of platform.yaml maps here).

## 8. Relevance to OpenDIADS

D39's tier-2 backend. The integration surface for `opendiads-sim`: spawn
`renode --console`, feed generated `.resc`/`.repl` (from platform.yaml, backlog L),
drive via RobotFramework/Python API, and run R-5 cross-target goldens in CI without
hardware. Custom-PLC peripherals = Python peripheral models (the V5 binding layer's
Renode face); process models = tier-3's signal-level math, optionally Python in-Renode.
