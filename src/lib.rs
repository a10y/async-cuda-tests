mod device;
pub mod error;
pub mod stream;

use cpp::cpp;

cpp! {{
    #include <cstdint>
}}

cpp! {{
    #include <cuda_runtime.h>
}}
