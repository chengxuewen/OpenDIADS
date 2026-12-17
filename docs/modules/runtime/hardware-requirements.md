# OpenDIADS Runtime Hardware Requirements

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.
>
> OpenDIADS ruling overlay (D100/D128/D167/D170/D192/D196/D203/D204/D205/D211/D212): this
> donor Linux-host hardware/PREEMPT_RT material is host/L5 reference input, not a target
> fitness or safety-certification claim. D24's platform matrix separates freestanding C89
> core + port shim + host persona; D192 requires each port to publish a measured fixed+per-
> item RAM budget table and platform/deployment checks before load/deploy; D196/D203 require
> declared target profiles and on-target worst-case measurement plus mandatory fixed-priority
> response-time analysis with 20% margin (`R_i * 1.20 <= T_i`) for every task, not Linux host
> throughput numbers (D128/D170); D223 native blocks require declared/measured bounds for
> hard-RT admission. Real hardware boots only a D167 signed container verified by the
> port/bootloader with hardware root of trust, dual-slot/A-B fallback and stopped-safe
> failure; D204 signed deployment manifest binds to exact image identity; D205 independent
> monotonic security floor lives in protected storage and advances only after trial health
> confirmation; D212 boot token/epoch and reset cause live in reset-surviving protected
> hardware/trusted-element storage. D211 requires every real-output port (bare metal or OS)
> to have an independent clock/power-domain hardware safety supervisor (external watchdog/
> SBC/safe output stage/safety relay) driving declared safe outputs on heartbeat/host/OS/
> CPU/clock/power/native-block loss, declaring safe states/max time bound/refresh/self-test,
> refusing real outputs if missing/failed, persisting causes across reset and requiring
> explicit recovery; the host D148/D179 hook is only an early/idempotent trigger. None of
> this is safety certification (D100/D211).


> Generated: 2026-07-15
> Design goal: define the hardware requirement specifications for each module of the Runtime suite — three-tier profiles (minimum/recommended/certified), Linux kernel version constraints, the PREEMPT_RT enablement checklist, and hardware selection guidance

---

> **D227-D251 ruling sync (2026-12-17, informative; implementation owed):** D232 makes
> simulator and steel share the same C89 core, and D233 makes the steel/Renode cross-target
> path a first-class `check.sh` leg with a required provisioned CI job; D245 fixes the
> independent safety-supervisor acceptance contract (heartbeat/timeout/response budget,
> safe-output truth table, startup/periodic self-tests, fault-injection) and requires it
> active through updates/OTA; D246 defines centralized NFR budgets/per-target profiles with
> evidence and admission gates (stack headroom/guards, CPU ceiling, boot/update latency,
> storage wear/endurance, availability/recovery; simulator/host values reference only, formal
> WCET/certification separate); D244 keeps standards/interoperability at explicit profiles;
> D247 defines layered verification tiers. Hardware targets/certification preparation may run
> parallel/deferred under D251 but must not block the walking skeleton.

## Design Principles

The hardware requirements of an industrial control system are not a one-size-fits-all "can this software run?". Runtime's SCHED_FIFO threads need isolated cores and an RT kernel, Panel's Tauri rendering needs a GPU, and Edge's 7x24 acquisition needs industrial-grade disks.

1. **Layered matching** — each module's hardware requirements are defined independently, not bundled into a whole-machine specification
2. **Verifiable** — every requirement carries a detection command or script, never relying on "eyeballing"
3. **Staged** — the minimum profile runs Phase 1 development, the recommended profile runs Phase 2 validation, the certified profile runs production deployment
4. **RT determinism first** — Runtime's hardware decisions (CPU isolate / memory locking / interrupt affinity) take priority over every other module

Reference: D29 (Docker + PREEMPT_RT deployment), D37 (SCHED_FIFO test strategy), `docs/architecture.md` §2 Runtime suite

---

## 1. Hardware Tier Overview

| Tier | Purpose | Applicable modules | Verification level |
|------|------|---------|---------|
| **Minimum** | Development/prototype validation | Agent / Panel / Gateway / Remote / Edge | Phase 1 qa-fast |
| **Recommended** | Pre-production/integration test | Full suite (including Runtime non-RT mode) | Phase 2 qa-full |
| **Certified** | Production deployment | Full suite (including Runtime hard-RT mode) | Phase 3 qa-deep + RT validation |

```
       Minimum              Recommended            Certified
     ┌──────────┐         ┌──────────────┐      ┌──────────────┐
     │ Dev test │  ───→  │ Integration  │ ───→ │ Production   │
     │          │         │              │      │              │
     │ x86_64   │         │ x86_64/ARM64 │      │ x86_64 + IPMI│
     │ No RT    │         │ PREEMPT_RT   │      │ PREEMPT_RT   │
     │ No iso   │         │ isolcpus     │      │ isolcpus     │
     │ No redun.│         │ software RAID│      │ hardware RAID│
     └──────────┘         └──────────────┘      └──────────────┘
```

---

## 2. Minimum Profile (Development/Prototype Validation)

### 2.1 Whole-Machine Specifications

| Component | Specification | Notes |
|------|------|------|
| **CPU** | x86_64, 4 cores, 2.0 GHz | No AVX2 required, no specific microarchitecture |
| **Memory** | 8 GB RAM | Can run 6 modules + development tools concurrently |
| **Disk** | 256 GB SSD | Operating system + logs + cache |
| **Network** | 1 GbE | Inter-module UDS + external communication |
| **GPU** | Integrated graphics | Panel's Tauri needs basic GPU acceleration |

### 2.2 Operating System

| Item | Version |
|------|------|
| **Linux distribution** | Ubuntu 22.04 LTS / Debian 12 |
| **Kernel version** | 6.1+ (generic) |
| **RT kernel** | Not required |
| **Container** | Docker CE 24+ |

### 2.3 Software Dependencies

```
# Minimum-profile detection script
# Prints "OK" on success, "FAIL: <reason>" on failure

echo "=== CPU ==="
nproc --all | awk '{print "CPU cores: " $1}'
grep -c "^processor" /proc/cpuinfo | awk '{if ($1 >= 4) print "OK"; else print "FAIL: <4 cores"}'

echo "=== Memory ==="
free -g | awk '/^Mem:/{if ($2 >= 8) print "OK ("$2"GB)"; else print "FAIL: <8GB RAM"}'

echo "=== Disk ==="
df -BG / | awk 'NR==2{if ($4+0 >= 256) print "OK ("$4"GB free)"; else print "FAIL: <256GB free"}'

echo "=== Docker ==="
docker --version && echo "OK" || echo "FAIL: Docker not installed"
```

### 2.4 Applicable Scenarios

- Developers run Agent / Panel / Gateway on a local laptop for functional debugging
- Runtime runs in `SCHED_OTHER` mode (no RT guarantee, logic correctness only)
- Single machine, single instance, no redundancy

---

## 3. Recommended Profile (Pre-production/Integration Test)

### 3.1 Whole-Machine Specifications

| Component | Specification | Notes |
|------|------|------|
| **CPU** | x86_64, 8 cores, 2.5 GHz, AVX2 support | Reserve 2 cores for Runtime isolation |
| **Memory** | 32 GB RAM | Runtime exclusively holds 4 GB (mlockall) |
| **Disk** | 512 GB NVMe SSD | Logs retained 30 days in local cache |
| **Network** | 2 x 1 GbE (bonding) | Redundant external communication |
| **GPU** | Discrete GPU (Intel Arc / NVIDIA T400) | High-resolution HMI rendering for Panel |

### 3.2 Operating System

| Item | Version |
|------|------|
| **Linux distribution** | Ubuntu 24.04 LTS / Debian 12 |
| **Kernel version** | 6.8+ (PREEMPT_RT) |
| **RT kernel** | Required (`linux-image-rt-*`) |
| **Container** | Docker CE 24+ or Podman 4+ |

### 3.3 Kernel Configuration Requirements

```
# Recommended-profile kernel detection script
# Verify PREEMPT_RT is enabled and CPU isolation is active

echo "=== PREEMPT_RT ==="
zcat /proc/config.gz 2>/dev/null || cat /boot/config-$(uname -r) | \
  grep -q "CONFIG_PREEMPT_RT=y" && echo "OK" || echo "FAIL: CONFIG_PREEMPT_RT not enabled"

echo "=== Kernel cmdline ==="
cat /proc/cmdline | grep -q "isolcpus" && echo "OK (isolcpus active)" || \
  echo "WARN: isolcpus not set, Runtime RT thread may be interrupted"

echo "=== CPU isolation (reserved for Runtime) ==="
# Verify that at least 2 cores are isolated for Runtime
cat /proc/cmdline | grep -oP "isolcpus=\K[0-9,-]+" | tr ',' '\n' | \
  tr '-' ' ' | awk '{count += $2-$1+1} END{print "Isolated cores: " count; if (count >= 2) print "OK"; else print "FAIL: <2 isolated cores"}'

echo "=== Memory locking limit ==="
ulimit -l | awk '{if ($1 >= 4194304) print "OK ("$1" KB)"; else print "FAIL: mlock limit < 4GB"}'

echo "=== Hugepages ==="
cat /proc/meminfo | grep -q "HugePages_Total:.*[1-9]" && echo "OK" || \
  echo "WARN: 2MB hugepages not configured, THP may cause latency spikes"
```

### 3.4 Kernel Parameters

```ini
# /etc/sysctl.d/99-opendiads.conf — recommended-profile kernel parameters

# Reduce interrupt coalescing latency
net.core.rps_sock_flow_entries = 32768

# Disable NUMA balancing (avoid migrating RT threads across NUMA nodes)
kernel.numa_balancing = 0

# Reduce RCU wakeup frequency
kernel.nmi_watchdog = 0

# Raise the process maximum mlock limit
vm.max_map_count = 1048576

# Disable THP (transparent huge pages -> unpredictable latency)
# A more extreme option: echo never > /sys/kernel/mm/transparent_hugepage/enabled
# Phase 2 evaluates whether to disable it
```

### 3.5 Applicable Scenarios

- Integration test environment, running all 6 modules
- Runtime runs in PREEMPT_RT mode, validating cycle determinism
- Simulates the load of 50+ Signal / 10+ StreamChannel / 5+ RPC
- Single machine, single instance, no redundancy

---

## 4. Certified Profile (Production Deployment — donor Linux host reference; not an OpenDIADS target fitness/safety certification claim)

### 4.1 Whole-Machine Specifications

| Component | Specification | Notes |
|------|------|------|
| **CPU** | x86_64, 12 cores+, 3.0 GHz, AVX-512 or ARM64 Neoverse N2 | 4 cores isolated for Runtime (SCHED_FIFO) |
| **Memory** | 64 GB RAM (ECC, optional) | Runtime exclusively holds 8 GB (mlockall + hugepages) |
| **Disk** | 1 TB NVMe SSD (hardware RAID1) | Logs retained 90 days + full configuration backup |
| **Network** | 2 x 10 GbE (bonding active-backup) | Device communication + external communication on separate network segments |
| **GPU** | Half-height professional GPU (NVIDIA T1000 / Intel Arc A310) | Panel multi-screen HMI + optional GPU compute |
| **IPMI** | Dedicated management port | Remote reboot/SOL/kernel dump |

### 4.2 Operating System

| Item | Version |
|------|------|
| **Linux distribution** | Ubuntu 24.04 LTS or Rocky Linux 9 |
| **Kernel version** | 6.8+ (PREEMPT_RT, officially maintained RT branch) |
| **RT kernel** | Required, and verified with `cyclictest` |
| **Container** | Podman 4+ (rootless, avoids the latency introduced by dockerd) |

### 4.3 Hardware Bill of Materials Reference

| Component | Recommended model | Rationale |
|------|---------|------|
| **Industrial PC** | Advantech IPC-610 / Siemens IPC427E | Industrial-grade wide temperature, vibration resistance, long-term supply |
| **CPU** | Intel Core i5-13500 / AMD Ryzen 5 PRO 7645 | Adequate single-core performance + enough cores |
| **Memory** | Samsung DDR5 4800 ECC | ECC prevents memory bit flips from affecting RT determinism |
| **Disk** | Samsung 990 PRO 1TB (RAID1) | Low NVMe latency, RAID1 redundancy |
| **NIC** | Intel X710-DA2 (10GbE) | Native Linux driver, SR-IOV support |

### 4.4 Certification Test Suite

The following tests must pass before production deployment:

```
# 1. cyclictest — confirm RT latency ≤ 50μs (p99)
cyclictest --mlockall --smp --priority=99 --interval=1000 --distance=0 \
  --duration=24h --json=cyclictest-report.json

# Pass criteria: p99 latency < 50μs, max latency < 150μs

# 2. stress-ng — confirm CPU isolation is effective
# Apply load on non-isolated cores, observe that RT threads on isolated cores are unaffected
stress-ng --cpu 4 --io 2 --vm 2 --hdd 1 --timeout 300s &
cyclictest --mlockall --smp --priority=99 --interval=1000 --duration=300s \
  --json=stress-cyclictest.json

# Pass criteria: jitter increase on isolated cores < 10μs

# 3. fio — confirm disk IO does not block RT threads
fio --name=randwrite --ioengine=libaio --direct=1 --bs=4k --rw=randwrite \
  --size=1G --numjobs=4 --runtime=60s --group_reporting

# Pass criteria: no deadline miss on controller Signal during the test

# 4. netperf — confirm network interrupts do not affect RT latency
# Initiate a netperf TCP stream on non-isolated cores, observe RT latency
netperf -H 10.0.0.2 -t TCP_STREAM -l 60 &
cyclictest --mlockall --smp --priority=99 --interval=1000 --duration=60s \
  --json=netperf-cyclictest.json

# Pass criteria: jitter increase on isolated cores < 20μs
```

### 4.5 Applicable Scenarios

- 7x24 production operation, Runtime runs at SCHED_FIFO priority 99
- 200+ Signal / 50+ StreamChannel / 20+ RPC concurrent
- Supports 1:1 redundancy (Agent hot standby + Runtime active/standby failover)
- Dual-network redundancy + hardware RAID

---

## 5. Per-Module Independent Requirements

### 5.1 Runtime

| Item | Minimum | Recommended | Certified |
|------|------|------|------|
| **CPU cores** | 1 (no isolation) | 2 (isolcpus) | 4 (isolcpus, 2 for RT, 2 for non-RT callbacks) |
| **Memory** | 512 MB RSS | 2 GB (mlockall) | 8 GB (mlockall + hugepages) |
| **Disk** | 1 GB | 10 GB | 50 GB (logs + core dump) |
| **RT kernel** | Not required | PREEMPT_RT | PREEMPT_RT + certification tests |
| **mlockall** | Not required | Required | Required |
| **SCHED_FIFO** | Not required | Priority 90 | Priority 99 |

### 5.2 Agent

| Item | Minimum | Recommended | Certified |
|------|------|------|------|
| **CPU cores** | 0.5 (shared) | 1 | 2 (1 each for active/standby) |
| **Memory** | 256 MB | 512 MB | 1 GB |
| **Disk** | 512 MB | 5 GB | 20 GB |
| **Redundancy** | None | None | systemd watchdog + hot standby |

### 5.3 Panel

| Item | Minimum | Recommended | Certified |
|------|------|------|------|
| **CPU cores** | 1 (shared) | 2 | 2 |
| **Memory** | 1 GB | 4 GB | 8 GB |
| **GPU** | Integrated graphics | Discrete GPU | Professional GPU |
| **Display** | 1920x1080 | 1920x1080 x2 | 3840x2160 x2 |
| **Disk** | 1 GB | 5 GB | 10 GB |

### 5.4 Gateway

| Item | Minimum | Recommended | Certified |
|------|------|------|------|
| **CPU cores** | 0.5 (shared) | 1 | 2 |
| **Memory** | 256 MB | 1 GB | 4 GB |
| **Network** | 1 GbE | 1 GbE | 2 x 10 GbE (bonding) |
| **Disk** | 512 MB | 2 GB | 10 GB (cache queue) |

### 5.5 Remote

| Item | Minimum | Recommended | Certified |
|------|------|------|------|
| **CPU cores** | 0.5 (shared) | 1 | 1 |
| **Memory** | 256 MB | 512 MB | 1 GB |
| **GPU** | Integrated | Integrated | Discrete (encode offload) |
| **Network** | 1 GbE | 1 GbE | 1 GbE |

### 5.6 Edge

| Item | Minimum | Recommended | Certified |
|------|------|------|------|
| **CPU cores** | 0.5 (shared) | 1 | 1 |
| **Memory** | 128 MB | 256 MB | 512 MB |
| **Disk** | 1 GB | 10 GB | 50 GB (local cache) |
| **Network** | 1 GbE | 1 GbE | 1 GbE (dedicated port) |

---

## 6. PREEMPT_RT Enablement Checklist

### 6.1 Installation

```bash
# Ubuntu 24.04 LTS — install the PREEMPT_RT kernel
sudo apt install linux-image-rt-$(uname -r | cut -d- -f1 | cut -d. -f1-2)-generic

# Verify the installation succeeded
uname -a | grep -q "PREEMPT_RT" && echo "OK: PREEMPT_RT kernel running" \
  || echo "FAIL: Booted with non-RT kernel"

# Switch to the RT kernel
# Edit /etc/default/grub: GRUB_DEFAULT="Advanced options for Ubuntu>Ubuntu, with Linux 6.8.xx-rt"
sudo update-grub && sudo reboot
```

### 6.2 Configuration Checklist

```
[ ] PREEMPT_RT kernel installed and running
    → `uname -a` output contains "PREEMPT_RT"

[ ] isolcpus configured
    → `cat /proc/cmdline` contains "isolcpus=2,3" (or similar value)
    → Isolated cores run no user-space process scheduling after system boot

[ ] RCU callbacks migrated off isolated cores
    → `cat /sys/devices/system/cpu/isolated` shows the list of isolated cores
    → `echo f > /sys/bus/workqueue/devices/writeback/cpumask`(mask for isolated cores)

[ ] Interrupt affinity configured
    → Redirect all device interrupts to non-isolated cores
    → `echo 3 > /proc/irq/<IRQ>/smp_affinity` (core 0-1, non-isolated)

[ ] mlockall limit raised
    → `ulimit -l` ≥ 4194304 (4 GB)
    → or configure `/etc/security/limits.conf`: `@rtgroup soft memlock unlimited`

[ ] Transparent huge pages disabled
    → `cat /sys/kernel/mm/transparent_hugepage/enabled` prints "[always] madvise never"
    → or `echo never > /sys/kernel/mm/transparent_hugepage/enabled`

[ ] NMI watchdog disabled
    → `cat /proc/sys/kernel/nmi_watchdog` prints "0"

[ ] cyclictest passed (24h, p99 < 50μs)
    → see §4.4 Certification Test Suite

[ ] CPU frequency governor set to performance
    → `cat /sys/devices/system/cpu/cpu*/cpufreq/scaling_governor` all print "performance"
```

### 6.3 Common Issues

| Problem | Symptom | Solution |
|------|------|------|
| **Max wait-time spikes** | cyclictest occasionally jumps to 200μs+ | Check ACPI wakeups (`cat /proc/acpi/wakeup`), disable unnecessary USB wakeups |
| **THP latency** | Periodic latency spikes (once every 60s) | Confirm transparent huge pages are disabled; the THP compact background thread is a common latency source |
| **SMT interference** | Isolated cores disturbed by sibling threads | Also isolate sibling threads in isolcpus, or disable SMT via `/sys/devices/system/cpu/cpuX/online` |
| **NVMe IRQ** | RT latency increases under high disk IO | Set NVMe IRQ affinity to the non-isolated core mask |
| **Docker bridge** | Container network operations cause latency | Use `--network=host` or macvlan, avoiding the iptables rules of the Docker bridge |

---

## 7. Kernel Version Compatibility

| Runtime version | Minimum kernel | Recommended kernel | Notes |
|-------------|---------|---------|------|
| **Phase 1 (v0.1.0-dev)** | 6.1 (generic) | 6.8+ (generic) | No RT requirement, logic validation only |
| **Phase 2 (v0.1.0-alpha)** | 6.8 (PREEMPT_RT) | 6.8+ (PREEMPT_RT) | Introduces RT testing, requires cyclictest |
| **Phase 3 (v0.1.0-beta)** | 6.8 (PREEMPT_RT) | 6.12+ (PREEMPT_RT) | Production deployment, requires an LTS RT kernel |
| **v1.0.0** | 6.8 LTS (PREEMPT_RT) | Latest LTS RT | Long-term support kernel |

### Kernel Feature Dependencies

| Kernel feature | Dependent module | Minimum version | Rationale |
|---------|---------|---------|---------|
| `CONFIG_PREEMPT_RT` | Runtime | 6.8 (RT) | SCHED_FIFO determinism |
| `CONFIG_CPUSETS` | Runtime | 6.1 | `isolcpus` + `cpuset` control |
| `CONFIG_HUGETLB_PAGE` | Runtime | 6.1 | 2MB hugepages reduce TLB misses |
| `CONFIG_NUMA_BALANCING` | All modules | 6.1 | Disabled (on by default, affects RT) |
| `CONFIG_IOMMU_DEFAULT_DMA_LAZY` | Runtime | 6.8 | Reduces IOMMU latency |
| `CONFIG_VDPA` | Gateway | 6.1 | High-performance virtio networking |

---

## 8. Related Documents

- `docs/architecture.md` §2 Runtime suite — Runtime module overview and process responsibility matrix
- `docs/architecture.md` §12 Multi-instance isolation — hardware isolation and CPU pinning strategy
- `docs/modules/hal/thread-scheduling-design.md` — RT thread scheduling model
- `docs/modules/hal/latency-validation.md` — latency validation methodology
- `docs/modules/hal/rt-memory-and-scheduling.md` — RT memory management
- `docs/modules/runtime/observability-design.md` — monitoring hardware health through metrics
- `the donor's p0-milestone-roadmap (not ported; donor-only reference)` — RT validation in the M2/M3 milestones