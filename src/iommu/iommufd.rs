//! Linux iommufd interface abstractions for I/O address-space management.

// Linux IOMMUFD context ownership.

#[cfg(target_os = "linux")]
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

/// Represents an open Linux IOMMUFD context.
///
/// The file descriptor is owned by this structure and is closed
/// automatically when the structure is dropped.
///
/// This type only represents ownership of the IOMMUFD context. It does
/// not create an I/O address space, attach a device, or establish DMA
/// mappings.
#[cfg(target_os = "linux")]
#[derive(Debug)]
pub struct IommuContext {
    fd: OwnedFd,
}

#[cfg(target_os = "linux")]
impl IommuContext {
    /// Creates an IOMMUFD context from an owned file descriptor.
    ///
    /// The caller must obtain this descriptor through a valid Linux
    /// IOMMUFD procedure, such as opening `/dev/iommu`.
    pub(crate) fn from_owned_fd(fd: OwnedFd) -> Self {
        Self { fd }
    }
}

#[cfg(target_os = "linux")]
impl AsFd for IommuContext {
    fn as_fd(&self) -> BorrowedFd<'_> {
        self.fd.as_fd()
    }
}

