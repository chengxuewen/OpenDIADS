# Platform Constraints

> On demand. Cross-platform and target-matrix notes for the runtime family.

## Build matrix (from the whitepaper)

- Class A (full runtime): Linux, macOS, Windows, Android, iOS, OpenHarmony standard, high-end MCU.
- Class B (minimal runtime): FreeRTOS, OpenHarmony LiteOS-M, low-end STM32.
- Class C (firmware generation): 8051, AVR, bare-metal low-end -- compiler emits C, no VM.

## Platform-specific limits

- iOS: dynamic code loading prohibited; hot-swap unavailable.
- Android: NDK supports C; watch the ART name collision.
- Windows: Win32 adaptation; watch the WinRT name collision.
- OpenHarmony: two kernels (LiteOS-M class B, standard class A) -> two adaptation layers.

## This repo

The main repo is host-side (Rust toolchain). The C89 runtime core (`OpenDIADS-RTE`) owns the C
adaptation layers (POSIX / Win32 / FreeRTOS / LiteOS-M / bare metal / Android NDK / iOS).