> Split from docs/hal-detailed-design.md (2026-07-15)

# Latency Validation Methods

Latency claims are based on typical hardware and software conditions. They must be validated by the following methods before actual deployment:

```yaml
validation_methods:
  InProcess:
    tool: criterion bench
    metric: p50 / p95 / p99
    workload: 1M typed API publish/subscribe operations

  UDS:
    tool: linux-perf + Ftrace
    metric: p50 / p95 / p99 end-to-end latency
    workload: 256-byte FlatBuffers messages, 100K operations
    kernel: PREEMPT_RT

  Zenoh TCP:
    tool: tcpdump timestamp delta + zenoh ping benchmark
    metric: p50 / p95 / p99 RTT
    workload: 1KB–64KB messages, 1Gbps Ethernet

  Zenoh SHM:
    tool: criterion bench + rdtsc delta
    metric: CPU cycles from publish → subscriber callback
    workload: 4KB–64MB Blob, same physical host
```

**Principle**: latency numbers are design targets, not implementation guarantees. Validation results are written to the audit report.
