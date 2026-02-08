use cpp::cpp;
use std::borrow::Cow;
use std::ffi;
use std::ffi::CStr;
use std::fmt::{Debug, Display, Formatter};

pub type Result<T, E = Error> = std::result::Result<T, E>;

pub struct Error {
    pub code: i32,
}

impl Error {
    fn name(&self) -> Cow<'static, str> {
        let code = self.code;
        let str_ptr = cpp!(unsafe [code as "int"] -> *const ffi::c_char as "const char*" {
            return cudaGetErrorName(static_cast<cudaError_t>(code));
        });

        assert!(!str_ptr.is_null(), "cudaGetErrorName returned null");

        // SAFETY: cudaGetErrorName returns valid memory pointer or null
        unsafe { CStr::from_ptr(str_ptr).to_string_lossy() }
    }

    /// Get the human-readable description of the error.
    fn description(&self) -> Cow<'static, str> {
        let code = self.code;
        let str_ptr = cpp!(unsafe [code as "int"] -> *const ffi::c_char as "const char*" {
            return cudaGetErrorString(static_cast<cudaError_t>(code));
        });

        assert!(!str_ptr.is_null(), "cudaGetErrorString returned nullptr");

        // SAFETY: cudaGetErrorString returns valid memory pointer or null
        unsafe { CStr::from_ptr(str_ptr).to_string_lossy() }
    }
}

impl Debug for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self)
    }
}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "CUDA Error ({}): {}", self.name(), self.description())
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        None
    }
}

/// Return the error, otherwise access it as a normal thing.
#[macro_export]
macro_rules! cuda_result {
    ($ret:expr, $value:expr) => {{
        if $ret != 0 {
            return Err($crate::error::Error { code: $ret });
        }

        Ok($value)
    }};
}
