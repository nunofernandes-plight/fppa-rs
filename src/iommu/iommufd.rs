
//! Linux iommufd interface abstractions for I/O address-space management.

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
use crate::error::{FppaError, FppaResult};

#[cfg(target_os = "linux")]
use std::os::fd::{AsFd, BorrowedFd, OwnedFd};

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
use std::num::NonZeroU32;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
use std::os::fd::AsRawFd;

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
use std::os::raw::{c_int, c_ulong};

/// Linux IOMMUFD IOAS allocation ioctl.
///
/// These request values use the Linux x86-64 `_IO` ioctl encoding.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const IOMMU_IOAS_ALLOC: c_ulong = 0x3b81;

/// Linux IOMMUFD object destruction ioctl.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const IOMMU_DESTROY: c_ulong = 0x3b80;

/// Represents an open Linux IOMMUFD context.
///
/// The file descriptor is owned by this structure and is closed
/// automatically when the structure is dropped.
///
/// An IOMMUFD context can contain multiple IOAS objects.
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

/// IOMMUFD IOAS allocation request structure.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[repr(C)]
struct IoasAllocRequest {
    size: u32,
    flags: u32,
    out_ioas_id: u32,
}

/// IOMMUFD object destruction request structure.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[repr(C)]
struct IommuDestroyRequest {
    size: u32,
    id: u32,
}

/// Represents a kernel-allocated I/O Address Space.
///
/// The IOAS is identified by an ID returned by the IOMMUFD kernel API.
/// It is associated with the IOMMUFD context from which it was allocated.
///
/// The IOAS is destroyed automatically when this structure is dropped.
/// Call `destroy()` explicitly when the caller needs to observe errors.
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[derive(Debug)]
pub(crate) struct IoAddressSpace<'context> {
    context: &'context IommuContext,
    id: Option<NonZeroU32>,
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
impl IommuContext {
    /// Allocates a new I/O Address Space through IOMMUFD.
    ///
    /// The returned object borrows this context, ensuring that the
    /// context remains alive for the lifetime of the IOAS handle.
    pub(crate) fn create_ioas(&self) -> FppaResult<IoAddressSpace<'_>> {
        let mut request = IoasAllocRequest {
            size: std::mem::size_of::<IoasAllocRequest>() as u32,
            flags: 0,
            out_ioas_id: 0,
        };

        // SAFETY:
        // - The file descriptor belongs to this live IOMMUFD context.
        // - The request has the layout defined by the Linux IOMMUFD UAPI.
        // - The kernel writes the returned IOAS ID into out_ioas_id.
        let result = unsafe {
            ioctl(
                self.as_fd().as_raw_fd(),
                IOMMU_IOAS_ALLOC,
                &mut request,
            )
        };

        if result < 0 {
            return Err(FppaError::Io(std::io::Error::last_os_error()));
        }

        let id = NonZeroU32::new(request.out_ioas_id).ok_or_else(|| {
            FppaError::InvalidState(
                "IOMMUFD returned an invalid IOAS identifier".to_string(),
            )
        })?;

        Ok(IoAddressSpace {
            context: self,
            id: Some(id),
        })
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
impl IoAddressSpace<'_> {
    /// Returns the kernel-assigned IOAS identifier.
    pub(crate) fn id(&self) -> u32 {
        self.id
            .expect("IOAS identifier is unavailable after destruction")
            .get()
    }

    /// Destroys this IOAS through the IOMMUFD kernel API.
    ///
    /// If destruction fails, the identifier is retained so that
    /// destruction can be retried.
    pub(crate) fn destroy(&mut self) -> FppaResult<()> {
        let Some(id) = self.id else {
            return Ok(());
        };

        let mut request = IommuDestroyRequest {
            size: std::mem::size_of::<IommuDestroyRequest>() as u32,
            id: id.get(),
        };

        // SAFETY:
        // - The borrowed context is still alive.
        // - The IOAS identifier was returned by IOMMU_IOAS_ALLOC.
        // - The request matches the Linux IOMMUFD UAPI structure.
        let result = unsafe {
            ioctl(
                self.context.as_fd().as_raw_fd(),
                IOMMU_DESTROY,
                &mut request,
            )
        };

        if result < 0 {
            return Err(FppaError::Io(std::io::Error::last_os_error()));
        }

        self.id = None;
        Ok(())
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
impl Drop for IoAddressSpace<'_> {
    fn drop(&mut self) {
        // Drop cannot return an error. Call destroy() explicitly when
        // the caller needs to handle a kernel destruction failure.
        let _ = self.destroy();
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
unsafe extern "C" {
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
}


