//! DMA memory allocation and ownership abstractions.

use crate::error::{FppaError, FppaResult};

use std::alloc::{alloc_zeroed, dealloc, Layout};
use std::ptr::NonNull;

#[cfg(target_os = "linux")]
use std::ffi::c_int;

/// Describes and owns a DMA-capable host-memory allocation.
///
/// The allocation provides a stable CPU virtual address for its lifetime.
/// On Linux, its base address and allocated length are page-aligned.
///
/// This type does not itself establish an IOMMU mapping. An
/// `IoAddressSpace` must map the allocation before a PCIe device can
/// access it through an IOVA.
#[derive(Debug)]
pub struct DmaAllocation {
    /// Start of the allocated host-memory region.
    ptr: NonNull<u8>,

    /// Layout used to allocate and release the memory.
    layout: Layout,

    /// Requested usable size in bytes.
    size: usize,

    /// Actual allocated size in bytes.
    ///
    /// On Linux, this is rounded up to a system page-size multiple.
    allocation_size: usize,

    /// Alignment requested by the caller.
    alignment: usize,
}

impl DmaAllocation {
    /// Allocates zero-initialized host memory for a future DMA mapping.
    ///
    /// The size must be greater than zero.
    /// The alignment must be a non-zero power of two.
    ///
    /// On Linux, the allocation is also aligned to at least the
    /// system page size, and its allocated length is page-rounded.
    pub fn new(size: usize, alignment: usize) -> FppaResult<Self> {
        if size == 0 {
            return Err(FppaError::InvalidInput(
                "DMA allocation size must be greater than zero".to_string(),
            ));
        }

        if alignment == 0 || !alignment.is_power_of_two() {
            return Err(FppaError::InvalidInput(
                "DMA allocation alignment must be a non-zero power of two".to_string(),
            ));
        }

        let (allocation_size, effective_alignment) =
            Self::allocation_layout(size, alignment)?;

        let layout = Layout::from_size_align(
            allocation_size,
            effective_alignment,
        )
        .map_err(|_| {
            FppaError::InvalidInput(
                "DMA allocation size or alignment is too large".to_string(),
            )
        })?;

        // SAFETY:
        // - The layout has been validated by Layout::from_size_align.
        // - The returned allocation is owned by this DmaAllocation.
        // - Drop releases it using the same layout.
        let raw_ptr = unsafe { alloc_zeroed(layout) };

        let ptr = NonNull::new(raw_ptr).ok_or_else(|| {
            FppaError::Io(std::io::Error::new(
                std::io::ErrorKind::OutOfMemory,
                "Failed to allocate DMA host memory",
            ))
        })?;

        Ok(Self {
            ptr,
            layout,
            size,
            allocation_size,
            alignment,
        })
    }

    /// Calculates the allocation size and effective alignment.
    fn allocation_layout(
        size: usize,
        alignment: usize,
    ) -> FppaResult<(usize, usize)> {
        #[cfg(target_os = "linux")]
        {
            // SAFETY:
            // getpagesize() takes no arguments and returns the
            // system memory page size.
            let page_size = unsafe { getpagesize() };

            if page_size <= 0 {
                return Err(FppaError::InvalidState(
                    "Unable to determine the Linux memory page size".to_string(),
                ));
            }

            let page_size = page_size as usize;

            if !page_size.is_power_of_two() {
                return Err(FppaError::InvalidState(
                    "The Linux memory page size is not a power of two".to_string(),
                ));
            }

            let rounded_size = size
                .checked_add(page_size - 1)
                .map(|value| value & !(page_size - 1))
                .ok_or_else(|| {
                    FppaError::InvalidInput(
                        "DMA allocation size overflows the address space".to_string(),
                    )
                })?;

            let effective_alignment = alignment.max(page_size);

            Ok((rounded_size, effective_alignment))
        }

        #[cfg(not(target_os = "linux"))]
        {
            // Non-Linux builds support the allocation abstraction,
            // but do not provide Linux DMA or IOMMU functionality.
            Ok((size, alignment))
        }
    }

    /// Returns the requested usable allocation size in bytes.
    pub fn size(&self) -> usize {
        self.size
    }

    /// Returns the actual allocated size in bytes.
    ///
    /// On Linux, this includes any padding required for page alignment.
    pub fn allocation_size(&self) -> usize {
        self.allocation_size
    }

    /// Returns the alignment requested by the caller.
    pub fn alignment(&self) -> usize {
        self.alignment
    }

    /// Returns the CPU virtual address of the allocation.
    ///
    /// The address remains stable until this allocation is dropped.
    pub fn as_ptr(&self) -> *const u8 {
        self.ptr.as_ptr()
    }

    /// Returns a mutable raw pointer to the allocation.
    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.ptr.as_ptr()
    }

    /// Returns a shared slice over the requested usable memory.
    pub fn as_slice(&self) -> &[u8] {
        // SAFETY:
        // - ptr refers to a live allocation of at least allocation_size bytes.
        // - size does not exceed allocation_size.
        // - The allocation remains alive for the returned borrow.
        unsafe {
            std::slice::from_raw_parts(self.ptr.as_ptr(), self.size)
        }
    }

    /// Returns a mutable slice over the requested usable memory.
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        // SAFETY:
        // - ptr refers to a live allocation of at least allocation_size bytes.
        // - size does not exceed allocation_size.
        // - &mut self guarantees exclusive access through this API.
        unsafe {
            std::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.size)
        }
    }
}

impl Drop for DmaAllocation {
    fn drop(&mut self) {
        // SAFETY:
        // - ptr was allocated using this exact layout.
        // - This allocation is released exactly once by its owner.
        unsafe {
            dealloc(self.ptr.as_ptr(), self.layout);
        }
    }
}

#[cfg(target_os = "linux")]
unsafe extern "C" {
    fn getpagesize() -> c_int;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocation_rejects_zero_size() {
        assert!(DmaAllocation::new(0, 4096).is_err());
    }

    #[test]
    fn allocation_rejects_invalid_alignment() {
        assert!(DmaAllocation::new(1024, 0).is_err());
        assert!(DmaAllocation::new(1024, 3).is_err());
    }

    #[test]
    fn allocation_preserves_requested_size_and_alignment() {
        let allocation = DmaAllocation::new(1024, 64).unwrap();

        assert_eq!(allocation.size(), 1024);
        assert_eq!(allocation.alignment(), 64);
        assert!(allocation.allocation_size() >= allocation.size());

        assert_eq!(
            (allocation.as_ptr() as usize) % 64,
            0
        );
    }

    #[test]
    fn allocation_is_zero_initialized() {
        let allocation = DmaAllocation::new(1024, 64).unwrap();

        assert!(allocation.as_slice().iter().all(|byte| *byte == 0));
    }

    #[test]
    fn allocation_supports_mutable_memory_access() {
        let mut allocation = DmaAllocation::new(1024, 64).unwrap();

        allocation.as_mut_slice()[0] = 0xA5;

        assert_eq!(allocation.as_slice()[0], 0xA5);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn allocation_is_page_aligned() {
        // SAFETY:
        // getpagesize() takes no arguments and returns the system page size.
        let page_size = unsafe { getpagesize() } as usize;

        let allocation = DmaAllocation::new(1024, 64).unwrap();

        assert_eq!(
            (allocation.as_ptr() as usize) % page_size,
            0
        );

        assert_eq!(allocation.allocation_size() % page_size, 0);
    }
}


