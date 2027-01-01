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

//! FFI bindings for `cl_dx9_media_sharing.h`
//!
//! `cl_ecl_dx9_media_sharing.h` contains `OpenCL` extensions that provide interoperability with `Direct3D` 9.
//! `OpenCL` extensions are documented in the [OpenCL-Registry](https://github.com/KhronosGroup/OpenCL-Registry)

#![allow(non_camel_case_types)]
#![allow(clippy::missing_safety_doc)]

pub use opencl_sys::cl_dx9_media_sharing::*;
pub use opencl_sys::{
    CL_INVALID_VALUE, CL_SUCCESS, cl_context, cl_int, cl_mem_flags, cl_mem_object_type, cl_uint,
};

use crate::cl_call_ext;
use crate::platform::get_extension_function_address_for_platform;
#[allow(unused_imports)]
use core::ffi::c_void;
#[allow(unused_imports)]
use std::ptr;

#[cfg(any(feature = "cl_intel_dx9_media_sharing", feature = "dynamic"))]
pub unsafe fn get_device_ids_from_dx9_intel(
    platform: cl_platform_id,
    dx9_device_source: cl_dx9_device_source_intel,
    dx9_object: *mut c_void,
    dx9_device_set: cl_dx9_device_set_intel,
) -> Result<Vec<cl_device_id>, cl_int> {
    let mut count: cl_uint = 0;
    let status: cl_int = cl_call_ext!(
        platform,
        clGetDeviceIDsFromDX9INTEL(
            platform,
            dx9_device_source,
            dx9_object,
            dx9_device_set,
            0,
            ptr::null_mut(),
            &raw mut count,
        ),
        clGetDeviceIDsFromDX9INTEL_t
    );
    if CL_SUCCESS != status {
        Err(status)
    } else if 0 < count {
        // Get the device ids.
        let len = count as usize;
        let mut ids: Vec<cl_device_id> = Vec::with_capacity(len);
        let status: cl_int = cl_call_ext!(
            platform,
            clGetDeviceIDsFromDX9INTEL(
                platform,
                dx9_device_source,
                dx9_object,
                dx9_device_set,
                count,
                ids.as_mut_ptr(),
                ptr::null_mut(),
            ),
            clGetDeviceIDsFromDX9INTEL_t
        );
        if CL_SUCCESS == status {
            Ok(ids)
        } else {
            Err(status)
        }
    } else {
        Ok(Vec::default())
    }
}

#[cfg(any(feature = "cl_intel_dx9_media_sharing", feature = "dynamic"))]
pub unsafe fn create_from_dx9_media_surface_intel(
    context: cl_context,
    flags: cl_mem_flags,
    resource: IDirect3DSurface9_ptr,
    shared_handle: HANDLE,
    plane: cl_uint,
) -> Result<cl_mem, cl_int> {
    let platform = crate::context::get_platform_id(context)?;
    let mut status: cl_int = CL_INVALID_VALUE;
    let mem = cl_call_ext!(
        platform,
        clCreateFromDX9MediaSurfaceINTEL(
            context,
            flags,
            resource,
            shared_handle,
            plane,
            &raw mut status,
        ),
        clCreateFromDX9MediaSurfaceINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(mem)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_dx9_media_sharing", feature = "dynamic"))]
pub unsafe fn enqueue_acquire_dx9_objects_intel(
    command_queue: cl_command_queue,
    num_objects: cl_uint,
    mem_objects: *const cl_mem,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let platform = crate::command_queue::get_platform_id(command_queue)?;
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueAcquireDX9ObjectsINTEL(
            command_queue,
            num_objects,
            mem_objects,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueAcquireDX9ObjectsINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(feature = "cl_intel_dx9_media_sharing", feature = "dynamic"))]
pub unsafe fn enqueue_release_dx9_objects_intel(
    command_queue: cl_command_queue,
    num_objects: cl_uint,
    mem_objects: *const cl_mem,
    num_events_in_wait_list: cl_uint,
    event_wait_list: *const cl_event,
) -> Result<cl_event, cl_int> {
    let platform = crate::command_queue::get_platform_id(command_queue)?;
    let mut event: cl_event = ptr::null_mut();
    let status: cl_int = cl_call_ext!(
        platform,
        clEnqueueReleaseDX9ObjectsINTEL(
            command_queue,
            num_objects,
            mem_objects,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueReleaseDX9ObjectsINTEL_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

#[cfg(any(
    feature = "cl_khr_dx9_media_sharing",
    feature = "cl_intel_dx9_media_sharing",
    feature = "dynamic"
))]
pub unsafe fn get_supported_dx9_media_surface_formats_intel(
    context: cl_context,
    flags: cl_mem_flags,
    image_type: cl_mem_object_type,
    plane: cl_uint,
) -> Result<Vec<cl_uint>, cl_int> {
    let platform = crate::context::get_platform_id(context)?;
    let mut count: cl_uint = 0;
    let status: cl_int = cl_call_ext!(
        platform,
        clGetSupportedDX9MediaSurfaceFormatsINTEL(
            context,
            flags,
            image_type,
            plane,
            0,
            ptr::null_mut(),
            &raw mut count,
        ),
        clGetSupportedDX9MediaSurfaceFormatsINTEL_t
    );
    if CL_SUCCESS != status {
        Err(status)
    } else if 0 < count {
        // Get the dx9 formats.
        let len = count as usize;
        let mut ids: Vec<cl_uint> = Vec::with_capacity(len);
        let status: cl_int = cl_call_ext!(
            platform,
            clGetSupportedDX9MediaSurfaceFormatsINTEL(
                context,
                flags,
                image_type,
                plane,
                count,
                ids.as_mut_ptr(),
                ptr::null_mut(),
            ),
            clGetSupportedDX9MediaSurfaceFormatsINTEL_t
        );
        if CL_SUCCESS == status {
            Ok(ids)
        } else {
            Err(status)
        }
    } else {
        Ok(Vec::default())
    }
}
