// Copyright (c) 2021-2027 Via Technology Ltd.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//    http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! `OpenCL` extensions that don't have external (OpenGL, D3D) dependencies.
//! See: [OpenCL Extension Specification](https://www.khronos.org/registry/OpenCL/specs/3.0-unified/html/OpenCL_Ext.html)

#![allow(unused_unsafe)]
#![allow(non_camel_case_types)]
#![allow(
    clippy::not_unsafe_ptr_arg_deref,
    clippy::wildcard_in_or_patterns,
    clippy::missing_safety_doc,
    clippy::too_many_arguments,
    clippy::uninit_vec
)]

pub use opencl_sys::*;

#[allow(unused_imports)]
use crate::error_codes::DLOPEN_FUNCTION_NOT_AVAILABLE;
#[allow(unused_imports)]
use crate::info_type::InfoType;
use crate::platform::get_extension_function_address_for_platform;
#[allow(unused_imports)]
use crate::{api_info_size, api_info_value, api_info_vector};
#[allow(unused_imports)]
use core::ffi::{c_char, c_int, c_void};
#[allow(unused_imports)]
use std::mem;
#[allow(unused_imports)]
use std::ptr;

#[macro_export]
macro_rules! cl_call_ext {
    ($platform:expr, $func:ident($($arg:expr),* $(,)?), $fn_type:ty) => {{
        if let Ok(ptr) = get_extension_function_address_for_platform($platform, stringify!($func)) {
            // Found the extension function pointer
            unsafe {
                let extension_function: $fn_type = std::mem::transmute(ptr);
                extension_function($($arg),*)
            }
        } else {
            // call the ICD function
            cl_call!($func($($arg),*))
        }
    }}
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
pub fn create_command_buffer_khr(
    platform: cl_platform_id,
    queues: &[cl_command_queue],
    properties: *const cl_command_buffer_properties_khr,
) -> Result<cl_command_buffer_khr, cl_int> {
    let mut status: cl_int = CL_INVALID_VALUE;
    let buffer = cl_call_ext!(
        platform,
        clCreateCommandBufferKHR(
            queues.len() as cl_uint,
            queues.as_ptr(),
            properties,
            &raw mut status,
        ),
        clCreateCommandBufferKHR_t
    );
    if CL_SUCCESS == status {
        Ok(buffer)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
pub fn finalize_command_buffer_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
) -> Result<(), cl_int> {
    let status: cl_int = unsafe {
        cl_call_ext!(
            platform,
            clFinalizeCommandBufferKHR(command_buffer),
            clFinalizeCommandBufferKHR_t
        )
    };
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
pub unsafe fn retain_command_buffer_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clRetainCommandBufferKHR(command_buffer),
        clRetainCommandBufferKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
pub unsafe fn release_command_buffer_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clReleaseCommandBufferKHR(command_buffer),
        clReleaseCommandBufferKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
pub unsafe fn enqueue_command_buffer_khr(
    platform: cl_platform_id,
    queues: &mut [cl_command_queue],
    command_buffer: cl_command_buffer_khr,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueCommandBufferKHR(
            queues.len() as cl_uint,
            queues.as_mut_ptr(),
            command_buffer,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueCommandBufferKHR_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
pub unsafe fn command_barrier_with_wait_list_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
    command_queue: cl_command_queue,
    properties: *const cl_command_properties_khr,
    sync_point_wait_list: &[cl_sync_point_khr],
    sync_point: *mut cl_sync_point_khr,
    mutable_handle: *mut cl_mutable_command_khr,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clCommandBarrierWithWaitListKHR(
            command_buffer,
            command_queue,
            properties,
            sync_point_wait_list.len() as cl_uint,
            sync_point_wait_list.as_ptr(),
            sync_point,
            mutable_handle,
        ),
        clCommandBarrierWithWaitListKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
pub unsafe fn command_copy_buffer_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
    command_queue: cl_command_queue,
    properties: *const cl_command_properties_khr,
    src_buffer: cl_mem,
    dst_buffer: cl_mem,
    src_offset: usize,
    dst_offset: usize,
    size: usize,
    sync_point_wait_list: &[cl_sync_point_khr],
    sync_point: *mut cl_sync_point_khr,
    mutable_handle: *mut cl_mutable_command_khr,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clCommandCopyBufferKHR(
            command_buffer,
            command_queue,
            properties,
            src_buffer,
            dst_buffer,
            src_offset,
            dst_offset,
            size,
            sync_point_wait_list.len() as cl_uint,
            sync_point_wait_list.as_ptr(),
            sync_point,
            mutable_handle,
        ),
        clCommandCopyBufferKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
pub unsafe fn command_copy_buffer_rect_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
    command_queue: cl_command_queue,
    properties: *const cl_command_properties_khr,
    src_buffer: cl_mem,
    dst_buffer: cl_mem,
    src_origin: *const usize,
    dst_origin: *const usize,
    region: *const usize,
    src_row_pitch: usize,
    src_slice_pitch: usize,
    dst_row_pitch: usize,
    dst_slice_pitch: usize,
    sync_point_wait_list: &[cl_sync_point_khr],
    sync_point: *mut cl_sync_point_khr,
    mutable_handle: *mut cl_mutable_command_khr,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clCommandCopyBufferRectKHR(
            command_buffer,
            command_queue,
            properties,
            src_buffer,
            dst_buffer,
            src_origin,
            dst_origin,
            region,
            src_row_pitch,
            src_slice_pitch,
            dst_row_pitch,
            dst_slice_pitch,
            sync_point_wait_list.len() as cl_uint,
            sync_point_wait_list.as_ptr(),
            sync_point,
            mutable_handle,
        ),
        clCommandCopyBufferRectKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
pub unsafe fn command_copy_buffer_to_image_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
    command_queue: cl_command_queue,
    properties: *const cl_command_properties_khr,
    src_buffer: cl_mem,
    dst_image: cl_mem,
    src_offset: usize,
    dst_origin: *const usize,
    region: *const usize,
    sync_point_wait_list: &[cl_sync_point_khr],
    sync_point: *mut cl_sync_point_khr,
    mutable_handle: *mut cl_mutable_command_khr,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clCommandCopyBufferToImageKHR(
            command_buffer,
            command_queue,
            properties,
            src_buffer,
            dst_image,
            src_offset,
            dst_origin,
            region,
            sync_point_wait_list.len() as cl_uint,
            sync_point_wait_list.as_ptr(),
            sync_point,
            mutable_handle,
        ),
        clCommandCopyBufferToImageKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
pub unsafe fn command_copy_image_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
    command_queue: cl_command_queue,
    properties: *const cl_command_properties_khr,
    src_image: cl_mem,
    dst_image: cl_mem,
    src_origin: *const usize,
    dst_origin: *const usize,
    region: *const usize,
    sync_point_wait_list: &[cl_sync_point_khr],
    sync_point: *mut cl_sync_point_khr,
    mutable_handle: *mut cl_mutable_command_khr,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clCommandCopyImageKHR(
            command_buffer,
            command_queue,
            properties,
            src_image,
            dst_image,
            src_origin,
            dst_origin,
            region,
            sync_point_wait_list.len() as cl_uint,
            sync_point_wait_list.as_ptr(),
            sync_point,
            mutable_handle,
        ),
        clCommandCopyImageKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
pub unsafe fn command_copy_image_to_buffer_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
    command_queue: cl_command_queue,
    properties: *const cl_command_properties_khr,
    src_image: cl_mem,
    dst_buffer: cl_mem,
    src_origin: *const usize,
    region: *const usize,
    dst_offset: usize,
    sync_point_wait_list: &[cl_sync_point_khr],
    sync_point: *mut cl_sync_point_khr,
    mutable_handle: *mut cl_mutable_command_khr,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clCommandCopyImageToBufferKHR(
            command_buffer,
            command_queue,
            properties,
            src_image,
            dst_buffer,
            src_origin,
            region,
            dst_offset,
            sync_point_wait_list.len() as cl_uint,
            sync_point_wait_list.as_ptr(),
            sync_point,
            mutable_handle,
        ),
        clCommandCopyImageToBufferKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
pub unsafe fn command_fill_buffer_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
    command_queue: cl_command_queue,
    properties: *const cl_command_properties_khr,
    buffer: cl_mem,
    pattern: *const c_void,
    pattern_size: usize,
    offset: usize,
    size: usize,
    sync_point_wait_list: &[cl_sync_point_khr],
    sync_point: *mut cl_sync_point_khr,
    mutable_handle: *mut cl_mutable_command_khr,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clCommandFillBufferKHR(
            command_buffer,
            command_queue,
            properties,
            buffer,
            pattern,
            pattern_size,
            offset,
            size,
            sync_point_wait_list.len() as cl_uint,
            sync_point_wait_list.as_ptr(),
            sync_point,
            mutable_handle,
        ),
        clCommandFillBufferKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
pub unsafe fn command_fill_image_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
    command_queue: cl_command_queue,
    properties: *const cl_command_properties_khr,
    image: cl_mem,
    fill_color: *const c_void,
    origin: *const usize,
    region: *const usize,
    sync_point_wait_list: &[cl_sync_point_khr],
    sync_point: *mut cl_sync_point_khr,
    mutable_handle: *mut cl_mutable_command_khr,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clCommandFillImageKHR(
            command_buffer,
            command_queue,
            properties,
            image,
            fill_color,
            origin,
            region,
            sync_point_wait_list.len() as cl_uint,
            sync_point_wait_list.as_ptr(),
            sync_point,
            mutable_handle,
        ),
        clCommandFillImageKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
pub unsafe fn command_nd_range_kernel_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
    command_queue: cl_command_queue,
    properties: *const cl_command_properties_khr,
    kernel: cl_kernel,
    work_dim: cl_uint,
    global_work_offset: *const usize,
    global_work_size: *const usize,
    local_work_size: *const usize,
    sync_point_wait_list: &[cl_sync_point_khr],
    sync_point: *mut cl_sync_point_khr,
    mutable_handle: *mut cl_mutable_command_khr,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clCommandNDRangeKernelKHR(
            command_buffer,
            command_queue,
            properties,
            kernel,
            work_dim,
            global_work_offset,
            global_work_size,
            local_work_size,
            sync_point_wait_list.len() as cl_uint,
            sync_point_wait_list.as_ptr(),
            sync_point,
            mutable_handle,
        ),
        clCommandNDRangeKernelKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
pub unsafe fn command_svm_memcpy_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
    command_queue: cl_command_queue,
    properties: *const cl_command_properties_khr,
    dst_ptr: *mut c_void,
    src_ptr: *const c_void,
    size: usize,
    sync_point_wait_list: &[cl_sync_point_khr],
    sync_point: *mut cl_sync_point_khr,
    mutable_handle: *mut cl_mutable_command_khr,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clCommandSVMMemcpyKHR(
            command_buffer,
            command_queue,
            properties,
            dst_ptr,
            src_ptr,
            size,
            sync_point_wait_list.len() as cl_uint,
            sync_point_wait_list.as_ptr(),
            sync_point,
            mutable_handle,
        ),
        clCommandSVMMemcpyKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
pub unsafe fn command_svm_mem_fill_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
    command_queue: cl_command_queue,
    properties: *const cl_command_properties_khr,
    svm_ptr: *mut c_void,
    pattern: *const c_void,
    pattern_size: usize,
    size: usize,
    sync_point_wait_list: &[cl_sync_point_khr],
    sync_point: *mut cl_sync_point_khr,
    mutable_handle: *mut cl_mutable_command_khr,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clCommandSVMMemFillKHR(
            command_buffer,
            command_queue,
            properties,
            svm_ptr,
            pattern,
            pattern_size,
            size,
            sync_point_wait_list.len() as cl_uint,
            sync_point_wait_list.as_ptr(),
            sync_point,
            mutable_handle,
        ),
        clCommandSVMMemFillKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
#[allow(clippy::borrow_as_ptr)]
#[allow(clippy::if_not_else)]
fn command_buffer_info_size(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
    param_name: cl_command_buffer_info_khr,
) -> Result<usize, cl_int> {
    let mut size: usize = 0;
    let status: cl_int = cl_call_ext!(
        platform,
        clGetCommandBufferInfoKHR(command_buffer, param_name, 0, ptr::null_mut(), &mut size),
        clGetCommandBufferInfoKHR_t
    );
    if CL_SUCCESS != status {
        Err(status)
    } else {
        Ok(size)
    }
}

macro_rules! command_buffer_info_vector {
    ($func:ident, $ty:tt) => {
        fn $func(
            platform: cl_platform_id,
            command_buffer: cl_command_buffer_khr,
            param_name: cl_uint,
            size: usize,
        ) -> Result<Vec<$ty>, cl_int> {
            if 0 < size {
                let count = size / mem::size_of::<$ty>();
                let mut data: Vec<$ty> = Vec::with_capacity(count);
                unsafe {
                    data.set_len(count);
                }
                let status = cl_call_ext!(
                    platform,
                    clGetCommandBufferInfoKHR(
                        command_buffer,
                        param_name,
                        size,
                        data.as_mut_ptr().cast::<c_void>(),
                        ptr::null_mut(),
                    ),
                    clGetCommandBufferInfoKHR_t
                );
                if CL_SUCCESS != status {
                    Err(status)
                } else {
                    Ok(data)
                }
            } else {
                Ok(Vec::default())
            }
        }
    };
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
pub fn get_command_buffer_data_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
    param_name: cl_command_buffer_info_khr,
) -> Result<Vec<u8>, cl_int> {
    let size = command_buffer_info_size(platform, command_buffer, param_name)?;
    command_buffer_info_vector!(get_vector, u8);
    get_vector(platform, command_buffer, param_name, size)
}

macro_rules! command_buffer_info_value {
    ($func:ident, $ty:tt) => {
        fn $func(
            platform: cl_platform_id,
            command_buffer: cl_command_buffer_khr,
            param_name: cl_uint,
        ) -> Result<$ty, cl_int> {
            // Get the size of the data type.
            let size: usize = mem::size_of::<$ty>();
            let mut data: $ty = $ty::default();
            let data_ptr: *mut $ty = &mut data;
            let status = cl_call_ext!(
                platform,
                clGetCommandBufferInfoKHR(
                    command_buffer,
                    param_name,
                    size,
                    data_ptr.cast::<c_void>(),
                    ptr::null_mut(),
                ),
                clGetCommandBufferInfoKHR_t
            );
            if CL_SUCCESS != status {
                Err(status)
            } else {
                Ok(data)
            }
        }
    };
}

#[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
pub fn get_command_buffer_info_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
    param_name: cl_command_buffer_info_khr,
) -> Result<InfoType, cl_int> {
    match param_name {
        CL_COMMAND_BUFFER_NUM_QUEUES_KHR
        | CL_COMMAND_BUFFER_REFERENCE_COUNT_KHR
        | CL_COMMAND_BUFFER_STATE_KHR => {
            command_buffer_info_value!(get_value, cl_uint);
            Ok(InfoType::Uint(get_value(
                platform,
                command_buffer,
                param_name,
            )?))
        }

        CL_COMMAND_BUFFER_PROPERTIES_ARRAY_KHR => {
            let size = command_buffer_info_size(platform, command_buffer, param_name)?;
            command_buffer_info_vector!(get_vector, cl_command_buffer_properties_khr);
            Ok(InfoType::VecUlong(get_vector(
                platform,
                command_buffer,
                param_name,
                size,
            )?))
        }

        CL_COMMAND_BUFFER_QUEUES_KHR => {
            let size = command_buffer_info_size(platform, command_buffer, param_name)?;
            command_buffer_info_vector!(get_vector, isize);
            Ok(InfoType::VecIntPtr(get_vector(
                platform,
                command_buffer,
                param_name,
                size,
            )?))
        }

        _ => Ok(InfoType::VecUchar(get_command_buffer_data_khr(
            platform,
            command_buffer,
            param_name,
        )?)),
    }
}

#[cfg(any(feature = "cl_khr_command_buffer_multi_device", feature = "dynamic"))]
pub unsafe fn remap_command_buffer_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
    automatic: cl_bool,
    num_queues: cl_uint,
    queues: *const cl_command_queue,
    num_handles: cl_uint,
    handles: *const cl_mutable_command_khr,
    handles_ret: *mut cl_mutable_command_khr,
) -> Result<cl_command_buffer_khr, cl_int> {
    let mut errcode_ret: cl_int = CL_INVALID_VALUE;
    let cmd_buffer = cl_call_ext!(
        platform,
        clRemapCommandBufferKHR(
            command_buffer,
            automatic,
            num_queues,
            queues,
            num_handles,
            handles,
            handles_ret,
            &raw mut errcode_ret,
        ),
        clRemapCommandBufferKHR_t
    );
    if CL_SUCCESS == errcode_ret {
        Ok(cmd_buffer)
    } else {
        Err(errcode_ret)
    }
}

#[cfg(any(
    feature = "cl_khr_command_buffer_mutable_dispatch",
    feature = "dynamic"
))]
pub unsafe fn update_mutable_commands_khr(
    platform: cl_platform_id,
    command_buffer: cl_command_buffer_khr,
    num_configs: cl_uint,
    config_types: *const cl_command_buffer_update_type_khr,
    configs: *mut *const c_void,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clUpdateMutableCommandsKHR(command_buffer, num_configs, config_types, configs),
        clUpdateMutableCommandsKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(
    feature = "cl_khr_command_buffer_mutable_dispatch",
    feature = "dynamic"
))]
pub fn get_command_buffer_mutable_dispatch_data(
    _platform: cl_platform_id,
    command: cl_mutable_command_khr,
    param_name: cl_mutable_command_info_khr,
) -> Result<Vec<u8>, cl_int> {
    // TODO use cl_call_ext
    api_info_size!(get_size, clGetMutableCommandInfoKHR);
    let size = get_size(command, param_name)?;
    api_info_vector!(get_vector, u8, clGetMutableCommandInfoKHR);
    get_vector(command, param_name, size)
}

#[cfg(any(feature = "cl_apple_setmemobjectdestructor", feature = "dynamic"))]
pub unsafe fn set_mem_object_destructor_apple(
    platform: cl_platform_id,
    memobj: cl_mem,
    pfn_notify: Option<unsafe extern "C" fn(cl_context, *mut c_void)>,
    user_data: *mut c_void,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clSetMemObjectDestructorAPPLE(memobj, pfn_notify, user_data),
        clSetMemObjectDestructorAPPLE_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_icd", feature = "dynamic"))]
#[allow(clippy::uninit_vec)]
pub fn icd_get_platform_ids_khr(platform: cl_platform_id) -> Result<Vec<cl_platform_id>, cl_int> {
    // Get the number of platforms
    let mut count: cl_uint = 0;
    let mut status = unsafe {
        cl_call_ext!(
            platform,
            clIcdGetPlatformIDsKHR(0, ptr::null_mut(), &raw mut count),
            clIcdGetPlatformIDsKHR_t
        )
    };

    if CL_SUCCESS != status {
        Err(status)
    } else if 0 < count {
        // Get the platform ids.
        let len = count as usize;
        let mut ids: Vec<cl_platform_id> = Vec::with_capacity(len);
        unsafe {
            ids.set_len(len);
            status = cl_call_ext!(
                platform,
                clIcdGetPlatformIDsKHR(count, ids.as_mut_ptr(), ptr::null_mut()),
                clIcdGetPlatformIDsKHR_t
            );
        };

        if CL_SUCCESS == status {
            Ok(ids)
        } else {
            Err(status)
        }
    } else {
        Ok(Vec::default())
    }
}

#[cfg(any(feature = "cl_khr_icd", feature = "dynamic"))]
pub fn icd_get_function_address_for_platform_khr(
    platform: cl_platform_id,
    platform_khr: cl_platform_id,
    func_name: *const c_char,
) -> Result<*mut c_void, cl_int> {
    let ptr = unsafe {
        cl_call_ext!(
            platform,
            clIcdGetFunctionAddressForPlatformKHR(platform_khr, func_name),
            clIcdGetFunctionAddressForPlatformKHR_t
        )
    };
    if ptr.is_null() {
        Err(DLOPEN_FUNCTION_NOT_AVAILABLE)
    } else {
        Ok(ptr)
    }
}

#[cfg(any(feature = "cl_khr_icd", feature = "dynamic"))]
pub fn icd_set_platform_dispatch_data_khr(
    platform: cl_platform_id,
    platform_khr: cl_platform_id,
    dispatch_data: *mut c_void,
) -> Result<(), cl_int> {
    let status = unsafe {
        cl_call_ext!(
            platform,
            clIcdSetPlatformDispatchDataKHR(platform_khr, dispatch_data),
            clIcdSetPlatformDispatchDataKHR_t
        )
    };
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_il_program", feature = "dynamic"))]
pub fn create_program_with_il_khr(
    platform: cl_platform_id,
    context: cl_context,
    il: &[u8],
) -> Result<cl_program, cl_int> {
    let mut status: cl_int = CL_INVALID_VALUE;
    let program = cl_call_ext!(
        platform,
        clCreateProgramWithILKHR(
            context,
            il.as_ptr().cast::<c_void>(),
            il.len(),
            &raw mut status,
        ),
        clCreateProgramWithILKHR_t
    );
    if CL_SUCCESS == status {
        Ok(program)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_terminate_context", feature = "dynamic"))]
pub unsafe fn terminate_context_khr(
    platform: cl_platform_id,
    context: cl_context,
) -> Result<(), cl_int> {
    let status = cl_call_ext!(
        platform,
        clTerminateContextKHR(context),
        clTerminateContextKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_create_command_queue", feature = "dynamic"))]
pub fn create_command_queue_with_properties_khr(
    platform: cl_platform_id,
    context: cl_context,
    device: cl_device_id,
    properties: *const cl_queue_properties_khr,
) -> Result<cl_command_queue, cl_int> {
    let mut status: cl_int = CL_INVALID_VALUE;
    let queue: cl_command_queue = cl_call_ext!(
        platform,
        clCreateCommandQueueWithPropertiesKHR(context, device, properties, &raw mut status),
        clCreateCommandQueueWithPropertiesKHR_t
    );
    if CL_SUCCESS == status {
        Ok(queue)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_ext_device_fission", feature = "dynamic"))]
pub unsafe fn release_device_ext(
    platform: cl_platform_id,
    device: cl_device_id,
) -> Result<(), cl_int> {
    let status = cl_call_ext!(platform, clReleaseDeviceEXT(device), clReleaseDeviceEXT_t);
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_ext_device_fission", feature = "dynamic"))]
pub unsafe fn retain_device_ext(
    platform: cl_platform_id,
    device: cl_device_id,
) -> Result<(), cl_int> {
    let status = cl_call_ext!(platform, clRetainDeviceEXT(device), clRetainDeviceEXT_t);
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

// helper function for create_sub_devices_ext
#[cfg(any(feature = "cl_ext_device_fission", feature = "dynamic"))]
fn count_sub_devices_ext(
    platform: cl_platform_id,
    in_device: cl_device_id,
    properties: &[cl_device_partition_property_ext],
) -> Result<cl_uint, cl_int> {
    let mut count: cl_uint = 0;
    let status: cl_int = cl_call_ext!(
        platform,
        clCreateSubDevicesEXT(
            in_device,
            properties.as_ptr(),
            0,
            ptr::null_mut(),
            &raw mut count,
        ),
        clCreateSubDevicesEXT_t
    );
    if CL_SUCCESS == status {
        Ok(count)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_ext_device_fission", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
pub fn create_sub_devices_ext(
    platform: cl_platform_id,
    in_device: cl_device_id,
    properties: &[cl_device_partition_property_ext],
) -> Result<Vec<cl_device_id>, cl_int> {
    // get the number of partitions
    let num_devices: cl_uint = count_sub_devices_ext(platform, in_device, properties)?;

    // partition in_device
    let mut ids: Vec<cl_device_id> = Vec::with_capacity(num_devices as usize);
    let status: cl_int = unsafe {
        ids.set_len(num_devices as usize);
        cl_call_ext!(
            platform,
            clCreateSubDevicesEXT(
                in_device,
                properties.as_ptr(),
                num_devices * mem::size_of::<cl_device_id>() as cl_uint,
                ids.as_mut_ptr(),
                ptr::null_mut(),
            ),
            clCreateSubDevicesEXT_t
        )
    };

    if CL_SUCCESS == status {
        Ok(ids)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_ext_migrate_memobject", feature = "dynamic"))]
pub unsafe fn enqueue_migrate_mem_object_ext(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    num_mem_objects: cl_uint,
    mem_objects: *const cl_mem,
    flags: cl_mem_migration_flags_ext,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueMigrateMemObjectEXT(
            command_queue,
            num_mem_objects,
            mem_objects,
            flags,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueMigrateMemObjectEXT_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_qcom_ext_host_ptr", feature = "dynamic"))]
pub fn get_device_image_info_qcom(
    platform: cl_platform_id,
    device: cl_device_id,
    image_width: usize,
    image_height: usize,
    image_format: *const cl_image_format,
    param_name: cl_image_pitch_info_qcom,
) -> Result<cl_uint, cl_int> {
    let mut data: cl_uint = 0;
    let data_ptr: *mut cl_uint = &raw mut data;
    let status = cl_call_ext!(
        platform,
        clGetDeviceImageInfoQCOM(
            device,
            image_width,
            image_height,
            image_format,
            param_name,
            mem::size_of::<cl_uint>(),
            data_ptr.cast::<c_void>(),
            ptr::null_mut(),
        ),
        clGetDeviceImageInfoQCOM_t
    );
    if CL_SUCCESS == status {
        Ok(data)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_img_use_gralloc_ptr", feature = "dynamic"))]
pub unsafe fn enqueue_acquire_gralloc_objects_img(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    num_objects: cl_uint,
    mem_objects: *const cl_mem,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueAcquireGrallocObjectsIMG(
            command_queue,
            num_objects,
            mem_objects,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueAcquireGrallocObjectsIMG_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_img_use_gralloc_ptr", feature = "dynamic"))]
pub unsafe fn enqueue_release_gralloc_objects_img(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    num_objects: cl_uint,
    mem_objects: *const cl_mem,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueReleaseGrallocObjectsIMG(
            command_queue,
            num_objects,
            mem_objects,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueReleaseGrallocObjectsIMG_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_img_generate_mipmap", feature = "dynamic"))]
pub unsafe fn enqueue_generate_mipmap_img(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    src_image: cl_mem,
    dst_image: cl_mem,
    mipmap_filter_mode: cl_mipmap_filter_mode_img,
    array_region: *const usize,
    mip_region: *const usize,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueGenerateMipmapIMG(
            command_queue,
            src_image,
            dst_image,
            mipmap_filter_mode,
            array_region,
            mip_region,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueGenerateMipmapIMG_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_subgroups", feature = "dynamic"))]
pub fn get_kernel_sub_group_info_khr(
    platform: cl_platform_id,
    kernel: cl_kernel,
    device: cl_device_id,
    param_name: cl_kernel_sub_group_info,
    input_value_size: usize,
    input_value: *const c_void,
) -> Result<usize, cl_int> {
    match param_name {
        CL_KERNEL_MAX_SUB_GROUP_SIZE_FOR_NDRANGE_KHR
        | CL_KERNEL_SUB_GROUP_COUNT_FOR_NDRANGE_KHR
        | _ => {
            // Assumes other cl_kernel_sub_group_info values return a usize
            // get the value
            let mut data: usize = 0;
            let data_ptr: *mut usize = &raw mut data;
            let status = unsafe {
                cl_call_ext!(
                    platform,
                    clGetKernelSubGroupInfoKHR(
                        kernel,
                        device,
                        param_name,
                        input_value_size,
                        input_value,
                        mem::size_of::<usize>(),
                        data_ptr.cast::<c_void>(),
                        ptr::null_mut(),
                    ),
                    clGetKernelSubGroupInfoKHR_t
                )
            };
            if CL_SUCCESS == status {
                Ok(data)
            } else {
                Err(status)
            }
        }
    }
}

#[cfg(any(feature = "cl_khr_suggested_local_work_size", feature = "dynamic"))]
pub fn get_kernel_suggested_local_work_size_khr(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    kernel: cl_kernel,
    work_dim: cl_uint,
    global_work_offset: *const usize,
    global_work_size: *const usize,
) -> Result<usize, cl_int> {
    let mut suggested_local_work_size: usize = 0;
    let status: cl_int = cl_call_ext!(
        platform,
        clGetKernelSuggestedLocalWorkSizeKHR(
            command_queue,
            kernel,
            work_dim,
            global_work_offset,
            global_work_size,
            &raw mut suggested_local_work_size,
        ),
        clGetKernelSuggestedLocalWorkSizeKHR_t
    );
    if CL_SUCCESS == status {
        Ok(suggested_local_work_size)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_external_memory", feature = "dynamic"))]
pub unsafe fn enqueue_acquire_external_mem_objects_khr(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    num_mem_objects: cl_uint,
    mem_objects: *const cl_mem,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueAcquireExternalMemObjectsKHR(
            command_queue,
            num_mem_objects,
            mem_objects,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueAcquireExternalMemObjectsKHR_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_external_memory", feature = "dynamic"))]
pub unsafe fn enqueue_release_external_mem_objects_khr(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    num_mem_objects: cl_uint,
    mem_objects: *const cl_mem,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueReleaseExternalMemObjectsKHR(
            command_queue,
            num_mem_objects,
            mem_objects,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueReleaseExternalMemObjectsKHR_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_external_semaphore", feature = "dynamic"))]
pub fn get_semaphore_handle_for_type_khr(
    platform: cl_platform_id,
    sema_object: cl_semaphore_khr,
    device: cl_device_id,
    handle_type: cl_external_semaphore_handle_type_khr,
) -> Result<cl_semaphore_khr, cl_int> {
    // Get the size of the information.
    let mut size: usize = 0;
    let status: cl_int = cl_call_ext!(
        platform,
        clGetSemaphoreHandleForTypeKHR(
            sema_object,
            device,
            handle_type,
            0,
            ptr::null_mut(),
            &raw mut size,
        ),
        clGetSemaphoreHandleForTypeKHR_t
    );
    if CL_SUCCESS == status {
        let mut data: cl_semaphore_khr = ptr::null_mut();
        let data_ptr: *mut cl_semaphore_khr = &raw mut data;
        let status: cl_int = cl_call_ext!(
            platform,
            clGetSemaphoreHandleForTypeKHR(
                sema_object,
                device,
                handle_type,
                size,
                data_ptr.cast::<c_void>(),
                ptr::null_mut(),
            ),
            clGetSemaphoreHandleForTypeKHR_t
        );
        if CL_SUCCESS == status {
            Ok(data)
        } else {
            Err(status)
        }
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_external_semaphore_sync_fd", feature = "dynamic"))]
pub unsafe fn reimport_semaphore_sync_fd(
    platform: cl_platform_id,
    sema_object: cl_semaphore_khr,
    reimport_props: *mut cl_semaphore_reimport_properties_khr,
    fd: c_int,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clReImportSemaphoreSyncFdKHR(sema_object, reimport_props, fd),
        clReImportSemaphoreSyncFdKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_semaphore", feature = "dynamic"))]
pub fn create_semaphore_with_properties_khr(
    platform: cl_platform_id,
    context: cl_context,
    sema_props: *const cl_semaphore_properties_khr,
) -> Result<cl_semaphore_khr, cl_int> {
    let mut status: cl_int = CL_INVALID_VALUE;
    let semaphore: cl_semaphore_khr = unsafe {
        cl_call_ext!(
            platform,
            clCreateSemaphoreWithPropertiesKHR(context, sema_props, &raw mut status),
            clCreateSemaphoreWithPropertiesKHR_t
        )
    };
    if CL_SUCCESS == status {
        Ok(semaphore)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_semaphore", feature = "dynamic"))]
pub unsafe fn enqueue_wait_semaphores_khr(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    num_sema_objects: cl_uint,
    sema_objects: *const cl_semaphore_khr,
    sema_payload_list: *const cl_semaphore_payload_khr,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueWaitSemaphoresKHR(
            command_queue,
            num_sema_objects,
            sema_objects,
            sema_payload_list,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueWaitSemaphoresKHR_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_semaphore", feature = "dynamic"))]
pub unsafe fn enqueue_signal_semaphores_khr(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    num_sema_objects: cl_uint,
    sema_objects: *const cl_semaphore_khr,
    sema_payload_list: *const cl_semaphore_payload_khr,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueSignalSemaphoresKHR(
            command_queue,
            num_sema_objects,
            sema_objects,
            sema_payload_list,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueSignalSemaphoresKHR_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_semaphore", feature = "dynamic"))]
pub fn get_semaphore_info_khr(
    sema_object: cl_semaphore_khr,
    param_name: cl_semaphore_info_khr,
) -> Result<Vec<u8>, cl_int> {
    api_info_size!(get_size, clGetSemaphoreInfoKHR);
    let size = get_size(sema_object, param_name)?;
    api_info_vector!(get_vector, u8, clGetSemaphoreInfoKHR);
    get_vector(sema_object, param_name, size)
}

#[cfg(any(feature = "cl_khr_semaphore", feature = "dynamic"))]
pub unsafe fn release_semaphore_khr(
    platform: cl_platform_id,
    sema_object: cl_semaphore_khr,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clReleaseSemaphoreKHR(sema_object),
        clReleaseSemaphoreKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_khr_semaphore", feature = "dynamic"))]
pub unsafe fn retain_semaphore_khr(
    platform: cl_platform_id,
    sema_object: cl_semaphore_khr,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call_ext!(
        platform,
        clRetainSemaphoreKHR(sema_object),
        clRetainSemaphoreKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_arm_import_memory", feature = "dynamic"))]
pub unsafe fn import_memory_arm(
    platform: cl_platform_id,
    context: cl_context,
    flags: cl_mem_flags,
    properties: *const cl_import_properties_arm,
    memory: *mut c_void,
    size: usize,
) -> Result<cl_mem, cl_int> {
    let mut status: cl_int = CL_INVALID_VALUE;
    let mem: cl_mem = cl_call_ext!(
        platform,
        clImportMemoryARM(context, flags, properties, memory, size, &raw mut status),
        clImportMemoryARM_t
    );
    if CL_SUCCESS == status {
        Ok(mem)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_arm_shared_virtual_memory", feature = "dynamic"))]
pub unsafe fn svm_alloc_arm(
    platform: cl_platform_id,
    context: cl_context,
    flags: cl_svm_mem_flags_arm,
    size: usize,
    alignment: cl_uint,
) -> Result<*mut c_void, cl_int> {
    let ptr = cl_call_ext!(
        platform,
        clSVMAllocARM(context, flags, size, alignment),
        clSVMAllocARM_t
    );
    if ptr.is_null() {
        Err(CL_INVALID_VALUE)
    } else {
        Ok(ptr)
    }
}

#[cfg(any(feature = "cl_arm_shared_virtual_memory", feature = "dynamic"))]
pub unsafe fn svm_free_arm(
    platform: cl_platform_id,
    context: cl_context,
    svm_pointer: *mut c_void,
) -> Result<(), cl_int> {
    cl_call_ext!(platform, clSVMFreeARM(context, svm_pointer), clSVMFreeARM_t);
    Ok(())
}

#[cfg(any(feature = "cl_arm_shared_virtual_memory", feature = "dynamic"))]
pub unsafe fn enqueue_svm_free_arm(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    num_svm_pointers: cl_uint,
    svm_pointers: *mut *mut c_void,
    pfn_free_func: Option<
        unsafe extern "C" fn(
            queue: cl_command_queue,
            num_svm_pointers: cl_uint,
            svm_pointers: *mut *mut c_void,
            user_data: *mut c_void,
        ),
    >,
    user_data: *mut c_void,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueSVMFreeARM(
            command_queue,
            num_svm_pointers,
            svm_pointers,
            pfn_free_func,
            user_data,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueSVMFreeARM_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_arm_shared_virtual_memory", feature = "dynamic"))]
pub unsafe fn enqueue_svm_mem_cpy_arm(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    blocking_copy: cl_bool,
    dst_ptr: *mut c_void,
    src_ptr: *const c_void,
    size: usize,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueSVMMemcpyARM(
            command_queue,
            blocking_copy,
            dst_ptr,
            src_ptr,
            size,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueSVMMemcpyARM_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_arm_shared_virtual_memory", feature = "dynamic"))]
pub unsafe fn enqueue_svm_mem_fill_arm(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    svm_ptr: *mut c_void,
    pattern: *const c_void,
    pattern_size: usize,
    size: usize,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueSVMMemFillARM(
            command_queue,
            svm_ptr,
            pattern,
            pattern_size,
            size,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueSVMMemFillARM_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_arm_shared_virtual_memory", feature = "dynamic"))]
pub unsafe fn enqueue_svm_map_arm(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    blocking_map: cl_bool,
    flags: cl_map_flags,
    svm_ptr: *mut c_void,
    size: usize,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueSVMMapARM(
            command_queue,
            blocking_map,
            flags,
            svm_ptr,
            size,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueSVMMapARM_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_arm_shared_virtual_memory", feature = "dynamic"))]
pub unsafe fn enqueue_svm_unmap_arm(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    svm_ptr: *mut c_void,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueSVMUnmapARM(
            command_queue,
            svm_ptr,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueSVMUnmapARM_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_arm_shared_virtual_memory", feature = "dynamic"))]
pub fn set_kernel_arg_svm_pointer_arm(
    platform: cl_platform_id,
    kernel: cl_kernel,
    arg_index: cl_uint,
    arg_ptr: *const c_void,
) -> Result<(), cl_int> {
    let status: cl_int = unsafe {
        cl_call_ext!(
            platform,
            clSetKernelArgSVMPointerARM(kernel, arg_index, arg_ptr),
            clSetKernelArgSVMPointerARM_t
        )
    };
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_arm_shared_virtual_memory", feature = "dynamic"))]
pub fn set_kernel_exec_info_arm(
    platform: cl_platform_id,
    kernel: cl_kernel,
    param_name: cl_kernel_exec_info_arm,
    param_value_size: usize,
    param_value: *const c_void,
) -> Result<(), cl_int> {
    let status: cl_int = unsafe {
        cl_call_ext!(
            platform,
            clSetKernelExecInfoARM(kernel, param_name, param_value_size, param_value),
            clSetKernelExecInfoARM_t
        )
    };
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_accelerator", feature = "dynamic"))]
pub fn create_accelerator_intel(
    platform: cl_platform_id,
    context: cl_context,
    accelerator_type: cl_accelerator_type_intel,
    descriptor_size: usize,
    descriptor: *const c_void,
) -> Result<cl_accelerator_intel, cl_int> {
    let mut status: cl_int = CL_INVALID_VALUE;
    let ptr = unsafe {
        cl_call_ext!(
            platform,
            clCreateAcceleratorINTEL(
                context,
                accelerator_type,
                descriptor_size,
                descriptor,
                &raw mut status,
            ),
            clCreateAcceleratorINTEL_t
        )
    };
    if CL_SUCCESS == status {
        Ok(ptr)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_accelerator", feature = "dynamic"))]
pub fn get_accelerator_data_intel(
    accelerator: cl_accelerator_intel,
    param_name: cl_accelerator_info_intel,
) -> Result<Vec<u8>, cl_int> {
    api_info_size!(get_size, clGetAcceleratorInfoINTEL);
    let size = get_size(accelerator, param_name)?;
    api_info_vector!(get_vector, u8, clGetAcceleratorInfoINTEL);
    get_vector(accelerator, param_name, size)
}

#[cfg(any(feature = "cl_intel_accelerator", feature = "dynamic"))]
pub fn get_accelerator_info_intel(
    accelerator: cl_accelerator_intel,
    param_name: cl_accelerator_info_intel,
) -> Result<InfoType, cl_int> {
    match param_name {
        CL_ACCELERATOR_REFERENCE_COUNT_INTEL | CL_ACCELERATOR_TYPE_INTEL => {
            api_info_value!(get_value, cl_uint, clGetAcceleratorInfoINTEL);
            Ok(InfoType::Uint(get_value(accelerator, param_name)?))
        }
        CL_ACCELERATOR_CONTEXT_INTEL => {
            api_info_value!(get_value, isize, clGetAcceleratorInfoINTEL);
            Ok(InfoType::Ptr(get_value(accelerator, param_name)?))
        }
        CL_ACCELERATOR_DESCRIPTOR_INTEL
            // The complete descriptor structure supplied when the
            // accelerator was created.
        | _ => {
            Ok(InfoType::VecUchar(get_accelerator_data_intel(
                accelerator,
                param_name,
            )?))
        }
    }
}

#[cfg(any(feature = "cl_intel_accelerator", feature = "dynamic"))]
pub unsafe fn retain_accelerator_intel(
    platform: cl_platform_id,
    accelerator: cl_accelerator_intel,
) -> Result<(), cl_int> {
    let status = cl_call_ext!(
        platform,
        clRetainAcceleratorINTEL(accelerator),
        clRetainAcceleratorINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_accelerator", feature = "dynamic"))]
pub unsafe fn release_accelerator_intel(
    platform: cl_platform_id,
    accelerator: cl_accelerator_intel,
) -> Result<(), cl_int> {
    let status = cl_call_ext!(
        platform,
        clReleaseAcceleratorINTEL(accelerator),
        clReleaseAcceleratorINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_unified_shared_memory", feature = "dynamic"))]
pub unsafe fn host_mem_alloc_intel(
    platform: cl_platform_id,
    context: cl_context,
    properties: *const cl_mem_properties_intel,
    size: usize,
    alignment: cl_uint,
) -> Result<(), cl_int> {
    let mut status: cl_int = CL_INVALID_VALUE;
    cl_call_ext!(
        platform,
        clHostMemAllocINTEL(context, properties, size, alignment, &raw mut status),
        clHostMemAllocINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_unified_shared_memory", feature = "dynamic"))]
pub unsafe fn device_mem_alloc_intel(
    platform: cl_platform_id,
    context: cl_context,
    device: cl_device_id,
    properties: *const cl_mem_properties_intel,
    size: usize,
    alignment: cl_uint,
) -> Result<(), cl_int> {
    let mut status: cl_int = CL_INVALID_VALUE;
    cl_call_ext!(
        platform,
        clDeviceMemAllocINTEL(
            context,
            device,
            properties,
            size,
            alignment,
            &raw mut status
        ),
        clDeviceMemAllocINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_unified_shared_memory", feature = "dynamic"))]
pub unsafe fn shared_mem_alloc_intel(
    platform: cl_platform_id,
    context: cl_context,
    device: cl_device_id,
    properties: *const cl_mem_properties_intel,
    size: usize,
    alignment: cl_uint,
) -> Result<(), cl_int> {
    let mut status: cl_int = CL_INVALID_VALUE;
    cl_call_ext!(
        platform,
        clSharedMemAllocINTEL(
            context,
            device,
            properties,
            size,
            alignment,
            &raw mut status
        ),
        clSharedMemAllocINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_unified_shared_memory", feature = "dynamic"))]
pub unsafe fn mem_free_intel(
    platform: cl_platform_id,
    context: cl_context,
    ptr: *mut c_void,
) -> Result<(), cl_int> {
    let status = cl_call_ext!(platform, clMemFreeINTEL(context, ptr), clMemFreeINTEL_t);
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_unified_shared_memory", feature = "dynamic"))]
pub unsafe fn mem_blocking_free_intel(
    platform: cl_platform_id,
    context: cl_context,
    ptr: *mut c_void,
) -> Result<(), cl_int> {
    let status = cl_call_ext!(
        platform,
        clMemBlockingFreeINTEL(context, ptr),
        clMemBlockingFreeINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_unified_shared_memory", feature = "dynamic"))]
fn mem_alloc_info_intel<T: Default>(
    platform: cl_platform_id,
    context: cl_context,
    ptr: *const c_void,
    param_id: cl_mem_info_intel,
) -> Result<T, cl_int> {
    let mut data: T = T::default();
    let data_ptr: *mut T = &raw mut data;
    let status = cl_call_ext!(
        platform,
        clGetMemAllocInfoINTEL(
            context,
            ptr,
            param_id,
            mem::size_of::<T>(),
            data_ptr.cast::<c_void>(),
            ptr::null_mut(),
        ),
        clGetMemAllocInfoINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(data)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_unified_shared_memory", feature = "dynamic"))]
pub fn get_mem_alloc_info_intel(
    platform: cl_platform_id,
    context: cl_context,
    ptr: *const c_void,
    param_name: cl_mem_info_intel,
) -> Result<InfoType, cl_int> {
    match param_name {
        CL_MEM_ALLOC_TYPE_INTEL => Ok(InfoType::Uint(mem_alloc_info_intel::<
            cl_unified_shared_memory_type_intel,
        >(
            platform, context, ptr, param_name
        )?)),

        CL_MEM_ALLOC_BASE_PTR_INTEL | CL_MEM_ALLOC_DEVICE_INTEL => Ok(InfoType::Ptr(
            mem_alloc_info_intel::<isize>(platform, context, ptr, param_name)?,
        )),

        CL_MEM_ALLOC_SIZE_INTEL => Ok(InfoType::Size(mem_alloc_info_intel::<usize>(
            platform, context, ptr, param_name,
        )?)),

        _ => {
            // values 0x419E-0x419F are reserved for future queries
            // get the size
            let mut size: usize = 0;
            let status = unsafe {
                cl_call_ext!(
                    platform,
                    clGetMemAllocInfoINTEL(
                        context,
                        ptr,
                        param_name,
                        0,
                        ptr::null_mut(),
                        &raw mut size
                    ),
                    clGetMemAllocInfoINTEL_t
                )
            };
            if CL_SUCCESS != status {
                Err(status)
            } else if 0 < size {
                // Get the data.
                let mut data: Vec<u8> = Vec::with_capacity(size);
                let status = unsafe {
                    cl_call_ext!(
                        platform,
                        clGetMemAllocInfoINTEL(
                            context,
                            ptr,
                            param_name,
                            size,
                            data.as_mut_ptr().cast::<c_void>(),
                            ptr::null_mut(),
                        ),
                        clGetMemAllocInfoINTEL_t
                    )
                };
                if CL_SUCCESS == status {
                    Ok(InfoType::VecUchar(data))
                } else {
                    Err(status)
                }
            } else {
                Ok(InfoType::VecUchar(Vec::default()))
            }
        }
    }
}

#[cfg(any(feature = "cl_intel_unified_shared_memory", feature = "dynamic"))]
pub unsafe fn set_kernel_arg_mem_pointer_intel(
    platform: cl_platform_id,
    kernel: cl_kernel,
    arg_index: cl_uint,
    arg_value: *const c_void,
) -> Result<(), cl_int> {
    let status = cl_call_ext!(
        platform,
        clSetKernelArgMemPointerINTEL(kernel, arg_index, arg_value),
        clSetKernelArgMemPointerINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_unified_shared_memory", feature = "dynamic"))]
pub unsafe fn enqueue_mem_set_intel(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    dst_ptr: *mut c_void,
    value: cl_int,
    size: usize,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueMemsetINTEL(
            command_queue,
            dst_ptr,
            value,
            size,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueMemsetINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_unified_shared_memory", feature = "dynamic"))]
pub unsafe fn enqueue_mem_fill_intel(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    dst_ptr: *mut c_void,
    pattern: *const c_void,
    pattern_size: usize,
    size: usize,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueMemFillINTEL(
            command_queue,
            dst_ptr,
            pattern,
            pattern_size,
            size,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueMemFillINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_unified_shared_memory", feature = "dynamic"))]
pub unsafe fn enqueue_mem_copy_intel(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    blocking: cl_bool,
    dst_ptr: *mut c_void,
    src_ptr: *const c_void,
    size: usize,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueMemcpyINTEL(
            command_queue,
            blocking,
            dst_ptr,
            src_ptr,
            size,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueMemcpyINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_unified_shared_memory", feature = "dynamic"))]
pub unsafe fn enqueue_migrate_mem_intel(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    ptr: *const c_void,
    size: usize,
    flags: cl_mem_migration_flags,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueMigrateMemINTEL(
            command_queue,
            ptr,
            size,
            flags,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueMigrateMemINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_unified_shared_memory", feature = "dynamic"))]
pub unsafe fn enqueue_mem_advise_intel(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    ptr: *const c_void,
    size: usize,
    advice: cl_mem_advice_intel,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueMemAdviseINTEL(
            command_queue,
            ptr,
            size,
            advice,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueMemAdviseINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(
    feature = "cl_intel_create_buffer_with_properties",
    feature = "dynamic"
))]
pub unsafe fn create_buffer_with_properties_intel(
    platform: cl_platform_id,
    context: cl_context,
    properties: *const cl_mem_properties_intel,
    flags: cl_mem_flags,
    size: usize,
    host_ptr: *mut c_void,
) -> Result<cl_mem, cl_int> {
    let mut status: cl_int = CL_INVALID_VALUE;
    let mem: cl_mem = cl_call_ext!(
        platform,
        clCreateBufferWithPropertiesINTEL(
            context,
            properties,
            flags,
            size,
            host_ptr,
            &raw mut status
        ),
        clCreateBufferWithPropertiesINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(mem)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_program_scope_host_pipe", feature = "dynamic"))]
pub unsafe fn enqueue_read_host_pipe_intel(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    program: cl_program,
    pipe_symbol: *const c_char,
    blocking_read: cl_bool,
    ptr: *mut c_void,
    size: usize,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueReadHostPipeINTEL(
            command_queue,
            program,
            pipe_symbol,
            blocking_read,
            ptr,
            size,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueReadHostPipeINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_program_scope_host_pipe", feature = "dynamic"))]
pub unsafe fn enqueue_write_host_pipe_intel(
    platform: cl_platform_id,
    command_queue: cl_command_queue,
    program: cl_program,
    pipe_symbol: *const c_char,
    blocking_write: cl_bool,
    ptr: *const c_void,
    size: usize,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueWriteHostPipeINTEL(
            command_queue,
            program,
            pipe_symbol,
            blocking_write,
            ptr,
            size,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueWriteHostPipeINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_ext_image_requirements_info", feature = "dynamic"))]
pub fn get_image_requirements_info_ext(
    platform: cl_platform_id,
    context: cl_context,
    properties: *const cl_mem_properties,
    flags: cl_mem_flags,
    image_format: *const cl_image_format,
    image_desc: *const cl_image_desc,
    param_name: cl_image_requirements_info_ext,
) -> Result<Vec<u8>, cl_int> {
    // get the size
    let mut size: usize = mem::size_of::<u8>();
    let status: cl_int = cl_call_ext!(
        platform,
        clGetImageRequirementsInfoEXT(
            context,
            properties,
            flags,
            image_format,
            image_desc,
            param_name,
            0,
            ptr::null_mut(),
            &raw mut size,
        ),
        clGetImageRequirementsInfoEXT_t
    );
    if CL_SUCCESS == status {
        // Get the data.
        let mut data: Vec<u8> = Vec::with_capacity(size);
        let status = unsafe {
            data.set_len(size);
            cl_call_ext!(
                platform,
                clGetImageRequirementsInfoEXT(
                    context,
                    properties,
                    flags,
                    image_format,
                    image_desc,
                    param_name,
                    size,
                    data.as_mut_ptr().cast::<c_void>(),
                    ptr::null_mut(),
                ),
                clGetImageRequirementsInfoEXT_t
            )
        };
        if CL_SUCCESS == status {
            Ok(data)
        } else {
            Err(status)
        }
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_loader_info", feature = "dynamic"))]
pub fn get_icd_loader_info_oclicd(
    platform: cl_platform_id,
    param_name: cl_icdl_info,
) -> Result<Vec<u8>, cl_int> {
    // get the size
    let mut size: usize = 0;
    let status = unsafe {
        cl_call_ext!(
            platform,
            clGetICDLoaderInfoOCLICD(param_name, 0, ptr::null_mut(), &raw mut size),
            clGetICDLoaderInfoOCLICD_t
        )
    };
    if CL_SUCCESS == status {
        // Get the data.
        let mut data: Vec<u8> = Vec::with_capacity(size);
        let status = unsafe {
            cl_call_ext!(
                platform,
                clGetICDLoaderInfoOCLICD(
                    param_name,
                    size,
                    data.as_mut_ptr().cast::<c_void>(),
                    ptr::null_mut(),
                ),
                clGetICDLoaderInfoOCLICD_t
            )
        };
        if CL_SUCCESS == status {
            Ok(data)
        } else {
            Err(status)
        }
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_pocl_content_size", feature = "dynamic"))]
pub fn set_content_size_buffer_pocl(
    platform: cl_platform_id,
    buffer: cl_mem,
    content_size_buffer: cl_mem,
) -> Result<(), cl_int> {
    let status = unsafe {
        cl_call_ext!(
            platform,
            clSetContentSizeBufferPoCL(buffer, content_size_buffer),
            clSetContentSizeBufferPoCL_t
        )
    };
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(
    not(feature = "CL_NO_NON_ICD_DISPATCH_EXTENSION_PROTOTYPES"),
    feature = "dynamic"
))]
pub unsafe fn svm_alloc_with_properties_khr(
    platform: cl_platform_id,
    context: cl_context,
    properties: *const cl_svm_alloc_properties_khr,
    svm_type_index: cl_uint,
    size: usize,
) -> Result<cl_mem, cl_int> {
    let mut status: cl_int = CL_INVALID_VALUE;
    let mem: cl_mem = cl_call_ext!(
        platform,
        clSVMAllocWithPropertiesKHR(context, properties, svm_type_index, size, &raw mut status),
        clSVMAllocWithPropertiesKHR_t
    );
    if CL_SUCCESS == status {
        Ok(mem)
    } else {
        Err(status)
    }
}

#[cfg(any(
    not(feature = "CL_NO_NON_ICD_DISPATCH_EXTENSION_PROTOTYPES"),
    feature = "dynamic"
))]
pub unsafe fn svm_free_with_properties_khr(
    platform: cl_platform_id,
    context: cl_context,
    properties: *const cl_svm_free_properties_khr,
    flags: cl_svm_free_flags_khr,
    ptr: *mut c_void,
) -> Result<(), cl_int> {
    let status = cl_call_ext!(
        platform,
        clSVMFreeWithPropertiesKHR(context, properties, flags, ptr),
        clSVMFreeWithPropertiesKHR_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(
    not(feature = "CL_NO_NON_ICD_DISPATCH_EXTENSION_PROTOTYPES"),
    feature = "dynamic"
))]
pub fn get_svm_pointer_info_khr(
    platform: cl_platform_id,
    context: cl_context,
    device: cl_device_id,
    ptr: *const c_void,
    param_name: cl_mem_info_intel,
) -> Result<InfoType, cl_int> {
    // get the size
    let mut size: usize = 0;
    let status = cl_call_ext!(
        platform,
        clGetSVMPointerInfoKHR(
            context,
            device,
            ptr,
            param_name,
            0,
            ptr::null_mut(),
            &raw mut size
        ),
        clGetSVMPointerInfoKHR_t
    );
    if CL_SUCCESS != status {
        Err(status)
    } else if 0 < size {
        // Get the data.
        let mut data: Vec<u8> = Vec::with_capacity(size);
        let status = cl_call_ext!(
            platform,
            clGetSVMPointerInfoKHR(
                context,
                device,
                ptr,
                param_name,
                size,
                data.as_mut_ptr().cast::<c_void>(),
                ptr::null_mut(),
            ),
            clGetSVMPointerInfoKHR_t
        );
        if CL_SUCCESS == status {
            Ok(InfoType::VecUchar(data))
        } else {
            Err(status)
        }
    } else {
        Ok(InfoType::VecUchar(Vec::default()))
    }
}

#[cfg(any(
    not(feature = "CL_NO_NON_ICD_DISPATCH_EXTENSION_PROTOTYPES"),
    feature = "dynamic"
))]
pub unsafe fn get_svm_suggested_type_index_khr(
    platform: cl_platform_id,
    context: cl_context,
    required_capabilities: cl_svm_capabilities_khr,
    desired_capabilities: cl_svm_capabilities_khr,
    properties: *const cl_svm_alloc_properties_khr,
    size: usize,
) -> Result<cl_uint, cl_int> {
    // get the index
    let mut suggested_svm_type_index: cl_uint = 0;
    let status = cl_call_ext!(
        platform,
        clGetSVMSuggestedTypeIndexKHR(
            context,
            required_capabilities,
            desired_capabilities,
            properties,
            size,
            &raw mut suggested_svm_type_index,
        ),
        clGetSVMSuggestedTypeIndexKHR_t
    );
    if CL_SUCCESS == status {
        Ok(suggested_svm_type_index)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_img_cancel_command", feature = "dynamic"))]
pub fn cancel_commands_img(
    platform: cl_platform_id,
    event_list: *const cl_event,
    num_events_in_wait_list: usize,
) -> Result<(), cl_int> {
    let status = unsafe {
        cl_call_ext!(
            platform,
            clCancelCommandsIMG(event_list, num_events_in_wait_list),
            clCancelCommandsIMG_t
        )
    };
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_qcom_perf_hint", feature = "dynamic"))]
pub fn set_perf_hint_qcom(
    platform: cl_platform_id,
    context: cl_context,
    perf_hint: cl_perf_hint_qcom,
) -> Result<(), cl_int> {
    let status = cl_call_ext!(
        platform,
        clSetPerfHintQCOM(context, perf_hint),
        clSetPerfHintQCOM_t
    );
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command_queue::{create_command_queue, release_command_queue};
    use crate::context::{create_context, release_context};
    use crate::device::{CL_DEVICE_TYPE_GPU, get_device_ids, get_device_info};
    use crate::error_codes::error_text;
    use crate::platform::{get_platform_ids, get_platform_info};
    use crate::program::{build_program, get_program_info, release_program};
    pub use opencl_sys::{
        CL_SEMAPHORE_TYPE_BINARY_KHR, CL_SEMAPHORE_TYPE_KHR, cl_semaphore_properties_khr,
    };
    use std::ffi::CString;
    use std::fs;

    #[cfg(any(feature = "cl_khr_semaphore", feature = "dynamic"))]
    #[test]
    fn test_create_semaphore() {
        let platform_ids = get_platform_ids().unwrap();

        // Choose the first GPU device that supports cl_khr_semaphore
        let mut platform_id = platform_ids[0];
        let mut device_id: Option<cl_device_id> = None;
        'outer: for p in platform_ids {
            let extensions: String = get_platform_info(p, CL_PLATFORM_EXTENSIONS).unwrap().into();
            if extensions.contains(CL_KHR_SEMAPHORE_EXTENSION_NAME) {
                let device_ids = get_device_ids(p, CL_DEVICE_TYPE_GPU).unwrap();
                for id in device_ids {
                    let extensions: String =
                        get_device_info(id, CL_DEVICE_EXTENSIONS).unwrap().into();
                    if extensions.contains(CL_KHR_SEMAPHORE_EXTENSION_NAME) {
                        device_id = Some(id);
                        platform_id = p;
                        break 'outer;
                    }
                }
            }
        }

        if let Some(device_id) = device_id {
            let device_ids = vec![device_id];
            let context = create_context(&device_ids, ptr::null(), None, ptr::null_mut());
            let context = context.unwrap();

            let sema_props: Vec<cl_semaphore_properties_khr> = vec![
                CL_SEMAPHORE_TYPE_KHR.into(),
                CL_SEMAPHORE_TYPE_BINARY_KHR.into(),
                0,
            ];

            match create_semaphore_with_properties_khr(platform_id, context, sema_props.as_ptr()) {
                Ok(value) => {
                    println!("create_semaphore_with_properties_khr: {:?}", value)
                }
                Err(e) => println!(
                    "OpenCL error, create_semaphore_with_properties_khr: {}",
                    error_text(e)
                ),
            }

            // Test cached function extension
            match create_semaphore_with_properties_khr(platform_id, context, sema_props.as_ptr()) {
                Ok(value) => {
                    println!("create_semaphore_with_properties_khr: {:?}", value)
                }
                Err(e) => println!(
                    "OpenCL error, create_semaphore_with_properties_khr: {}",
                    error_text(e)
                ),
            }

            unsafe { release_context(context).unwrap() };
        }
    }

    #[cfg(any(feature = "cl_khr_il_program", feature = "dynamic"))]
    #[test]
    fn test_create_program_with_il_khr() {
        let platform_ids = get_platform_ids().unwrap();

        // Choose the first GPU device that supports cl_khr_il_program
        let mut platform_id = platform_ids[0];
        let mut device_id: Option<cl_device_id> = None;
        'outer: for p in platform_ids {
            let extensions: String = get_platform_info(p, CL_PLATFORM_EXTENSIONS).unwrap().into();
            if extensions.contains(CL_KHR_IL_PROGRAM_EXTENSION_NAME) {
                let device_ids = get_device_ids(p, CL_DEVICE_TYPE_GPU).unwrap();
                for id in device_ids {
                    let extensions: String =
                        get_device_info(id, CL_DEVICE_EXTENSIONS).unwrap().into();
                    if extensions.contains(CL_KHR_IL_PROGRAM_EXTENSION_NAME) {
                        device_id = Some(id);
                        platform_id = p;
                        break 'outer;
                    }
                }
            }
        }

        if let Some(device_id) = device_id {
            let device_ids = vec![device_id];
            let context = create_context(&device_ids, ptr::null(), None, ptr::null_mut()).unwrap();

            let spirv_il: Vec<u8> = fs::read("examples/saxpy_float.spv").unwrap();

            let program = create_program_with_il_khr(platform_id, context, &spirv_il).unwrap();
            build_program(
                program,
                &device_ids,
                &CString::default(),
                None,
                core::ptr::null_mut(),
            )
            .unwrap();
            let count: usize = get_program_info(program, CL_PROGRAM_NUM_KERNELS)
                .unwrap()
                .into();
            assert_eq!(1, count);
            let value: Vec<u8> = get_program_info(program, CL_PROGRAM_KERNEL_NAMES)
                .unwrap()
                .into();
            let names = String::from_utf8_lossy(&value);
            assert!(names.contains("saxpy_float"));

            unsafe {
                release_program(program).unwrap();
                release_context(context).unwrap();
            }
        }
    }

    #[cfg(any(feature = "cl_khr_command_buffer", feature = "dynamic"))]
    #[test]
    fn test_command_buffer_khr() {
        let platform_ids = get_platform_ids().unwrap();

        // Choose the first GPU device that supports cl_khr_command_buffer
        let mut platform_id = platform_ids[0];
        let mut device_id: Option<cl_device_id> = None;
        'outer: for p in platform_ids {
            let extensions: String = get_platform_info(p, CL_PLATFORM_EXTENSIONS).unwrap().into();
            if extensions.contains(CL_KHR_COMMAND_BUFFER_EXTENSION_NAME) {
                let device_ids = get_device_ids(p, CL_DEVICE_TYPE_ALL).unwrap();
                for id in device_ids {
                    let extensions: String =
                        get_device_info(id, CL_DEVICE_EXTENSIONS).unwrap().into();
                    if extensions.contains(CL_KHR_COMMAND_BUFFER_EXTENSION_NAME) {
                        device_id = Some(id);
                        platform_id = p;
                        break 'outer;
                    }
                }
            }
        }

        if let Some(device_id) = device_id {
            let device_ids = vec![device_id];
            let context = create_context(&device_ids, ptr::null(), None, ptr::null_mut()).unwrap();
            let queue = unsafe {
                create_command_queue(
                    context,
                    device_id,
                    CL_QUEUE_PROFILING_ENABLE | CL_QUEUE_OUT_OF_ORDER_EXEC_MODE_ENABLE,
                )
                .unwrap()
            };

            let command_buffer =
                create_command_buffer_khr(platform_id, &[queue], ptr::null()).unwrap();

            let num_queues = get_command_buffer_info_khr(
                platform_id,
                command_buffer,
                CL_COMMAND_BUFFER_NUM_QUEUES_KHR,
            )
            .unwrap();
            assert_eq!(1, cl_uint::from(num_queues));

            unsafe {
                release_command_buffer_khr(platform_id, command_buffer).unwrap();
                release_command_queue(queue).unwrap();
                release_context(context).unwrap();
            }
        }
    }
}
