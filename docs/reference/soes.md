# SOES — Simple Open EtherCAT Slave

> **Open-source EtherCAT slave protocol stack — STM32 + LAN9252 embedded slave implementation**
> Maintainer: Arthur Ketels (open-sourced on GitHub, first released 2012)
> Current version: SOES v1.4.0 (updated 2024)
> License: GPL v2 plus commercial license
> Website: https://github.com/OpenEtherCATsociety/SOES

---

## 1. Product Profile

### 1.1 Project Origin and History

SOES (Simple Open EtherCAT Slave) is an open-source EtherCAT slave protocol stack implementation aimed at microcontrollers. Released by Arthur Ketels in 2012 and redesigned from the experience of using Beckhoff's official SLAVE protocol stack code, its goal is to provide a lightweight, portable EtherCAT slave solution that can run on embedded MCUs such as the STM32.

EtherCAT (Ethernet for Control Automation Technology) was introduced by Beckhoff in 2003; it is an industrial Ethernet fieldbus protocol known for high real-time performance, low jitter and flexible topology. EtherCAT's core innovation is the "processing on the fly" mechanism -- as a data frame passes, each slave device reads and inserts its own data at hardware level (ESC — EtherCAT Slave Controller), with latency of only nanoseconds.

The background of the SOES project's birth:
1. **Beckhoff SSC closed-source barrier**: the Slave Stack Code (SSC) tool officially provided by Beckhoff does generate slave code for free, but the code is not fully open source and commercial use requires a license
2. **Embedded EtherCAT demand surge**: in the early 2010s demand for low-cost EtherCAT slaves in industrial automation grew rapidly, and the spread of high-performance ARM MCUs such as the STM32 made a software slave implementation possible
3. **Open-source industrial communication wave**: echoing IgH EtherCAT Master (open source since 2005), the open-source community needed a complete open-source slave solution

SOES's main evolution milestones:

| Year | Version | Milestone |
|------|---------|-----------|
| 2012 | v0.1 | Initial release, supports STM32F10x + LAN9252, basic EtherCAT state machine |
| 2013 | v0.3 | Added CoE (CANopen over EtherCAT) SDO/PDO support |
| 2014 | v0.5 | FoE (File over EtherCAT) support, cross-platform architecture refactor |
| 2016 | v1.0 | First stable release, introduced DC (Distributed Clocks) support |
| 2018 | v1.1 | Added STM32F4/F7 support, refactored the ESC access abstraction layer |
| 2020 | v1.2 | Multiple ESC chip support (LAN9252/LAN9254/ASAP2), improved mailbox protocol support |
| 2022 | v1.3 | Added FreeRTOS integration example, experimental EoE (Ethernet over EtherCAT) support |
| 2024 | v1.4 | Added STM32H7 support, improved DC synchronization performance, CMake build system migration |

### 1.2 Technical Positioning

SOES's technical positioning is an **embedded slave protocol stack**; the comparison with other solutions in the same field is as follows:

| Comparison dimension | SOES | Beckhoff SSC | acontis EC-Slave | IgH EtherCAT Master |
|----------|------|-------------|------------------|---------------------|
| Role | Slave | Slave | Slave | Master |
| Open source | Yes (GPL v2) | No (free but restricted) | No (commercial) | Yes (GPL v2) |
| MCU requirement | Low (STM32F1 is enough) | Low | Medium | PC-class required |
| ESC chip | LAN9252/LAN9254 | Any (user-selected ESC) | Any | Any |
| CoE | Full support | Full support | Full support | Full support |
| DC | Basic support | Full support | Full support | Full support |
| Commercial license | Contact the author | Beckhoff license required | Commercial | Contact the author |
| Documentation | Limited (community wiki) | Complete | Complete | Complete |
| Community activity | Medium (GitHub issues) | Limited | N/A | High (mailing list) |
| Real-time performance | Hardware dependent (depends on MCU response) | Hardware dependent | Hardware dependent | Depends on kernel scheduling |

### 1.3 Core Use Cases

Typical application scenarios of SOES include:

1. **Remote I/O slave**: distributed I/O modules built on STM32 + LAN9252, communicating with the master over the EtherCAT bus
2. **Servo drive slave**: in motion control, SOES can support servo drive development via the CiA 402 drive profile (implemented through CoE)
3. **Sensor/actuator interface**: connect conventional sensors/actuators to the EtherCAT network through the SOES protocol stack
4. **Valve island/pneumatic control**: in industrial pneumatic control, achieve EtherCAT slave adaptation through SOES
5. **Protocol conversion gateway**: bridge conventional fieldbuses such as Modbus RTU/TCP and CANopen to EtherCAT through SOES

### 1.4 Relationship Positioning with OpenDIADS

SOES's reference value for the OpenDIADS HAL is mainly reflected at three levels:
- **EtherCAT slave protocol stack implementation architecture**: the HAL communication layer needs to understand the layered design of the slave-side protocol stack
- **ESC chip access and hardware abstraction**: SOES's ESC access abstraction layer is a miniature case of hardware abstraction design
- **CoE/PDO mapping mechanism**: the HAL's Signal/StreamChannel primitives can reference the configuration pattern of PDO mapping

---

## 2. Technical Characteristics

### 2.1 System Architecture

SOES's system architecture adopts a layered design, from top to bottom:

```
+------------------------------------------+
|            Application Layer             |
| App objects / CiA 402 drive / custom logic|
+------------------------------------------+
|            Object Dictionary             |
| Main index (0x1000-0xFFFF) + CoE objects |
+------------------------------------------+
|  EtherCAT slave stack core (ESC Stack)   |
|State machine . CoE . FoE . PDO . Mailbox|
+------------------------------------------+
|     ESC access abstraction (ESC HAL)     |
|   ecat_hal.c/h -- register-level access  |
+------------------------------------------+
| ESC hardware interface (SPI / uC direct) |
|  LAN9252 / LAN9254 / ASAP2 / embedded ESC|
+------------------------------------------+
|     MCU hardware layer (STM32F1/F4/F7/H7)|
|  SPI . GPIO . Timer . IRQ . DMA          |
+------------------------------------------+
```

Key layer responsibilities:

**ESC hardware interface layer**: SOES accesses ESC chip registers through SPI or direct access by the microcontroller. For external ESC chips such as LAN9252, SPI communication is used; for MCUs with an integrated ESC (such as Beckhoff ET1100 or certain dedicated SoCs), memory-mapped access is used directly. SOES's ESC access abstraction layer encapsulates these differences into a unified `ecat_hal` interface.

**ESC HAL (ecat_hal)**: this is SOES's most core abstraction layer, providing low-level operations such as ESC register read/write, interrupt handling and PDI (Process Data Interface) configuration. This layer isolates everything related to the MCU/ESC, making the upper protocol stack code completely hardware-independent.

**EtherCAT slave protocol stack core**: contains EtherCAT state machine management, Mailbox protocol handling (CoE/FoE/EoE) and process data communication (PDO mapping and management). The implementation of this layer follows the ETG (EtherCAT Technology Group) standard specifications.

**Object dictionary**: an object dictionary organized in CANopen style (CiA 301), managing all communication parameters and process data of the device. EtherCAT's CoE protocol operates directly on this object dictionary.

**Application layer**: user-defined application logic. In SOES, the user must implement application callback functions in `ecat_appl.c`, such as PDO mapping updates, state machine switch handling, SDO download/upload handling, etc.

### 2.2 EtherCAT State Machine

The runtime state switching of an EtherCAT slave is SOES's core mechanism. The slave state machine defines 4 main states and a number of transition states:

```
     +----------+
     |  Init    | -- initialization state
     +----+-----+
          |
     +----+-----+
     |Pre-Op    | -- pre-operational (configurable, no process data)
     +----+-----+
          |
     +----+-----+
     |Safe-Op   | -- safe-operational (inputs valid, no outputs)
     +----+-----+
          |
     +----+-----+
     |   Op     | -- operational (all inputs and outputs valid)
     +----------+
```

Every state switch has a set of protocol-level check rules:

| State switch | Check condition | SOES implementation function |
|----------|----------|-------------|
| Init -> Pre-Op | Mailbox channel ready, SyncManager configuration complete | `ecat_state_init_to_preop()` |
| Pre-Op -> Safe-Op | PDO mapping configuration complete, input/output length check | `ecat_state_preop_to_safeop()` |
| Safe-Op -> Op | Output data preparation ready, DC synchronization configuration complete | `ecat_state_safeop_to_op()` |
| Any -> Init | Stop all communication, clear configuration | `ecat_state_to_init()` |

State switching in SOES is triggered by the `AL Control` register command issued by the master. The master writes to the slave's 0x0120 ESC register; SOES's state machine engine parses the command and performs the state switch. If the switch fails, the slave reports an error code in the `AL Status` register (0x0130).

The key files of SOES's state machine implementation:
- `esc_coe.c` — CoE protocol handling (the main SDO transfer handling in the state machine)
- `esc_foe.c` — FoE protocol handling
- `esc_mbx.c` — Mailbox protocol layer (the basis of all mailbox protocols)
- `ecat_appl.c` — Application callbacks (state switch notification, PDO update, etc.)

### 2.3 CoE — CANopen over EtherCAT

CoE (CANopen over EtherCAT) is SOES's most core mailbox protocol, introducing the CANopen (CiA 301) object dictionary mechanism into EtherCAT. CoE reuses CANopen's SDO and PDO communication model on top of EtherCAT.

**SDO (Service Data Object)**: a configuration channel used to access any entry of the slave object dictionary. It uses a client-server model: the master initiates a request and the slave responds. SOES's CoE implementation supports:
- **Upload SDO**: the master reads an object dictionary entry -> the slave returns the data
- **Download SDO**: the master writes an object dictionary entry -> the slave acknowledges
- **Segmented transfer**: automatically used when the data exceeds 4 bytes (the standard single-frame SDO payload)
- **SDO information**: the master queries metadata such as the object's sub-index count and maximum sub-index
- **SDO complete**: the master completes access in a single frame (combine read/write)

The CoE implementation entry in SOES is in `esc_coe.c`; the main functions include:

| Function | Functionality | Trigger timing |
|------|------|----------|
| `COE_MailboxHandler()` | CoE mailbox message handling main loop | Called on every protocol stack poll |
| `COE_SDO_Upload()` | Handles SDO upload requests | The master issues an Upload request |
| `COE_SDO_Download()` | Handles SDO download requests | The master issues a Download request |
| `COE_SDO_Segment()` | Handles segmented SDO transfer | Called automatically for large data transfers |
| `COE_SDO_Abort()` | Sends an SDO abort transfer response | Called when a request fails |

**PDO (Process Data Object)**: the real-time data channel used for periodic exchange of process data. PDO is divided into RxPDO (master to slave) and TxPDO (slave to master). SOES's PDO management includes:

- **PDO mapping**: maps entries of the object dictionary into process data frames. The mapping is configured in the Pre-Op state and activated in the Safe-Op state
- **Fixed PDO mapping**: the mapping relations are fixed at pre-compile time, suitable for slaves with a fixed configuration
- **Variable PDO mapping**: the mapping relations are modified at runtime through SDO, requiring master support for CoE mapping configuration

PDO mapping in SOES is implemented in the PDO allocation functions of `esc_coe.c`. The slave description file (ESI — EtherCAT Slave Information) defines the default PDO mapping configuration; SOES initializes the object dictionary from the ESI at runtime.

### 2.4 FoE — File over EtherCAT

FoE (File over EtherCAT) provides the ability to transfer files over the EtherCAT network. SOES's FoE implementation supports firmware upgrade (the most common FoE use) and configuration file transfer.

The working flow of the FoE protocol:
1. **Open request (Read/Write)**: the master specifies the file name and the operation mode (read/write)
2. **Data transfer**: consecutive data packets (each containing an offset and a data segment)
3. **Acknowledge/error**: the last data packet is followed by an ACK or an error code

FoE in SOES is implemented in `esc_foe.c`; the main API includes:
- `FOE_Read() / FOE_Write()` — entry points for file read/write operations
- `FOE_ReadData() / FOE_WriteData()` — low-level data packet handling

Key design points of SOES's FoE implementation:
- **Firmware upgrade safety mechanism**: during firmware writes, SOES checks the file checksum to ensure firmware integrity
- **Error recovery**: supports retry after a transfer interruption
- **Flash write optimization**: sector erase and write strategy optimized for the write characteristics of STM32 Flash

### 2.5 DC — Distributed Clocks

EtherCAT's distributed clock (DC, Distributed Clocks) mechanism is the core technology for precise time synchronization between slaves. SOES has supported DC since v1.0, providing basic but usable synchronization capability.

Core DC concepts:

| Concept | Description | SOES implementation level |
|------|------|-------------|
| **Reference clock** | the clock of the first slave in the network that supports DC serves as the time base | Full support (a slave can serve as reference clock) |
| **System Time offset** | computation of each slave's time offset relative to the reference clock | Basic support |
| **Drift Compensation** | compensates the local clock frequency error based on offset variation | Basic support |
| **SYNC signal generation** | generates periodic SYNC interrupts from DC time for application use | Full support (requires ESC hardware support) |
| **Output Latch** | output time of synchronized output data | Depends on the ESC chip |

SOES's DC implementation works through the following mechanisms:

1. **Time offset acquisition**: in the Init and Pre-Op states, SOES obtains the time offset value computed by the master through ESC registers
2. **Local clock adjustment**: SOES calls `ecat_set_dc_time()` to adjust the local system time
3. **SYNC interrupt handling**: SOES registers a SYNC interrupt callback, triggering periodic application-layer processing at the specified time point

The key DC implementation code in SOES is in `ecat_appl.c`; the user needs to implement:
- `APPL_Sync() — DC sync interrupt callback (SYNC0/SYNC1 interrupt handling)
- `APPL_Sync0() / APPL_Sync1() — specific SYNC signal callbacks

DC accuracy depends on two factors:
- **ESC chip hardware capability**: the DC unit accuracy of LAN9252 is around +/-20ns
- **MCU interrupt response time**: STM32 interrupt latency is typically between +/-100ns and +/-500ns (depending on MCU frequency and interrupt nesting depth)
- **Software processing jitter**: SOES protocol stack processing time is generally 1-5us

### 2.6 ESC Register Interface

SOES's management of ESC registers is the core of its lower layer. The key register areas are:

| Address range | Register name | SOES operation function | Description |
|----------|-----------|-------------|------|
| 0x0000-0x001F | AL Control / AL Status | `readALEvent()` / `writeALControl()` | Slave state machine control |
| 0x0100-0x010F | ESC configuration | `ecat_config()` | ESC hardware configuration (PDI, interrupts, etc.) |
| 0x0110-0x011F | AL Event Request | `readALEvent()` | Master event requests |
| 0x0120-0x012F | AL Control | `writeALControl()` | State machine switch commands |
| 0x0130-0x013F | AL Status | `readALStatus()` / `writeALStatusCode()` | State machine state/error codes |
| 0x0200-0x02FF | SyncManager channel configuration | `ecat_SM_*()` | Mailbox/PDO channel attributes |
| 0x0400-0x04FF | FMMU configuration | `ecat_FMMU_*()` | Logical address mapping configuration |
| 0x0900-0x09FF | DC registers | `ecat_DC_*()` | Distributed clock related registers |
| 0x0F00-0x0FFF | User-specific registers | `ecat_user_*()` | Vendor-defined functions |
| 0x1000-0xFFFF | Process data RAM | `ecat_PD_*()` | PDO input/output data buffers |

SOES's access to ESC registers is implemented through macro definitions located in `esc_hw.h`:

```c
// typical register access macros
#define ESC_read_reg(addr)      HAL_SPI_ReadReg(addr)
#define ESC_write_reg(addr,val) HAL_SPI_WriteReg(addr, val)
#define ESC_read_mem(addr,buf,len)  HAL_SPI_ReadMem(addr, buf, len)
#define ESC_write_mem(addr,buf,len) HAL_SPI_WriteMem(addr, buf, len)
```

### 2.7 SyncManager and FMMU

SyncManager (SM) and FMMU (Fieldbus Memory Management Unit) are the two core hardware function modules of an EtherCAT slave:

**SyncManager (0x0200-0x02FF)**:
The SyncManager manages the data exchange channels between the ESC and the MCU. SOES configures up to 8 SM channels, each of which can be configured as:
- Mailbox receive (SM0) / send (SM1): aperiodic data transfer
- Process data output SM2 / input SM3: periodic PDO data

Key configuration parameters of the SyncManager:
| Parameter | Description | SOES default |
|------|------|-------------|
| Physical start address | start of the memory area managed by the SM | determined by configuration |
| Length | number of bytes in the memory area managed by the SM | determined by configuration |
| Control register | control bits such as transfer direction and interrupt enable | 0x24 (Mailbox) / 0x26 (PDO) |
| Status register | data availability state, watchdog state | - |
| Activation state | enable/disable the SM | determined by configuration |

**FMMU (0x0400-0x04FF)**:
FMMU maps EtherCAT logical process data addresses to the slave's physical memory addresses. SOES configures up to 4 FMMU channels:
- FMMU0: master write data (output data -> slave physical address)
- FMMU1: master read data (slave physical address -> master logical address)

Key FMMU parameters:
- Logical start address: the logical address range within the EtherCAT frame
- Physical start address: the ESC memory address mapped to
- Length: length of the mapped area
- Bit offset: support for bit addressing (0-7)

---

## 3. Functionality Overview

### 3.1 Core Function Matrix

| Function module | Support level | Version requirement | Description |
|----------|---------|----------|------|
| EtherCAT state machine management | Complete | v0.1+ | Init/Pre-Op/Safe-Op/Op complete switching flow |
| CoE SDO protocol | Complete | v0.3+ | Upload/download/segment/information/abort |
| CoE PDO mapping | Complete | v0.3+ | Fixed + variable mapping, synchronous PDO |
| FoE | Complete | v0.5+ | Firmware upgrade, file read/write |
| EoE | Experimental | v1.3+ | Ethernet over EtherCAT (still under development) |
| VoE | Not supported | - | Vendor-specific over EtherCAT |
| DC (distributed clock) | Basic | v1.0+ | Basic synchronization, limited advanced features |
| CANopen drive profile (CiA 402) | Reference implementation | - | Community-provided example, not SOES core |
| Multiple ESC chip support | Complete | v1.2+ | LAN9252/LAN9254/ASAP2 |
| RTOS integration | Supported | v1.3+ | FreeRTOS example |
| Watchdog | Complete | v0.1+ | SM watchdog + PDI watchdog |
| ESI generation | External tool required | - | Beckhoff SSC Tool or manual editing |

### 3.2 SOES Protocol Stack API Overview

SOES's core API is grouped by function as follows:

**Protocol stack initialization and main loop:**
```c
// initialization and startup
void ecat_init(void);                // initialize the protocol stack
void ecat_config(void);              // configure ESC registers
void ecat_set_default_config();      // set the default configuration

// main polling loop (called in the MCU main loop or an RTOS task)
void ecat_poll(void);                // protocol stack polling
unsigned short ecat_state(void);     // get the current state
```

**Mailbox protocol handling (called automatically by ecat_poll):**
```c
// CoE handling functions (called automatically from ecat_poll)
int COE_MailboxHandler(unsigned short *state);
int COE_SDO_Upload(unsigned short *state);
int COE_SDO_Download(unsigned short *state);
int COE_SDO_Segment(unsigned short *state, unsigned short *error);
int COE_SDO_Abort(void);

// FoE handling
int FOE_MailboxHandler(unsigned short *state);
```

**Application callbacks (implemented by the user in ecat_appl.c):**
```c
// state machine switch callbacks
void APPL_StartMailboxHandler(void);   // entering Pre-Op
void APPL_StopMailboxHandler(void);    // leaving Pre-Op
void APPL_StartInputHandler(void);     // entering Safe-Op
void APPL_StopInputHandler(void);      // leaving Safe-Op
void APPL_StartOutputHandler(void);    // entering Op
void APPL_StopOutputHandler(void);     // leaving Op

// process data callbacks
void APPL_PdoMapping(void);            // PDO mapping update
void APPL_InputUpdate(void);           // input data update (sent to the master)
void APPL_OutputUpdate(void);          // output data update (received from the master)

// DC sync callbacks
void APPL_Sync(void);                  // generic sync interrupt
void APPL_Sync0(void);                 // SYNC0 interrupt
void APPL_Sync1(void);                 // SYNC1 interrupt
```

### 3.3 Object Dictionary Structure

SOES's object dictionary follows the CiA 301 standard and is organized as a hierarchical index:

| Index range | Category | Key entries | SOES implementation |
|----------|------|----------|-----------|
| 0x1000-0x1FFF | Device information | 0x1000 device type, 0x1018 device identity | Implemented in `esc_coe.c` |
| 0x6000-0x6FFF | Input data | digital/analog inputs defined by the application | Implemented by the user in `ecat_appl.c` |
| 0x7000-0x7FFF | Output data | digital/analog outputs defined by the application | Implemented by the user in `ecat_appl.c` |
| 0x8000-0x8FFF | Configuration parameters | vendor-defined configuration parameters | Implemented by the user in `ecat_appl.c` |
| 0xF000-0xFFFF | Device-specific | device-specific information defined in the ESI | Generated by SSC/ESI |

Example of an SOES object dictionary definition:
```c
// object dictionary entry structure
typedef struct {
    unsigned short   index;       // index
    unsigned char    subIndex;    // sub-index
    unsigned char    objAccess;   // access rights (RO/RW/WO)
    unsigned short   objType;     // object type (VAR/ARRAY/RECORD)
    unsigned char    objSize;     // data size
    void*            pVaru;      // data pointer
    unsigned int     objFlags;   // object flags
    unsigned short   maxSubIdx;  // maximum sub-index
    struct s_obj*    pSubObj;    // sub-object chain pointer
} t_object;
```

### 3.4 SSC Tool and ESI File

Beckhoff's SSC (Slave Stack Code) tool is the official slave code generation tool. Although SOES is an independent open-source implementation, SOES users usually still need the SSC tool to generate the ESI (EtherCAT Slave Information) file.

**SSC tool workflow**:
1. **Configure slave parameters**: configure SM channels, FMMU, PDO mapping, etc. in the SSC tool
2. **Generate ESI XML**: output an ESI file (.xml) describing the slave capabilities
3. **Generate slave code** (Beckhoff official flow): output a complete C code framework
4. **Integrate into SOES**: extract the ESI configuration and map it to SOES's object dictionary and PDO settings

**ESI file structure**:
```
<EtherCATInfo>
  <Vendor>
    <Name>device vendor name</Name>
    <Id>vendor ID (hex)</Id>
  </Vendor>
  <Descriptions>
    <Devices>
      <Device>
        <Type>device type</Type>
        <Name>device model name</Name>
        <Profile>
          <Dictionary>
            <RxPdo>RxPDO configuration</RxPdo>
            <TxPdo>TxPDO configuration</TxPdo>
            <Objects>object dictionary definitions</Objects>
          </Dictionary>
        </Profile>
      </Device>
    </Devices>
  </Descriptions>
</EtherCATInfo>
```

---

## 4. Current State and Ecosystem

### 4.1 Project Activity

SOES's community status on GitHub (as of mid-2026):
- **Stars**: ~800+ (the highest among open-source EtherCAT slave projects)
- **Forks**: ~400+
- **Main maintainer**: Arthur Ketels (core maintainer, bus factor = 1)
- **Contributors**: about 20 active contributors
- **Release frequency**: about one major version every 1-2 years
- **Issue response**: 1-2 weeks on average
- **Documentation**: GitHub Wiki provides basic documentation, the code carries Doxygen comments

Key observations on project activity:
- **Bus factor risk**: there is only one core maintainer, a common problem of all open-source EtherCAT projects (including IgH)
- **Community contribution pattern**: contributions are mainly bug fixes and MCU ports; changes to the core protocol stack are rare
- **Adoption by commercial companies**: several Chinese industrial automation companies (Inovance, Delta, etc.) evaluate or use SOES internally

### 4.2 Hardware Support Ecosystem

Hardware platforms officially supported by SOES:

| MCU platform | ESC chip | Support state | Example board |
|----------|---------|----------|----------|
| STM32F103 (Cortex-M3) | LAN9252 | Complete | Olimex STM32-E407 + LAN9252 ADD-ON |
| STM32F407 (Cortex-M4) | LAN9252 | Complete | In-house board |
| STM32F746 (Cortex-M7) | LAN9252 | Complete | STM32F746G-DISCO + LAN9252 |
| STM32H743 (Cortex-M7) | LAN9252 | Complete | STM32H743I-EVAL |
| STM32G4 series | LAN9252 | Complete | New platform optimized for motor control |
| NXP LPC43xx | LAN9252 | Community support | Port example |
| TI AM335x | PRU-ICSS | Community support | Additional configuration required |
| Microchip PIC32 | LAN9252 | Community support | Port example |
| Any MCU + SPI | LAN9252 / LAN9254 | Port by user | Requires implementing the ecat_hal interface |
| Any MCU + memory mapping | Integrated ESC (e.g. ET1100) | Port by user | Direct register access |

LAN9252 is currently the ESC chip most commonly used with SOES; its key characteristics:
- **Communication interface**: SPI (up to 20MHz) or 32-bit parallel interface
- **DC capability**: supports distributed clock, accuracy +/-20ns
- **FMMU**: 4 FMMU units
- **SyncManager**: 8 SM channels
- **Process data RAM**: 8 KB internal RAM
- **Voltage**: 3.3V, 5V tolerant
- **Package**: QFN-64 / QFN-56
- **Operating temperature**: -40 to +85 (industrial grade)
- **Price**: about $3-5 (1000 units)

### 4.3 Competitive Analysis with Other Slave Solutions

| Solution | SOES | Beckhoff SSC | acontis EC-Slave | Open-source stackless solution |
|------|------|-------------|------------------|-------------|
| License cost | Open source (GPL) / commercial | Free (restricted) | Commercial license (from several thousand USD) | None/community |
| ROM footprint | ~15-25 KB | ~20-35 KB | ~20-40 KB | N/A |
| RAM footprint | ~2-8 KB | ~4-16 KB | ~4-12 KB | N/A |
| Porting difficulty | Low (clear structure) | Medium (automatic code generation) | Low (complete abstraction layer) | Extremely high |
| Functional completeness | Medium (no advanced DC) | High (complete) | High (complete) | Depends on implementation |
| Certification support | Must be done by the user | ETG certification support | ETG certification support | N/A |
| Community support | GitHub Issues | Beckhoff Support | Commercial support | None |

### 4.4 Application Scenario Distribution

Distribution of typical SOES scenarios in practical applications:

| Application area | Share (estimate) | Typical configuration |
|----------|-------------|----------|
| Remote I/O modules | 35% | STM32F4 + LAN9252, 32DI/32DO |
| Servo drives | 25% | STM32F4/G4 + LAN9252, CiA 402 |
| Sensor interfaces | 15% | STM32F1, analog input PDO |
| Valve island control | 10% | STM32F4, multi-channel output PDO |
| Protocol gateways | 10% | STM32F7, dual-MCU architecture |
| Other | 5% | Customized industrial equipment |

---

## 5. Market Positioning

### 5.1 SOES's Place in the EtherCAT Slave Ecosystem

SOES's position in the EtherCAT slave ecosystem is a **low-cost embedded EtherCAT access solution**. It fills the following market gaps:

1. **Open-source alternative**: the only mature open-source EtherCAT slave protocol stack, breaking the commercial monopoly of Beckhoff SSC/acontis
2. **Low-cost integration**: using a general-purpose STM32 MCU plus a $3-5 LAN9252 ESC chip, the BOM cost is far below dedicated SoC solutions
3. **Fast prototyping**: suitable for early prototype validation by industrial automation startups and R&D teams
4. **Education and research**: universities and research institutions use SOES for EtherCAT protocol teaching and research

### 5.2 Cost Comparison with Traditional Slave Solutions

For a typical 16DI/16DO remote I/O module:

| Cost item | SOES + STM32F4 + LAN9252 | Beckhoff SSC + STM32 + LAN9252 | acontis + STM32 + LAN9252 |
|--------|-------------------------|-------------------------------|--------------------------|
| MCU (STM32F407) | $8 | $8 | $8 |
| ESC chip (LAN9252) | $4 | $4 | $4 |
| Software license | $0 (GPL) / $5-10k (one-time) | $0 | $5k-15k/year |
| Magnetics/connectors | $3 | $3 | $3 |
| Other BOM | $5 | $5 | $5 |
| **Total unit cost (10k units)** | **~$20** | **~$20** | **~$20+software fee** |

SOES's economic advantage lies in software cost -- no software license fee to Beckhoff or acontis, which makes it the most suitable solution for low-margin I/O module manufacturers.

### 5.3 Selection Advice versus Beckhoff SSC

| Decision factor | Choose SOES | Choose SSC |
|----------|----------|----------|
| Development team's EtherCAT experience | Has embedded development experience | Beginner (automatic code generation) |
| Product certification requirement | Can invest time in self-certification | Needs fast ETG certification |
| DC synchronization accuracy | Basic accuracy is enough (>1us) | High-accuracy synchronization (<100ns) |
| Business model | Open source preferred / GPL acceptable | Closed-source commercial product |
| Customization requirement | Highly customized | Standard implementation |
| Long-term maintenance capability | Team has embedded C capability | Does not want to maintain a protocol stack |

---

## 6. Product Highlights

### 6.1 Lightweight Design

The code size of the SOES protocol stack reflects its embedded-oriented design philosophy:
- **Core protocol stack**: about 8,000 lines of C code
- **CoE implementation**: about 3,000 lines
- **FoE implementation**: about 800 lines
- **ESC HAL abstraction**: about 500 lines
- **Application examples**: about 2,000 lines (STM32 + LAN9252 example)

Compared with the code framework generated by Beckhoff SSC (usually 20,000+ lines, including a large number of automatically generated configuration macros), SOES's code is more compact and more readable.

### 6.2 ESC Abstraction Layer Design

SOES's ESC hardware abstraction layer (ecat_hal) design is one of the best practices of embedded hardware abstraction:

```c
// ecat_hal.h -- core abstraction interface
typedef struct {
    uint16_t (*readReg)(uint16_t address);        // read a 16-bit register
    void     (*writeReg)(uint16_t address, uint16_t value); // write a 16-bit register
    void     (*readData)(uint16_t address, uint8_t* data, uint16_t len);  // bulk read
    void     (*writeData)(uint16_t address, const uint8_t* data, uint16_t len); // bulk write
    void     (*ackIRQ)(uint32_t irqMask);          // acknowledge interrupt
    uint32_t (*getIRQ)(void);                      // get interrupt status
    void     (*enableIRQ)(uint32_t irqMask);        // enable interrupt
    void     (*disableIRQ)(uint32_t irqMask);       // disable interrupt
} ESC_HAL_Interface;
```

This abstraction layer allows the same SOES protocol stack to run seamlessly on different MCU + ESC configurations -- only the implementation of `ecat_hal.c` needs to be replaced.

### 6.3 Minimal Resource Footprint

Key strategies by which SOES optimizes resource usage:

| Strategy | Effect | Implementation method |
|------|------|----------|
| Static object dictionary allocation | pre-compilation determines the maximum number of entries, no dynamic memory allocation | object dictionary array + precomputed size |
| No OS dependency | can run directly on bare metal, no RTOS overhead | main loop polling mode |
| Zero-copy PDO data path | PDO data mapped directly from ESC memory to the application | FMMU direct mapping + pointer passing |
| Mailbox buffer sharing | reuse the mailbox buffer to handle different protocols | buffer usage switched by the state machine |
| Compile-time configuration | trim unneeded features via macro switches | `#ifdef SOES_COE / SOES_FOE / SOES_EOE` |

Concrete resource footprint reference (STM32F407 + LAN9252, GCC -O2 compilation):
- **Code (FLASH)**: ~18 KB (including CoE + FoE + basic PDO management)
- **Data (RAM)**: ~4 KB (including 1 KB PDO buffer)
- **Stack**: ~512 bytes
- **Processing latency (single frame)**: ~2-5 us (SPI @ 20MHz)
- **Minimum PDO update cycle**: ~50-100 us (depending on MCU speed and PDO size)

### 6.4 ETG Standard Compatibility

Overview of SOES's ETG standard compatibility:

| ETG specification | Content | SOES compatibility |
|----------|------|-------------|
| ETG.1000 | EtherCAT protocol specification (basic frame structure) | Complete |
| ETG.1000.6 | Mailbox protocol | Complete |
| ETG.1000.6 (CoE) | CoE protocol | Complete |
| ETG.1000.6 (FoE) | FoE protocol | Complete |
| ETG.1000.6 (EoE) | EoE protocol | Experimental |
| ETG.1020 | Protocol extensions (DC, FMMU, etc.) | Basic |
| ETG.2000 | Device profile (CiA 402 drive) | Reference |
| ETG.2100 | I/O device profile | Customization required |

### 6.5 SSC Tool Integration Support

Integration workflow between SOES and the SSC tool:

```
Beckhoff SSC Tool
       |
       v
  generate ESI XML ----> master configuration (TwinCAT / IgH / SOEM)
       |
       v
  export object dictionary configuration ----> SOES object dictionary definition (manual mapping)
       |
       v
  generate hardware configuration recommendation ----> ecat_config.c / ESC register configuration
```

SOES does not directly use the C code generated by SSC; instead:
1. Extracts the object dictionary configuration from the ESI file generated by SSC
2. Manually transcribes the PDO mapping information into the SOES application configuration
3. Sets the ESC registers according to the SM/FMMU configuration in the ESI

---

## 7. Reference Value for OpenDIADS

### 7.1 SOES ESC HAL Abstraction Layer vs OpenDIADS HAL Architecture (5 stars)

SOES's ESC hardware abstraction layer (ecat_hal) and OpenDIADS's HAL are conceptually highly isomorphic -- both attempt to establish an abstraction boundary between the upper protocol stack and the lower hardware.

**Key lessons from SOES for the OpenDIADS HAL**:

1. **Micro HAL design**: SOES's `ESC_HAL_Interface` contains only 8 function pointers (readReg/writeReg/readData/writeData/ackIRQ/getIRQ/enableIRQ/disableIRQ), covering all requirements with the smallest interface. The OpenDIADS HAL should follow this "minimal essential interface" principle -- do not predict all future hardware, but define a set of minimal primitives and let the hardware adaptation layer supply the implementation.

2. **Zero abstraction overhead**: SOES's HAL functions are called indirectly through function pointers at compile time, but in performance-critical paths (PDO data access) direct register access macros are provided. The OpenDIADS HAL should follow the same performance principle: inline access paths for critical paths, abstract interfaces for configuration paths.

3. **Interrupt and polling dual mode**: SOES supports both interrupt-driven operation (ESC interrupts notify the protocol stack of events) and polling mode. The OpenDIADS HAL real-time communication threads should likewise support both modes: polling for deterministic cycles, interrupts for low-latency event response.

**OpenDIADS HAL design suggestion**:
```
// OpenDIADS HAL hardware abstraction interface (referencing the SOES structure)
trait HalTransport {
    // core primitives (similar to SOES ecat_hal)
    fn read_register(&self, addr: RegisterAddr) -> Result<u16>;
    fn write_register(&self, addr: RegisterAddr, val: u16) -> Result<()>;
    fn read_process_data(&self, buf: &mut [u8]) -> Result<usize>;
    fn write_process_data(&self, buf: &[u8]) -> Result<usize>;
    
    // interrupt management
    fn enable_interrupt(&self, mask: InterruptMask) -> Result<()>;
    fn handle_interrupt(&self) -> Result<InterruptEvent>;
    
    // clock synchronization (similar to DC)
    fn sync_time(&self, ref_time: ClockTime) -> Result<Duration>;
}
```

### 7.2 CoE Object Dictionary vs OpenDIADS HAL Type System (4 stars)

SOES's CoE object dictionary and the OpenDIADS HAL type system are strikingly similar in function:

| Function | SOES CoE object dictionary | OpenDIADS HAL type system |
|------|-------------------|---------------------|
| Type description | index/subIndex/objType | 14 base types + Array<T> |
| Access control | objAccess (RO/RW/WO) | HalQoS security_domain |
| Runtime access | SDO upload/download | RPC + Signal Read |
| Real-time data | PDO mapping | Signal + StreamChannel |
| Metadata | objSize/maxSubIdx | Schema self-description |

**Design patterns OpenDIADS can borrow**:
- **Indexed access**: EtherCAT's index-subindex object dictionary is a data organization pattern proven in practice. OpenDIADS's Signal naming (`component.interface.name`) can establish a mapping relation with the object dictionary's index structure
- **PDO mapping idea**: PDO mapping "binds" object dictionary entries to process data frames -- exactly the equivalent operation of binding a Signal to a StreamChannel in OpenDIADS. OpenDIADS can precompute at compile time the Signal offset within the StreamChannel, achieving zero runtime overhead

### 7.3 DC Distributed Clock vs OpenDIADS Real-Time Synchronization (4 stars)

EtherCAT's DC mechanism provides a mature reference model for OpenDIADS's real-time synchronization:

**Reference value of DC's three core contributions for OpenDIADS**:

1. **Reference clock election**: DC takes the first slave supporting DC as the reference clock, with other slaves and the master synchronizing to it. The OpenDIADS HAL RT thread group can elect a master clock node and have all RT threads start their cycles according to it.

2. **Drift compensation algorithm**: DC measures the rate of clock offset change (drift rate) and applies PI regulation to the local clock frequency. If OpenDIADS needs cross-device StreamChannel synchronization, the same PI drift compensation algorithm can be reused at the amw layer.

3. **SYNC signal chain**: DC's SYNC0/SYNC1 signals trigger synchronization events at hardware level. OpenDIADS's RT threads can use Linux `timerfd` or `clock_nanosleep` to implement a software-level equivalent of SYNC, and consider hardware-assisted synchronization in Phase 2.

**OpenDIADS real-time synchronization phased roadmap**:
- **Phase 1**: software synchronization, using `clock_nanosleep` + PREEMPT_RT, target jitter <100us
- **Phase 2**: network-level synchronization, referencing DC drift compensation, target jitter <10us
- **Phase 3**: hardware-assisted synchronization (e.g. 1588 PTP + dedicated hardware), target jitter <1us

### 7.4 SM/FMMU Configuration vs OpenDIADS StreamChannel Data Path (4 stars)

EtherCAT's SyncManager and FMMU configuration mechanisms provide a reference for OpenDIADS StreamChannel data path management:

| EtherCAT concept | OpenDIADS analogy | Description |
|---------------|-------------|------|
| SM0/SM1 (Mailbox) | RPC channel | Aperiodic configuration and commands |
| SM2 (output PDO) | StreamChannel (master to slave) | Master writes periodically to the slave |
| SM3 (input PDO) | StreamChannel (slave to master) | Slave writes periodically to the master |
| FMMU logical address mapping | StreamChannel routing table | Maps logical data paths to physical memory |
| Process data RAM | Signal value buffer | Memory storage area of real-time data |

**Designs OpenDIADS can borrow**:
- **Compile-time static routing**: EtherCAT's FMMU configuration is completed in the Pre-Op state and does not change at runtime. The OpenDIADS StreamChannel routing table should likewise be determined in the configuration phase (Non-RT), with the RT path using precomputed routing information for zero-overhead forwarding
- **SyncManager watchdog**: the SM watchdog mechanism detects communication interruption -- if the master does not update the outputs within the specified time, the slave enters a safe state. The `deadline` parameter in OpenDIADS's HalQoS provides similar semantics

### 7.5 SOES's Open-Source Governance and Community Model (3 stars)

Reference value of SOES's open-source governance model for OpenDIADS:

**Practices worth adopting**:
- **Mailing list + GitHub Issues dual channel**: IgH and SOES use a mailing list for in-depth technical discussion and GitHub Issues for bug tracking
- **GPL v2 + commercial license dual licensing**: provides a freely usable version for the open-source community while offering paid licensing and technical support to commercial users
- **Reference hardware platform strategy**: SOES supports multiple MCU platforms through community ports but officially maintains only 2-3 reference platforms

**Problems OpenDIADS should avoid**:
- **Bus factor = 1**: SOES has only one core maintainer, concentrating project risk. OpenDIADS should ensure from Phase 1 that core modules have at least two contributors familiar with the code
- **Insufficient documentation**: SOES's documentation relies heavily on the community Wiki and lacks formal API documentation and porting guides. OpenDIADS should make documentation mandatory from Phase 0

### 7.6 Summary: Key Reference Weight of SOES for the OpenDIADS HAL

| Reference point | Weight | Applicable module | Priority |
|--------|------|----------|--------|
| ESC HAL abstraction layer design | 5 stars | OpenDIADS HAL Transport trait | P0 |
| CoE object dictionary -> type system mapping | 4 stars | OpenDIADS type system + Signal | P1 |
| DC distributed clock drift compensation | 4 stars | amw real-time synchronization layer | P1 |
| SM/FMMU -> StreamChannel routing | 4 stars | amw_inproc / amw_zenoh | P1 |
| PDO mapping -> Signal binding | 3 stars | OpenDIADS configuration layer | P2 |
| Dual-license commercial open-source model | 3 stars | OpenDIADS project governance | P3 |
| Interrupt vs polling dual mode | 3 stars | HAL RT thread scheduling | P1 |
| Watchdog communication detection | 3 stars | HalQoS deadline | P1 |

**Overall assessment**: SOES's value to OpenDIADS lies in providing a practically validated **miniature case of embedded hardware abstraction**. Although SOES is an EtherCAT slave protocol stack while OpenDIADS is an industrial control system platform, the two are highly consistent in the design philosophy of the hardware abstraction layer. The OpenDIADS HAL Transport trait can directly adopt the SOES ESC HAL pattern of "minimal primitive interface + zero abstraction on performance-critical paths". At the same time, EtherCAT's DC synchronization, PDO mapping and SM/FMMU data path management provide reference models tested by large-scale practical deployment for OpenDIADS's StreamChannel and HalQoS.

> **Additional note**: as an open-source EtherCAT slave protocol stack, SOES's core value is not the functional completeness of the protocol stack itself (it is less complete than Beckhoff SSC), but the simplicity of its hardware abstraction layer design and its embedded friendliness. The OpenDIADS HAL design in Phase 1 should focus on absorbing SOES's "minimal abstraction layer" philosophy rather than pursuing functional completeness -- features can be added incrementally in later phases, but the design quality of the abstraction layer determines overall extensibility and the performance ceiling.

---

## Appendix A: SOES vs Beckhoff SSC Feature Comparison

| Feature | SOES | Beckhoff SSC | Notes on the difference |
|----------|------|-------------|----------|
| Protocol stack type | Open source GPL v2 | Free closed-source generated code | Huge difference in licensing model |
| Hardware abstraction | Generic ESC HAL | Chip-specific code | SOES is more portable |
| ETG certification | Performed by the user | Official support | Certification advantage for SSC |
| DC support | Basic synchronization | Complete advanced features | SSC leads |
| Minimum ROM | ~15KB | ~20KB | SOES is more compact |
| CoE protocol | Complete | Complete | Functionally equivalent |
| FoE support | Complete | Complete | Functionally equivalent |
| EoE support | Experimental | Complete | SSC leads |
| Code generation | None | Automatic generation | SSC is easier to use |
| Documentation quality | Community Wiki | Complete official documentation | Clear documentation advantage for SSC |
| Debugging tools | None | SSC Tool + TwinCAT | SSC ecosystem is more mature |

Selection advice: for EtherCAT slave development pursuing low cost and high portability, SOES is the most suitable choice; for scenarios requiring fast commercial certification and complete technical support, Beckhoff SSC is the safer option.

## Appendix B: Common Debugging Problems

### B.1 Slave Cannot Enter the OP State

Troubleshooting steps:
1. Check the Init -> Pre-Op switch: confirm the Mailbox channel (SM0/SM1) is configured correctly
2. Check the Pre-Op -> Safe-Op switch: confirm the PDO mapping length matches the ESC process data RAM
3. Check the Safe-Op -> Op switch: confirm the output watchdog has not triggered and SM2 (output) is configured correctly
4. Check the AL Status register (0x0130): read the error code; common error codes are 0x001E (invalid SM configuration) and 0x0022 (invalid FMMU configuration)

### B.2 SDO Communication Timeout

Common causes and solutions:
- SPI clock frequency too high (>20MHz) -> lower the SPI frequency
- Mailbox buffer size mismatch -> check the SM0/SM1 length configuration in the ESI file
- Interrupt handling delay -> ensure the ESC interrupt priority is high enough
- Master configuration error -> check the master's SM channel allocation

### B.3 PDO Data Incorrect

- Check the FMMU configuration: confirm the mapping from logical address to physical address is correct
- Check the PDO mapping: confirm the 0x1600/0x1A00 mapping entries match the object dictionary entries
- Check byte order: EtherCAT uses little-endian byte order; confirm the MCU side is configured consistently
- Confirm input/output direction: inputs (slave to master) map to TxPDO, outputs (master to slave) map to RxPDO

## Appendix C: SOES Project File Structure

```
SOES/
|-- ecat_appl.c/h     # application layer callbacks (main file modified by user)
|-- ecat_def.h        # protocol stack core definitions and macros
|-- ecat_hal.c/h      # ESC hardware abstraction layer (modified when porting)
|-- ecat_slv.c/h      # slave protocol stack core implementation
|-- esc_coe.c/h       # CoE protocol implementation
|-- esc_foe.c/h       # FoE protocol implementation
|-- esc_mbx.c/h       # Mailbox protocol layer
|-- esc_hw.h          # ESC register addresses and bit-field definitions
|-- objdict.c/h       # object dictionary definitions
+-- port/             # platform porting directory
    |-- stm32f4/      # STM32F4 reference port
    +-- stm32f7/      # STM32F7 port
    |-- stm32h7/      # STM32H7 port (v1.4+)
    +-- freertos/     # FreeRTOS integration example

For more information please refer to the wiki and example code of the SOES GitHub repository.
               
---

*Document generated: 2026-07-14*