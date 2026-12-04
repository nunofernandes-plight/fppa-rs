# fppa-rs
### Rust Userspace Infrastructure for Programmable Photonic Hardware

`fppa-rs` is an experimental Rust systems-software project exploring the development of a userspace runtime for programmable photonic hardware, with an initial architectural focus on PCIe device access.

The project investigates how established Linux mechanisms—including VFIO, IOMMU, DMA and memory-mapped I/O (MMIO)—can be organized into a safe, modular and reusable Rust infrastructure for controlling Field Programmable Photonic Arrays (FPPAs).

**Project status:** Early development / architectural foundation  
**Package version:** `0.1.0`  
**Initial release marker:** `v0.1.0-alpha.1`  
**License:** Apache-2.0

---

## 1. Project Motivation

The project originated from an investigation into high-radix programmable optical switching and the software infrastructure needed to control large programmable photonic systems.

Programmable photonic integrated circuits can provide configurable optical functionality through networks of photonic elements, waveguides and control mechanisms. As these systems become increasingly complex, their operation requires more than the photonic hardware itself.

They also require software capable of configuring, communicating with, monitoring and managing the underlying device.

This creates an important systems-engineering challenge:

**How can we build a reliable, efficient and maintainable software infrastructure between a host computer and programmable photonic hardware?**

The `fppa-rs` project approaches this question from the host-side systems-programming perspective.

Its initial direction is to investigate a PCIe-based device-access architecture, using Rust to establish clear abstractions around hardware resources, memory management and device interaction.

The actual host interface and device-specific requirements remain subject to confirmation against authoritative hardware documentation.

---

## 2. Project Objectives

The principal objectives are:

- Establish a modular Rust architecture for programmable photonic hardware infrastructure.
- Investigate userspace PCIe device access through Linux VFIO.
- Develop an abstraction for IOMMU-based device DMA address translation.
- Establish the foundations for DMA memory management and transfer descriptors.
- Develop PCIe BAR and MMIO abstractions.
- Introduce an FPPA-specific hardware abstraction layer.
- Encapsulate hardware-facing unsafe operations behind carefully designed interfaces.
- Establish a foundation for future hardware integration, testing and performance evaluation.

The long-term objective is to provide a reusable software infrastructure that can support the development of host-side control systems for programmable photonic devices.

---

## 3. Proposed System Architecture

The architecture separates application-level photonic control from the operating-system and hardware-access mechanisms.

```text
              Host Application
                     |
                     v
             FPPA Control Layer
                     |
          +----------+----------+
          |                     |
          v                     v
       MMIO                   DMA
    Control Path           Data Path
          |                     |
          v                     v
      PCIe BARs             DMA Memory
          |                     |
          |                  IOMMU
          |                     |
          +----------+----------+
                     |
                     v
                    VFIO
                     |
                     v
                PCIe Interface
                     |
                     v
              FPPA Hardware
```

This diagram represents the intended architecture, not a currently operational hardware implementation.

The software is organized into several principal modules.

### 3.1 VFIO — Userspace Device Access

The `vfio/` module establishes the Linux-specific device-access abstraction.

VFIO (Virtual Function I/O) provides mechanisms for userspace access to appropriately isolated devices.

The intended responsibilities include:

- Device access and ownership.
- Device and region management.
- PCIe region discovery.
- Interrupt infrastructure.

**Current implementation:** A Linux-gated `VfioDevice` abstraction owns a file descriptor through Rust's `OwnedFd` type.

Device discovery, opening and operational VFIO management have not yet been implemented.

### 3.2 IOMMU — Device Memory Address Translation

The `iommu/` module establishes the architectural separation between host memory and device-visible DMA addresses.

The project intends to investigate two Linux implementation paths:

- Legacy VFIO container/group-based interfaces.
- The newer IOMMUFD interface.

An important distinction is maintained between:

```text
CPU Virtual Address
        !=
Physical Address
        !=
I/O Virtual Address (IOVA)
```

A device must use an address established through the appropriate DMA mapping mechanism. A CPU pointer must never simply be assumed to be a valid device-visible address.

**Current implementation:** Module boundaries for IOMMUFD and legacy VFIO are present. Operational IOMMU contexts and DMA mappings remain future work.

### 3.3 DMA — Direct Memory Access

The `dma/` module establishes the software abstractions for managing DMA-related resources and transfer operations.

The intended development includes:

- DMA-capable memory allocation.
- Transfer descriptors.
- Ring-buffer management.
- Host/device ownership protocols.
- Synchronization and completion handling.

The longer-term objective is to investigate zero-copy data movement where supported by the target hardware and its DMA interface.

**Current implementation:** Allocation metadata, transfer descriptors and a bounded software-managed circular queue are present.

These structures do not allocate DMA-capable memory, establish IOMMU mappings or submit hardware transfers.

### 3.4 MMIO — Memory-Mapped I/O

The `mmio/` module establishes the abstraction for PCIe Base Address Register (BAR) regions.

The intended responsibilities include:

- BAR discovery and mapping.
- Register reads and writes.
- Access-range validation.
- Device control and status operations.

**Current implementation:** `BarRegion` represents BAR metadata and validates access ranges.

Actual BAR mapping and hardware register access have not yet been implemented.

### 3.5 Hardware — FPPA Abstraction

The `hardware/` module contains the device-specific abstraction.

Its purpose is to separate FPPA-level operations from the lower-level PCIe, memory and operating-system mechanisms.

The intended future responsibilities include:

- Device initialization.
- Hardware configuration.
- Device status management.
- DMA ring configuration.
- Hardware-specific commands and operations.

**Current implementation:** `FppaDeviceConfig`, `FppaDeviceState` and `FppaDevice` provide the initial configuration and lifecycle abstractions.

Actual hardware initialization and control remain future work.

---

## 4. Why Rust?

The original investigation considered C++20 and Rust for low-level interaction with programmable photonic hardware.

Both languages provide powerful systems-programming capabilities. Rust offers an especially useful approach to managing resources and lifetimes around hardware-facing operations.

The project aims to use Rust's ownership model to make resource management explicit and to constrain unsafe operations to small, well-defined boundaries.

The intended programming model is:

```text
             Application
                  |
                  v
              Safe Rust
                  |
                  v
       Encapsulated Unsafe Boundary
                  |
                  v
        Operating-System Interfaces
                  |
                  v
          PCIe / Memory / DMA
                  |
                  v
            FPPA Hardware
```

Hardware-facing software inevitably requires careful consideration of unsafe operations.

The goal is not to eliminate `unsafe`, but to isolate, document and validate it.

Each hardware-facing operation must account for:

1. **Pointer validity:** Why is the memory address valid?
2. **Ownership:** Who owns the resource?
3. **Lifetime:** How long may the device access it?
4. **Address space:** Is the address a CPU virtual address, physical address or IOVA?
5. **Synchronization:** What prevents unsafe CPU/device access conflicts?

These principles will guide the implementation as the project progresses towards real hardware integration.

---

## 5. Current Repository Structure

The current repository is organized as follows:

```text
fppa-rs/
|
+-- Cargo.toml
+-- Cargo.lock
|
+-- src/
    |
    +-- main.rs
    +-- lib.rs
    +-- error.rs
    |
    +-- vfio/
    |   +-- mod.rs
    |   +-- device.rs
    |   +-- region.rs
    |   +-- irq.rs
    |
    +-- iommu/
    |   +-- mod.rs
    |   +-- iommufd.rs
    |   +-- legacy_vfio.rs
    |
    +-- dma/
    |   +-- mod.rs
    |   +-- allocation.rs
    |   +-- descriptor.rs
    |   +-- ring.rs
    |
    +-- mmio/
    |   +-- mod.rs
    |   +-- bar.rs
    |
    +-- hardware/
        +-- mod.rs
        +-- fppa.rs
```

The `lib.rs` file exposes the reusable library modules, while `main.rs` currently provides a minimal executable entry point.

The common error model is defined in `error.rs`, using `FppaError` and `FppaResult` for consistent error reporting.

---

## 6. Development Status

The project is currently in its early architectural and experimental stage.

The following foundations have been introduced:

| Component | Current status |
|---|---|
| Rust project and library structure | Implemented |
| Common error model | Implemented |
| VFIO device-handle abstraction | Initial implementation |
| IOMMUFD module structure | Initial scaffolding |
| Legacy VFIO module structure | Initial scaffolding |
| DMA allocation metadata | Implemented |
| DMA transfer descriptors | Implemented |
| Software DMA ring | Implemented |
| PCIe BAR metadata and range validation | Implemented |
| FPPA configuration and lifecycle state | Initial implementation |
| Actual PCIe device access | Not implemented |
| Actual IOMMU mapping | Not implemented |
| DMA memory allocation and transfers | Not implemented |
| BAR mapping and register access | Not implemented |
| FPPA hardware initialization | Not implemented |
| Physical hardware validation | Not performed |

The existing abstractions and tests provide a starting point for further development. They do not constitute a validated PCIe driver or an operational FPPA control runtime.

---

## 7. Development Roadmap

Development will proceed incrementally, with each stage establishing the necessary interfaces and invariants before moving to the next hardware-facing layer.

### Phase 1 — Software Foundation

- [x] Establish Rust project structure.
- [x] Define module boundaries.
- [x] Introduce common error handling.
- [x] Establish initial device configuration and lifecycle abstractions.
- [x] Introduce initial unit tests.

### Phase 2 — PCIe and VFIO

- [ ] Investigate the target device-access interface.
- [ ] Implement VFIO device acquisition.
- [ ] Implement device and region discovery.
- [ ] Develop PCIe BAR mapping.
- [ ] Establish interrupt handling.

### Phase 3 — IOMMU

- [ ] Define the DMA mapping abstraction.
- [ ] Implement legacy VFIO mapping support.
- [ ] Investigate and implement IOMMUFD support.
- [ ] Establish IOVA management.
- [ ] Implement mapping and unmapping lifecycles.

### Phase 4 — DMA Infrastructure

- [ ] Implement DMA-capable memory allocation.
- [ ] Define hardware-compatible descriptors.
- [ ] Develop the DMA ring implementation.
- [ ] Establish host/device ownership protocols.
- [ ] Implement synchronization and completion handling.

### Phase 5 — FPPA Hardware Abstraction

- [ ] Establish the device resource-ownership model.
- [ ] Define the initialization interface.
- [ ] Implement device-specific initialization.
- [ ] Develop the hardware command and status model.
- [ ] Integrate DMA and MMIO operations.

### Phase 6 — Testing and Hardware Integration

- [ ] Expand unit and integration testing.
- [ ] Develop a mock hardware environment.
- [ ] Test DMA and ring-buffer behavior.
- [ ] Validate error handling and resource cleanup.
- [ ] Perform hardware-in-the-loop testing.
- [ ] Evaluate performance and reliability.

The precise implementation sequence will depend on the target hardware documentation and the available Linux device-access mechanisms.

---

## 8. Hardware Documentation and Validation

An important next step is to establish the actual hardware interface and obtain authoritative technical documentation for the target programmable photonic platform.

The following details must be confirmed before implementing device-specific operations:

- Host interface and device-access mechanism.
- PCIe identification and configuration, if applicable.
- BAR layout and register definitions.
- DMA capabilities and descriptor formats.
- Interrupt and completion mechanisms.
- Device initialization and configuration procedures.
- Hardware-specific timing and synchronization requirements.

Until these details are established, hardware-specific register layouts, DMA protocols and operational behavior will remain explicitly unverified.

The project does not claim to reproduce or document the proprietary internal implementation of any commercial FPPA platform.

---

## 9. Development Environment and Testing

The project is being developed incrementally using Rust and Cargo.

Development of the hardware-independent software abstractions can proceed on Windows. Linux will be required for implementation and testing of Linux-specific VFIO and IOMMU functionality.

The intended validation approach includes:

```bash
cargo check
cargo test
```

These commands validate compilation and software tests; they do not establish that the software can communicate with physical photonic hardware.

Linux-specific testing and eventual hardware integration will be introduced as the relevant interfaces become available.

---

## 10. Project Vision

`fppa-rs` is an exploration of the systems-software infrastructure required to connect modern programming languages and programmable photonic hardware.

The project brings together several important areas of engineering:

- Programmable photonics.
- PCIe device interfaces.
- Linux userspace device access.
- IOMMU and DMA memory management.
- Memory-mapped hardware control.
- Rust systems programming.

The longer-term ambition is to develop a modular and reusable foundation for host-side interaction with programmable photonic devices.

The project will document its progress through incremental implementation milestones, architectural explanations and technical publications.

---

## License

This project is licensed under the **Apache License, Version 2.0**. See the `LICENSE` file for details.

## Repository

[https://github.com/nunofernandes-plight/fppa-rs](https://github.com/nunofernandes-plight/fppa-rs)

## Project Origin

`fppa-rs` began as an investigation into high-radix optical circuit switching and programmable photonic architectures.

It has since evolved into an exploration of the software infrastructure needed to manage and control programmable photonic hardware from a host computer.

**Building the software foundations for programmable photonics, one layer at a time.**

