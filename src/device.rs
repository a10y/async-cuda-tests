use crate::cuda_result;
use crate::error::Result;
use cpp::cpp;

pub fn set_device_id(device_id: i32) -> Result<()> {
    let result = cpp!(unsafe [device_id as "int32_t"] -> i32 as "int32_t" {
        return cudaSetDevice(device_id);
    });

    cuda_result!(result, ())
}
