# OpenDIADS HAL Phased Implementation Roadmap

> Provenance: reference-port from the donor corpus (see `PROVENANCE.md`); donor design, not an OpenDIADS ruling surface.


> Split from docs/hal-detailed-design.md (2026-07-15)

## 14. Phased Implementation Roadmap

| Phase | Milestone | Validation |
|------|--------|---------|
| **Phase 1** | Extend the type system to 14 types, update FlatBuffers schema | Serialization/deserialization unit tests cover all types |
| **Phase 2** | Implement Signal primitive (InProcess + UDS transport) | Two Components exchange Pin values via Signal, latency < 10μs |
| **Phase 3** | Implement StreamChannel primitive + three QueuePolicies | Producer 10MB/s → consumer without frame drops |
| **Phase 4** | Implement RPC primitive (timeout, idempotency) | loadComponent → configureComponent → activateComponent flow |
| **Phase 5** | Port LinuxCNC motion planner to validate the Signal model | 6-axis trajectory published via Signal, completed within the RT cycle |
| **Phase 6** | Port OpenPLC IEC runtime to validate Array + Blob | Ladder scan-cycle I/O transported via Array\<S32\> |
| **Phase 7** | Port ROS2 node to validate the three primitives working together | topic + service all communicate through OpenDIADS HAL |
| **Phase 8** | Port dora-rs operator to validate StreamChannel high throughput | 2MB/frame camera stream transferred zero-copy |

---