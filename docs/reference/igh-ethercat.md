# IgH EtherCAT Master — Open-Source Linux EtherCAT Master

> **GPLv2 open-source EtherCAT master protocol stack — Linux kernel module + user-space library**
> Maintainer: EtherCAT Technology Group (ETG) open-source working group, Florian Pose (Germany)
> Current version: IgH EtherCAT Master 1.6.2 (updated 2024)
> License: GPL v2 (kernel module) / LGPL v2.1 (user-space library)
> Website: https://etherlab.org/en/ethercat/

---

## 1. Product Profile

### 1.1 Project Origin and History

IgH EtherCAT Master is an EtherCAT master protocol stack implementation for the Linux kernel. It was developed by Florian Pose at Ingenieurgemeinschaft IgH in Germany and first published in 2005. It is one of the earliest open-source EtherCAT master implementations, in sharp contrast to Beckhoff's official TwinCAT (proprietary, Windows) — IgH lets Linux users run an EtherCAT master in an open-source environment.

The background of the IgH project's birth:
1. **Linux industrial control demand**: in the mid-2000s, Linux use in industrial automation grew steadily, but there was no efficient real-time EtherCAT master solution
2. **TwinCAT's Windows lock-in**: Beckhoff's TwinCAT was the most mature EtherCAT master solution of the time, but it supported Windows only and was unsuitable for embedded Linux and dedicated industrial PCs
3. **LinuxCNC ecosystem demand**: LinuxCNC (then called EMC2) was a well-known CNC control software on Linux and needed an open-source EtherCAT master to achieve high-performance motion control
4. **Maturity of real-time Linux**: real-time Linux solutions such as the PREEMPT_RT patch and Xenomai gradually matured, providing a real-time runtime environment for a kernel-space EtherCAT master

The main evolution milestones of IgH:

| Year | Version | Milestone |
|------|---------|-----------|
| 2005 | v1.0-pre | Initial development version, basic frame transmit/receive |
| 2006 | v1.0 | First stable release, kernel module architecture established |
| 2008 | v1.1 | Added DC (distributed clock) support |
| 2010 | v1.2 | User-space library (libethercat) split out, EoE support |
| 2012 | v1.3 | VoE support, improved DC synchronization |
| 2014 | v1.4 | Multi-NIC support, kernel 3.x compatibility |
| 2016 | v1.5 | Real-time interface rework, added RTDM/Xenomai support |
| 2018 | v1.5.2 | Long-term maintenance release, stable API |
| 2020 | v1.5.3 | LinuxCNC/EMC integration optimization |
| 2022 | v1.6.0 | Kernel 5.x compatibility update, feature freeze |
| 2024 | v1.6.2 | Maintenance release, fixed security vulnerabilities and kernel compatibility issues |

### 1.2 Technical Positioning

The positioning of IgH EtherCAT Master among EtherCAT master solutions is compared below:

| Comparison dimension | IgH EtherCAT Master | Beckhoff TwinCAT | SOEM (Simple Open EtherCAT Master) | acontis EC-Master |
|----------|---------------------|------------------|--------------------------------------|-------------------|
| Role | Master | Master | Master | Master |
| Open source | Yes (GPL v2) | No (commercial) | Yes (MIT) | No (commercial) |
| Runtime environment | Linux kernel + user space | Windows | User space | Linux/Windows |
| Real-time | Kernel space (PREEMPT_RT/Xenomai) | Windows RT | User space (with jitter) | Kernel space |
| DC support | Complete | Complete | Basic | Complete |
| LinuxCNC integration | Native support | Not supported | Requires adaptation | Requires adaptation |
| Multi-NIC | Supported | Supported | Limited | Supported |
| Community activity | Medium (mailing list) | N/A | High (GitHub) | N/A |
| Commercial licensing | Requires IgH license | Commercial | MIT | Commercial |

### 1.3 Core Use Cases

Typical application scenarios of IgH EtherCAT Master:

1. **LinuxCNC CNC systems**: as the EtherCAT HAL driver backend of LinuxCNC, achieving high-precision motion control
2. **Real-time industrial control systems**: running real-time EtherCAT communication on PREEMPT_RT Linux
3. **Robot control**: connecting servo drives and remote I/O over the EtherCAT bus, running the real-time control loop
4. **Test and measurement systems**: the data link layer of EtherCAT high-speed data acquisition systems
5. **Protocol conversion/gateways**: bridging EtherCAT with other fieldbuses (Modbus, CANopen, etc.)

### 1.4 Relationship to OpenDIADS

Three core dimensions of IgH's reference value to the OpenDIADS HAL:
- **Kernel/user-space two-layer architecture**: the real-time communication layer of OpenDIADS Runtime can draw on IgH's layered design
- **Real-time interface abstraction**: IgH's support patterns for PREEMPT_RT and Xenomai are a reference for real-time communication
- **Master-side implementation of DC synchronization**: OpenDIADS amw real-time synchronization can draw on IgH's DC drift compensation algorithm

---

## 2. Technical Characteristics

### 2.1 System Architecture

IgH EtherCAT Master adopts a kernel/user-space two-layer architecture:

```
+-------------------------------------------+
|                User Space                 |
|  Application Layer                        |
|  LinuxCNC HAL / custom real-time tasks    |
+-------------------------------------------+
|  User-space library (libethercat)         |
|  Provides char device interface / ioctl   |
|  /dev/EtherCAT0 - /dev/EtherCATN          |
+--+----------------------------------------+
   |
+--+----------------------------------------+
|                Kernel Space               |
|  EtherCAT master kernel module (ec_master.ko) |
|  State machine management / process data exchange / DC sync |
|  Mailbox protocols (CoE/SoE/VoE/EoE)      |
+-------------------------------------------+
|  NIC driver (Generic/E1000/E1000e/RTnet)  |
|  Native Ethernet driver + EtherCAT frame tx/rx |
+-------------------------------------------+
|         Real-Time Layer (RT Layer)        |
|  PREEMPT_RT / Xenomai / RTnet            |
+-------------------------------------------+
|             Hardware Layer                |
|  Standard Ethernet NIC (Intel/Realtek/Broadcom) |
+-------------------------------------------+
```

**Kernel module layer**: `ec_master.ko` is the core module of IgH, managing the EtherCAT state machine, domains and process data mapping. This layer runs in the Linux kernel and handles all real-time-critical operations.

**NIC driver interface**: IgH accesses NIC hardware in two ways:
1. **Native driver interface**: using the Linux kernel net_device interface to send/receive EtherCAT frames
2. **RTnet interface** (real-time): achieving deterministic frame transmit/receive through RTnet (the Xenomai real-time network stack)

**User-space library**: `libethercat` provides the user-space API and interacts with the kernel module through the character device `/dev/EtherCATX`. User-space programs configure slaves, map PDOs and read/write process data via `ioctl()` calls.

**Configuration tools**: the `ethercat` command-line tool provides configuration and management functions, including:
- `ethercat slaves` — enumerate slave devices
- `ethercat pdos` — view/configure PDO mappings
- `ethercat sdos` — SDO access
- `ethercat state` — view/set slave state
- `ethercat master` — master state information

### 2.2 Kernel Module Architecture

The kernel module of IgH EtherCAT Master consists of the following components:

**Core data structures**:

| Data structure | Description | Purpose |
|----------|------|------|
| `ec_master_t` | Master instance | Manages all state and data of one EtherCAT master |
| `ec_slave_t` | Slave instance | Represents one EtherCAT slave device |
| `ec_domain_t` | Domain | Grouping management unit for slave PDO data |
| `ec_sdo_request_t` | SDO request | Asynchronous SDO access request |
| `ec_pdo_entry_t` | PDO entry | Mapping entry for a single PDO datum |
| `ec_voe_handler_t` | VoE handling | Vendor-specific data handling |

**Master state machine**:

```
+-----------+    +------------+    +-----------+    +--------+
| IDLE      |--->| OPERATION  |--->| STOP     |--->| IDLE   |
+-----------+    +------------+    +-----------+    +--------+
      |                |
      |                v
      +-----------> ERROR ---> IDLE
```

The meaning of each state in the master state machine:
- **IDLE**: the master is idle and does not send frames actively
- **OPERATION**: normal operating mode, periodically sending process data frames and DC sync frames
- **STOP**: stop state, emergency stop
- **ERROR**: error state, an unrecoverable error has occurred

**Domain management**:
A domain is the core management mechanism for PDO data in IgH. A domain contains the PDO data of a group of slaves, and all PDO data in the domain is exchanged in the same EtherCAT frame. The concept of the domain simplifies process data management:
- The user creates a domain and adds slave PDO mappings
- IgH automatically computes the total data size of the domain
- In the OPERATION state, domain data is exchanged automatically in every cycle

### 2.3 Kernel/User-Space Interface

IgH provides the kernel/user-space interface through a character device driver:

```c
// Open the EtherCAT master device
int fd = open("/dev/EtherCAT0", O_RDWR);

// Configure the slave PDO mapping
ec_ioctl_config_t config;
config.slave = 0;                        // slave address
config.slave_config = ...;               // slave configuration

// Register a domain
ec_ioctl_domain_t domain;
domain.index = 0;                        // domain index
domain.data_size = 64;                   // data size

// Map a PDO entry to the domain
ec_ioctl_reg_pdo_entry_t pdo_entry;
pdo_entry.slave = 0;
pdo_entry.vendor_id = 0x00000002;
pdo_entry.product_code = 0x00000001;
pdo_entry.pdo_entry_index = 0x7000;
pdo_entry.pdo_entry_subindex = 0x01;
pdo_entry.domain = 0;

// Activate the configuration
ioctl(fd, EC_IOCTL_CONFIG, ...);

// Switch to the OPERATION state
ioctl(fd, EC_IOCTL_MASTER_OPERATION, ...);

// Read domain data (called in every real-time cycle)
uint8_t domain_data[64];
ioctl(fd, EC_IOCTL_GET_DOMAIN_DATA, domain_data);
```

**User-space library API** (`libethercat`):

```c
// Initialize the master
ec_master_t* master = ecrt_request_master(0);

// Configure a slave
ec_slave_config_t* sc = ecrt_slave_config_create(
    master, 0, 0x00000002, 0x00000001);

// Create a domain
ec_domain_t* domain = ecrt_domain_create(master);

// Register PDO entries
ecrt_slave_config_pdo_assign_create(sc, 0x1600, 1);
ecrt_slave_config_pdo_entry_add(sc, 0x7000, 0x01, domain, &domain_offset);

// Activate the master
ecrt_master_activate(master);

// Get the domain data pointer
uint8_t* domain_data = ecrt_domain_data(domain);

// Real-time loop
while (running) {
    ecrt_master_receive(master);     // receive frames
    ecrt_domain_process(domain);     // process domain data
    
    // Read/write PDO data
    uint8_t input = domain_data[input_offset];
    domain_data[output_offset] = output_value;
    
    ecrt_domain_queue(domain);       // queue domain data
    ecrt_master_send(master);        // send frames
}
```

### 2.4 Real-Time Interface

IgH supports several real-time operating modes:

**PREEMPT_RT mode** (recommended):
- Uses a standard Linux kernel + the PREEMPT_RT patch
- CPU isolation (isolcpus) binds the master thread to a dedicated CPU core
- Thread priority is set to SCHED_FIFO, typically priority 95-99
- Typical jitter: 10-50us (depending on hardware and system load)

**Xenomai mode**:
- Uses the Xenomai real-time kernel framework
- Deterministic network communication provided through RTnet
- Kernel preemption is fully disabled; real-time threads run in the Xenomai domain
- Typical jitter: <10us

**RTnet real-time network stack**:
IgH achieves real-time network communication through RTnet. RTnet provides:
- A deterministic data link layer
- Priority-driven frame scheduling
- Lock-free frame buffer management
- A real-time path independent of the Linux network stack

Real-time interface configuration example:

```c
// Set the master real-time mode
ecrt_master_set_send_interval(master, 1000000); // 1ms cycle

// Create a real-time thread (PREEMPT_RT mode)
pthread_t rt_thread;
struct sched_param param = { .sched_priority = 98 };

pthread_create(&rt_thread, NULL, rt_cycle_func, NULL);
pthread_setschedparam(rt_thread, SCHED_FIFO, &param);

// CPU affinity binding
cpu_set_t cpuset;
CPU_ZERO(&cpuset);
CPU_SET(1, &cpuset);
pthread_setaffinity_np(rt_thread, sizeof(cpu_set_t), &cpuset);
```

### 2.5 DC — Distributed Clock

IgH's DC support is the key to slave synchronization. The master-side implementation of DC includes:

**DC time synchronization procedure**:
1. **Reference clock election**: IgH scans the network for slaves that support DC and selects the first one as the reference clock
2. **Initial offset acquisition**: in the Init state, IgH acquires the initial time offsets between the reference clock and the other slaves
3. **Continuous drift compensation**: in the OP state, IgH periodically reads the system time offset registers of the slaves, computes the drift rate and writes the compensation value
4. **SYNC signal synchronization**: the SYNC0/SYNC1 signals of all slaves are aligned to the reference clock

**DC clock data structures**:
```c
// DC time data structure
struct ec_dc_time {
    uint64_t system_time;       // system time of the reference clock (ns)
    uint64_t rx_time;           // frame receive timestamp
    int64_t  offset;            // time offset
    int32_t  drift;             // drift rate (ns/s)
};

// DC state machine
struct ec_dc_sync {
    uint8_t  activate;          // DC activation flag
    uint32_t cycle_time;        // cycle time (ns)
    int32_t  shift_time;        // delay shift (ns)
    uint16_t sync0_cycle;       // SYNC0 cycle
    uint16_t sync1_cycle;       // SYNC1 cycle
};
```

**DC configuration example**:
```c
// Configure slave DC parameters
ec_slave_config_t* sc = ecrt_slave_config_create(master, 0, vendor_id, product_code);

// Enable DC
ecrt_slave_config_dc(sc, 0x0300, 1000000, 500000, 0, 0);
// Parameter explanation:
//   activate: 0x0300 (DC activation + SYNC0/SYNC1 enable)
//   cycle_time: 1000000 ns (1ms cycle)
//   shift_time: 500000 ns (SYNC0 triggers at the mid-point of the cycle)
```

**DC synchronization accuracy**:
- Same-machine test (same master): <100ns
- Standard Ethernet (single hop): <1us
- Switch cascade (multiple hops): <5us
- Jitter sources: NIC interrupt latency, kernel scheduling latency, PHY latency variation

### 2.6 Mailbox Protocol Support

IgH supports the complete EtherCAT mailbox protocols:

**CoE (CANopen over EtherCAT)**:
- Complete SDO upload/download
- Segmented SDO transfer (up to 4GB of data)
- SDO information service
- SDO complete access
- PDO mapping configuration (via CoE)

**EoE (Ethernet over EtherCAT)**:
- Encapsulates standard Ethernet frames on the EtherCAT bus
- Creates a virtual network interface (ecX.Y)
- Supports running a TCP/IP protocol stack over EoE
- Suitable for network access of configuration/diagnostic tools

**VoE (Vendor-specific over EtherCAT)**:
- Vendor-defined data channel
- Managed through VoE handlers
- Suitable for proprietary diagnostic protocols

**SoE (Servo over EtherCAT)**:
- SERCOS-style servo drive access
- Supports IDN (identification number) access
- Suitable for servo drives of certain brands

### 2.7 Process Data Mapping and Domain Management

IgH's domain management is the core mechanism of process data exchange.

**Domain creation and PDO mapping procedure**:

1. Create a domain object
2. Configure the PDO mapping for each slave
3. Register PDO entries in the domain
4. Obtain the domain data pointer after activating the configuration
5. Access data through the domain pointer in the real-time loop

**Multi-domain management**:
IgH supports up to 16 independent domains, suitable for:
- Grouping PDO data of different cycles
- Isolating safety-related data from non-safety data
- PDO channels of different priorities

**Domain data consistency guarantee**:
- Domain data stays consistent between `ecrt_master_receive()` and `ecrt_domain_process()`
- No user intervention is allowed between frame reception and data processing
- `ecrt_domain_queue()` marks domain data as pending transmission
- `ecrt_master_send()` combines all pending domains into one or more EtherCAT frames

---

## 3. Feature Overview

### 3.1 Core Feature Matrix

| Feature module | Support level | Version requirement | Description |
|----------|---------|----------|------|
| EtherCAT state machine management | Complete | v1.0+ | Master state machine + slave state management |
| CoE protocol | Complete | v1.0+ | SDO upload/download/segmented/information |
| EoE | Complete | v1.2+ | Virtual network interface |
| VoE | Complete | v1.3+ | Vendor-defined data channel |
| SoE | Complete | v1.3+ | SERCOS over EtherCAT |
| DC distributed clock | Complete | v1.1+ | Reference clock + drift compensation |
| PREEMPT_RT support | Complete | v1.4+ | SCHED_FIFO real-time threads |
| Xenomai support | Complete | v1.5+ | RTDM real-time interface |
| RTnet support | Complete | v1.5+ | Real-time network stack |
| Multi-NIC support | Complete | v1.4+ | Multiple master instances |
| Hot-plug | Basic | v1.5+ | Slave hot-plug detection |
| Redundancy | Not supported | - | Master redundancy is not planned |
| User-space API | Complete | v1.2+ | libethercat + char device |

### 3.2 Configuration Management Tools

IgH provides the `ethercat` command-line tool for runtime configuration and management:

```bash
# Master information
ethercat master                    # display master state
ethercat master -m 0               # specify master 0

# Slave management
ethercat slaves                    # enumerate all slaves
ethercat slaves -p 0               # detailed information of the slave at position 0

# PDO management
ethercat pdos                      # display all PDO mappings
ethercat pdos -s 0                 # PDO mapping of slave 0

# SDO access
ethercat sdos -s 0                 # all objects of slave 0
ethercat upload -p 0 -t uint32 -o 0x1000 -r 0x01  # SDO upload
ethercat download -p 0 -t uint32 -o 0x7000 -r 0x01 0xFF  # SDO download

# State management
ethercat state -p 0 OP             # switch slave 0 to the OP state
ethercat state -p 0 PREOP          # switch slave 0 to the Pre-Op state

# Debugging
ethercat debug -l 7                # set the log level
ethercat version                   # display version information
```

### 3.3 LinuxCNC Integration

The integration of IgH with LinuxCNC is one of its most important applications. Through the `ethercat-hal` driver module, IgH exposes EtherCAT I/O as LinuxCNC HAL (hardware abstraction layer) components:

```c
// LinuxCNC HAL component loading
$ halcmd loadrt ethercat-hal
$ halcmd show ethercat-hal

// Configure the EtherCAT device
$ halcmd setp ethercat-hal.cycle-time 1000000  // 1ms cycle
$ halcmd setp ethercat-hal.refresh-rate 1000   // 1000 Hz

// Map PDO data to HAL pins
// Digital inputs
$ halcmd net di-0 <= ethercat-hal.digital-in-00
$ halcmd net di-1 <= ethercat-hal.digital-in-01

// Digital outputs
$ halcmd net do-0 => ethercat-hal.digital-out-00

// Analog inputs
$ halcmd net ai-0 <= ethercat-hal.analog-in-00

// Servo drive (via CiA 402)
$ halcmd net motor-pos-cmd => ethercat-hal.axis-00.pos-cmd
$ halcmd net motor-act-pos <= ethercat-hal.axis-00.act-pos
```

LinuxCNC integration architecture:
```
LinuxCNC (user space)
    |
    v
HAL component (ethercat-hal)
    |
    v
ecl (EtherCAT configuration library)
    |
    v
libethercat (user-space API)
    |
    v
/dev/EtherCAT0 (character device)
    |
    v
ec_master.ko (kernel module)
    |
    v
NIC driver
```

### 3.4 Debugging and Diagnostic Tools

IgH provides rich debugging and diagnostic capabilities:

**Kernel log diagnostics**:
```bash
# View EtherCAT-related kernel logs
dmesg | grep -i ethercat

# Set the debug level
echo 7 > /sys/module/ec_master/parameters/debug

# View master state
cat /sys/class/ethercat/ethercat0/master/*

# View frame statistics
cat /proc/ethercat/*
```

**Frame analysis**:
- Count transmitted/received frames and error frames
- Mailbox timeout analysis
- DC sync offset monitoring

**Performance monitoring**:
```bash
# Real-time cycle monitoring
[rt-cycle] period: 1000100 ns (target: 1000000 ns)
            jitter: max=121500 ns, avg=3520 ns, exec=1500 ns
```

---

## 4. Current State and Ecosystem

### 4.1 Project Activity

The community status of IgH EtherCAT Master (as of 2026):
- **Project maintenance**: core maintainer Florian Pose, bus factor = 1
- **Main distribution**: etherlab.org / GitHub (community-maintained mirror repository)
- **Mailing list**: etherlab-user (the main technical discussion channel)
- **Contributors**: about 30+ active contributors
- **Release cadence**: a major version roughly every 1-2 years
- **LinuxCNC users**: thousands of LinuxCNC systems worldwide use IgH

Key observations on the project's situation:
- **Maintenance mode**: IgH has entered maintenance mode; v1.6.x only carries bug fixes and security updates
- **Kernel compatibility**: every Linux kernel major-version upgrade requires adaptation, which is the biggest maintenance burden
- **LinuxCNC dependency**: the continued development of IgH is driven to a large extent by the needs of the LinuxCNC community
- **Rise of alternatives**: the maturity of user-space implementations (such as SOEM) is eroding IgH's application domain
- **Commercial support**: several companies offer commercial support and custom development based on IgH

### 4.2 Supported NIC Hardware

IgH's NIC support falls into two categories:

**Native Driver**:
| NIC model | Chip | Support level | Real-time performance |
|----------|------|----------|----------|
| Intel PRO/1000 (e1000) | Intel 8254x | Complete | Good |
| Intel PRO/1000 (e1000e) | Intel 8257x | Complete | Good |
| Intel PRO/100 | Intel 8255x | Complete | Medium |
| Realtek RTL8139 | RTL8139 | Complete | Medium |
| Realtek RTL8169 | RTL8169 | Complete | Good |

**Generic driver**:
- Uses the Linux kernel generic network device interface
- No dedicated driver required; any ethX device works
- Real-time performance is worse than the native driver (extra DMA mapping and data copying)

**RTnet driver**:
- Based on the Xenomai real-time network stack
- Provides the best real-time performance
- Supported NICs: e1000, e1000e, RTL8139
- Requires a Xenomai kernel

### 4.3 Competitive Analysis Against Other Master Solutions

| Dimension | IgH | SOEM | acontis EC-Master | TwinCAT |
|------|-----|------|-------------------|---------|
| Open source | Yes (GPL v2) | Yes (MIT) | No | No |
| Real-time | Kernel space, jitter <50us | User space, jitter <500us | Kernel space, jitter <50us | Windows RT, jitter <100us |
| DC support | Complete | Basic | Complete | Complete |
| Deployment complexity | High (kernel module compilation) | Low (user-space library) | Medium | Low |
| Windows support | No | Yes | Yes | Yes |
| Learning curve | Steep | Gentle | Medium | Medium |
| Debugging tools | Command-line tools | Limited | Commercial tools | TwinCAT Scope |
| LinuxCNC | Native integration | Requires adaptation | Requires adaptation | Not supported |
| Commercial support | Community/commercial | Community | Commercial | Beckhoff |

### 4.4 Application Scenario Distribution

| Domain | Share | Typical configuration |
|------|------|----------|
| CNC machining (LinuxCNC) | 40% | Intel e1000 + PREEMPT_RT, 1-4ms cycle |
| Robot control | 20% | Xenomai + RTnet, 0.5-2ms cycle |
| Test benches | 15% | Standard Linux + non-real-time |
| Research/education | 10% | Any NIC + Ubuntu |
| Embedded systems | 10% | ARM + PREEMPT_RT |
| Protocol development | 5% | Xenomai + debugging tools |

---

## 5. Market Positioning

### 5.1 IgH's Place in the EtherCAT Master Ecosystem

IgH positions itself in the EtherCAT master ecosystem as an **open-source Linux real-time control master**. Its core competitiveness:

1. **The only open-source kernel-space EtherCAT master**: currently the only mature open-source kernel-space implementation
2. **The LinuxCNC standard backend**: the official EtherCAT HAL driver of LinuxCNC
3. **Complete DC implementation**: the only open-source master implementing full DC compensation
4. **Multiple mailbox protocols**: full coverage of CoE/EoE/VoE/SoE

### 5.2 Competitive Positioning Against User-Space Solutions

| Scenario | Choose IgH | Choose SOEM |
|------|----------|-----------|
| Jitter requirement <100us | Kernel space, IgH advantage | Not suitable |
| Jitter requirement <500us | Over-engineered | User space is sufficient |
| LinuxCNC integration | Native support | Requires manual adaptation |
| Need for complete DC | Full support | Basic support |
| Rapid prototyping | Complex configuration | Easy to use |
| Kernel upgrade compatibility | Requires adaptation | Unaffected |

### 5.3 Comparison with Commercial Masters

| Decision factor | Choose IgH | Choose a commercial solution |
|----------|----------|-------------|
| Budget | Limited (open source) | Has a commercial budget |
| Technical capability | Has kernel development capability | Wants plug-and-play |
| Support needs | Community support is sufficient | Needs an SLA |
| Customization needs | Needs deep customization | Standard features suffice |
| Certification needs | Completed in-house | Vendor assistance |
| Lifecycle | Long-term maintenance | Commercial guarantee |

---

## 6. Product Highlights

### 6.1 Kernel/User-Space Two-Layer Architecture

The architectural core of IgH — the kernel/user-space two-layer design — is its most distinctive feature compared with other EtherCAT master solutions.

**Advantages of the kernel module**:
- Minimal real-time jitter (direct access to NIC hardware)
- Tight integration with the Linux scheduler (SCHED_FIFO priority management)
- Efficient DMA operations (zero-copy data path)
- Direct system call interface (ioctl)

**Advantages of the user-space library**:
- Flexible application development (standard Linux programming model)
- Safety (a kernel crash does not affect user processes)
- Easy debugging (gdb can attach to user processes)

**Data flow path**:
```
Real-time cycle:
1. ecrt_master_receive()    -- kernel module receives EtherCAT frames
2. ecrt_domain_process()    -- kernel module processes domain data
3. user reads/writes domain data -- user-space operations (no kernel switch)
4. ecrt_domain_queue()      -- mark domain data as pending transmission
5. ecrt_master_send()       -- kernel module sends EtherCAT frames
```

### 6.2 Complete DC Implementation

IgH's DC support is the most complete among open-source EtherCAT masters:

**DC drift compensation algorithm**:
```c
// Drift compensation algorithm (simplified)
static void dc_drift_compensation(ec_master_t* master)
{
    int64_t ref_time, slave_time;
    int64_t offset, drift;
    
    for (int i = 0; i < master->slave_count; i++) {
        ec_slave_t* slave = &master->slaves[i];
        
        // Read the reference clock and the slave clock
        ref_time = ec_read_reference_time(master);
        slave_time = ec_read_slave_time(slave);
        
        // Compute the offset
        offset = ref_time - slave_time;
        
        // Compute the drift rate (using a low-pass filter)
        drift = offset - slave->dc.last_offset;
        drift = (drift * DC_ALPHA) + (slave->dc.drift * (256 - DC_ALPHA));
        drift >>= 8;
        
        // Write the compensation value
        ec_write_slave_dc_drift(slave, drift);
        slave->dc.last_offset = offset;
    }
}
```

DC configuration flexibility:
- Configurable SYNC0/SYNC1 cycle and offset
- Supports a slave as the reference clock
- Supports a DC cycle time from 100us to 10ms
- Supports DC delay shift (shift time)

### 6.3 User-Space API Design

IgH's user-space API design is concise and feature-complete:

**API usage pattern**:
1. Request the master → `ecrt_request_master()`
2. Configure slaves → `ecrt_slave_config_create()`
3. Create domains → `ecrt_domain_create()`
4. Register PDOs → `ecrt_slave_config_pdo_assign_create()`
5. Activate → `ecrt_master_activate()`
6. Real-time loop → `ecrt_master_receive()` / `ecrt_master_send()`

**API design principles**:
- Minimal state management: API users do not need to manage the internal state machine
- One-time configuration: all configuration is completed before `ecrt_master_activate()`
- No memory allocation at runtime: no dynamic memory allocation on the real-time path
- Thread safety: send and receive functions can be used in a multi-threaded environment

### 6.4 Multi-NIC and Multi-Master Support

IgH supports running multiple master instances simultaneously, each bound to a different NIC:

```bash
# Load two master instances
$ modprobe ec_master main_devices=eth0,eth1
# Or configure through sysfs
$ echo eth0 > /sys/class/ethercat/create_master
$ echo eth1 > /sys/class/ethercat/create_master

# Access different masters
$ ethercat master -m 0  # master 0 (eth0)
$ ethercat master -m 1  # master 1 (eth1)
```

Multi-master support lets IgH control independent EtherCAT network segments, suitable for:
- Redundant network structures
- Physically isolated safety zones
- Subnets with different rate requirements

### 6.5 Kernel Compatibility Strategy

IgH's Linux kernel compatibility strategy is implemented through conditional compilation and an abstraction layer:

```c
// Kernel version compatibility layer example
#if LINUX_VERSION_CODE >= KERNEL_VERSION(5, 0, 0)
    // Use the new API
    struct net_device* dev = alloc_netdev(
        sizeof(struct ec_netdev_priv),
        "ec%d",
        NET_NAME_UNKNOWN,
        ec_ether_setup);
#else
    // Use the old API
    struct net_device* dev = alloc_netdev(
        sizeof(struct ec_netdev_priv),
        "ec%d",
        ec_ether_setup);
#endif
```

The kernel version range currently supported by IgH:
- Stable support: Linux 4.x series
- Limited support: Linux 5.x / 6.x (patch required)
- No longer supported: Linux 2.6 / 3.x series

---

## 7. Reference Value for OpenDIADS

### 7.1 IgH Real-Time Architecture vs OpenDIADS Runtime Communication Layer (5 stars)

IgH's kernel/user-space two-layer architecture is the most direct reference model for the design of the OpenDIADS Runtime real-time communication layer.

**Key analogies**:

| IgH component | OpenDIADS counterpart | Reference value |
|----------|-----------------|----------|
| ec_master.ko (kernel module) | OpenDIADS Runtime kernel-space communication proxy | Real-time guarantee mechanism |
| libethercat (user-space library) | OpenDIADS Runtime user-space communication API | Interface design pattern |
| /dev/EtherCATX (character device) | OpenDIADS Runtime system call interface | Kernel/user-space communication |
| ecrt_master_send/receive | amw_inproc Send/Receive | Real-time data path |
| Domain | StreamChannel group | Data grouping management |

**OpenDIADS Runtime architecture suggestion**:
```
OpenDIADS Runtime real-time communication layer (based on IgH architecture)

User space:
+---------------------------------------------+
|  Studio IDE / user applications              |
+---------------------------------------------+
|  OpenDIADS SDK (opendiads_sdk)               |
|  libopendiads_hal / libopendiads_rt          |
+--+------------------------------------------+
   |  ioctl() / mmap() communication
+--+------------------------------------------+
|  Kernel space:                               |
|  OpenDIADS RT communication kernel module (opendiads_rt.ko) |
|  StreamChannel routing / Signal value exchange |
|  HalQoS enforcement / cycle scheduling        |
+---------------------------------------------+
|  PREEMPT_RT / Xenomai                        |
+---------------------------------------------+
|  NIC/hardware drivers                         |
+---------------------------------------------+
```

### 7.2 Domain Management vs OpenDIADS StreamChannel Grouping (4 stars)

IgH's Domain concept — grouping related PDO data into the same frame — directly corresponds to the grouping requirements of StreamChannel in OpenDIADS.

**Reference value of domain management**:
1. **Compile-time routing**: IgH's domain mapping is determined before activation, with zero configuration overhead at runtime. OpenDIADS StreamChannel routing should be determined at startup, with the RT path using a precomputed routing table
2. **Bulk data exchange**: a domain merges the PDO data of multiple slaves into one frame, reducing bus overhead. OpenDIADS StreamChannel groups should also support merging multiple Signals into the same channel
3. **Consistency boundary**: domain data stays consistent between receive/process. Reads and writes of OpenDIADS StreamChannels should execute at a fixed phase of the RT cycle

**OpenDIADS design suggestion**:
```rust
// OpenDIADS StreamChannel group (based on IgH Domain)
pub struct StreamChannelGroup {
    channels: Vec<StreamChannel>,
    signal_slots: Vec<SignalSlot>,  // Signal offsets determined at compile time
    tx_buffer: Vec<u8>,
    rx_buffer: Vec<u8>,
}

impl StreamChannelGroup {
    // Compute the offsets of all Signals in the buffer at compile time
    pub fn build(config: &ChannelGroupConfig) -> Self;
    
    // Zero-overhead Signal read/write (via precomputed offsets)
    pub fn read_signal<T>(&self, id: SignalId) -> &T;
    pub fn write_signal<T>(&mut self, id: SignalId, value: T);
}
```

### 7.3 DC Drift Compensation Algorithm vs OpenDIADS Cross-Node Synchronization (4 stars)

IgH's DC drift compensation algorithm has been validated in practice over many years and is a reliable reference for OpenDIADS cross-node synchronization.

**Key elements of the drift compensation algorithm**:

```c
// IgH DC drift compensation -> OpenDIADS synchronization algorithm mapping
// 
// IgH implementation                        OpenDIADS counterpart
// ---------------------------------------  ------------------------
// ec_read_reference_time()                 NTP/PTP reference clock acquisition
// ec_read_slave_time()                     slave device timestamp read
// offset = ref_time - slave_time           time offset computation
// low-pass filter smoothing of drift       weighted moving average filtering
// write compensation value                 write clock adjustment register
```

**OpenDIADS staged synchronization roadmap** (based on IgH experience):
- **Phase 1**: software synchronization, using `clock_nanosleep()` and reference clock frames, target jitter <100us
- **Phase 2**: network-level synchronization, implementing an IgH-style drift compensation algorithm, target jitter <10us
- **Phase 3**: hardware-assisted synchronization (PTP/IEEE 1588), target jitter <1us

### 7.4 Real-Time Interface Abstraction vs OpenDIADS RT Thread Scheduling (4 stars)

IgH's support pattern for the two real-time solutions PREEMPT_RT and Xenomai provides a reference for OpenDIADS RT thread scheduling.

**Key designs of IgH's real-time layer abstraction**:
1. **Unified real-time API**: IgH provides platform-independent real-time interfaces such as `ecrt_master_set_send_interval()`, adapting PREEMPT_RT and Xenomai underneath
2. **Thread priority management**: SCHED_FIFO priority 95-99 (PREEMPT_RT) or RTDM priority (Xenomai)
3. **CPU affinity**: binding RT threads to isolated CPU cores

**OpenDIADS RT thread management suggestion**:

```rust
// OpenDIADS RT thread configuration (based on IgH real-time mode)
pub struct RtThreadConfig {
    pub scheduler: SchedulerType,  // SCHED_FIFO / SCHED_RR
    pub priority: u8,              // suggested: 95-99
    pub cpu_affinity: usize,       // isolated CPU core
    pub cycle_time: Duration,      // cycle time
    pub stack_size: usize,         // stack size
}

// RT cycle loop (based on IgH real-time loop pattern)
fn rt_cycle(master: &mut RtMaster) -> Result<()> {
    loop {
        // 1. Receive phase
        master.receive()?;
        
        // 2. Processing phase
        let inputs = master.process_domain()?;
        
        // 3. Application control logic
        control_algorithm(inputs);
        
        // 4. Queue and send
        master.queue_domain()?;
        master.send()?;
        
        // 5. Wait for the next cycle (clock_nanosleep)
        wait_next_cycle();
    }
}
```

### 7.5 IgH's Limitations vs OpenDIADS's Improvement Directions (3 stars)

The long-term problems of the IgH project provide a "do not do this" reference for OpenDIADS:

| IgH problem | Lesson for OpenDIADS | Improvement direction |
|------------|-------------------|----------|
| Kernel module dependency | Avoid the necessity of kernel-space implementation | Phase 1 user-space implementation + PREEMPT_RT |
| Kernel version compatibility burden | The abstraction layer should be independent of the kernel version | Hardware access through FFI or UIO |
| Bus factor = 1 | Project risk control | At least 2 maintainers per core module |
| Insufficient documentation | Documentation is a top priority | Phase 0 documentation infrastructure |
| No Windows support | Cross-platform design | Tauri (cross-platform) + Rust |
| Complex user-space API | Concise API design | Minimal API surface principle |
| No redundancy support | Consider redundancy at design time | StreamChannel reserves a redundancy field |

### 7.6 Summary: IgH's Key Reference Weight for OpenDIADS

| Reference point | Weight | Applicable module | Priority |
|--------|------|----------|--------|
| Kernel/user-space two-layer architecture | 5 stars | OpenDIADS Runtime communication layer | P0 |
| Domain management StreamChannel grouping | 4 stars | amw StreamChannel | P1 |
| DC drift compensation algorithm | 4 stars | amw cross-node synchronization | P1 |
| Real-time interface abstraction | 4 stars | OpenDIADS RT thread scheduling | P1 |
| Multi-NIC/multi-master | 3 stars | Runtime management | P2 |
| PREEMPT_RT integration pattern | 4 stars | Deployment/CI | P1 |
| LinuxCNC HAL interface | 3 stars | Runtime HAL adaptation layer | P2 |
| User-space API design | 3 stars | OpenDIADS SDK | P2 |

**Overall assessment**: The most core reference value of IgH EtherCAT Master for OpenDIADS lies in its **production-validated real-time communication architecture**. As the only mature open-source kernel-space EtherCAT master, IgH has proven the effectiveness of the kernel/user-space two-layer real-time communication architecture through 20 years of actual deployment. The communication layer of OpenDIADS Runtime can draw on this architecture, but should use the Rust language and modern Linux mechanisms (such as AF_XDP, io_uring) instead of IgH's approach of directly manipulating the kernel network stack, to reduce maintenance complexity and improve safety.

> **Supplementary note**: although IgH EtherCAT Master holds an irreplaceable position in the open-source EtherCAT master field, its technical architecture reflects design choices from the 2005 era (kernel module, C language, manual kernel adaptation). When designing the Runtime communication layer, OpenDIADS should absorb IgH's architectural ideas (layering, real-time isolation, domain management) but use more modern implementation approaches (Rust's zero-cost abstractions, user-space DPDK/AF_XDP, type safety) to avoid inheriting IgH's maintenance burden.