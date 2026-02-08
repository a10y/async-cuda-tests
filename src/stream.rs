use crate::device::set_device_id;
use crate::error::Result;
use cpp::cpp;
use std::ffi;

/// A stream that operates over a cuda stream directly.
pub struct CudaStream {
    inner: *mut ffi::c_void,
}

impl CudaStream {
    /// Construct a new stream on the given device.
    ///
    /// The stream should not be shared between threads
    pub fn new(ordinal: usize) -> Result<Self> {
        set_device_id(ordinal as i32)?;

        // Allocate a new value here
        let mut ptr: *mut ffi::c_void = std::ptr::null_mut();
        let ptr_ptr = std::ptr::addr_of_mut!(ptr);

        set_device_id(0).expect("failed to set device ID to 0");

        let ret = cpp!(unsafe [ptr_ptr as "cudaStream_t*"] -> i32 as "cudaError_t" {
            return cudaStreamCreate(ptr_ptr);
        });

        assert_eq!(ret, 0, "cudaStreamCreate failed with error");

        Ok(Self { inner: ptr })
    }
}

impl Drop for CudaStream {
    fn drop(&mut self) {
        // SAFETY: the inner pointer is populated from a successful call to cudaStreamCreate only.
        let inner = unsafe { std::ptr::replace(&raw mut self.inner, std::ptr::null_mut()) };
        let result = cpp!(unsafe [inner as "cudaStream_t*"] -> i32 as "cudaError_t" {
            return cudaStreamDestroy(*inner);
        });
        assert_eq!(result, 0, "cudaStreamDestroy failed with error");
    }
}

#[cfg(test)]
mod tests {
    use crate::stream::CudaStream;
    use cpp::cpp;

    cpp! {{
        #include <cstdint>
        #include <iostream>

        constexpr int64_t NUMBER = 100;
    }}

    #[test]
    fn test_create_stream() {
        let stream = CudaStream::new(1);
        drop(stream);
    }
}
