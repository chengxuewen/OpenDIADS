# ports/arm-cm/none/gnu

The bare-metal port skeleton: architecture, kernel, compiler (D75).

A port is as deep as the number of things nothing else decides for it. Nothing stands behind a
bare-metal port, so all three levels are named. An OS-backed port (`freertos`, `linux`, `win32`,
`macos`) is one level, because the OS has already decided the architecture and the compiler.
