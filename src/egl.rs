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

//! `OpenCL` `OpenGL` ES Interoperability API.

pub use opencl_sys::cl_egl::*;

pub use opencl_sys::{
    CL_INVALID_VALUE, CL_SUCCESS, cl_command_queue, cl_context, cl_event, cl_int, cl_mem,
    cl_mem_flags, cl_platform_id, cl_uint,
};

use crate::cl_call_ext;
use crate::platform::get_extension_function_address_for_platform;
#[allow(unused_imports)]
use std::ptr;

/// Create an `OpenCL` image object, from the `EGLImage` source provided as image.
/// Requires the `cl_khr_egl_image` extension.
/// Calls `clCreateFromEGLImageKHR` to create an `OpenCL` memory object.
///
/// * `platform` - the `cl_platform_id` of the context `OpenCL` platform.
/// * `context` - a valid `OpenCL` context created from an `OpenGL` context.
/// * `display` - should be of type `EGLDisplay`, cast into the type `CLeglDisplayKHR`
/// * `image` - should be of type `EGLImageKHR`, cast into the type `CLeglImageKHR`.
/// * `flags` -  usage information about the memory object being created.
/// * `properties` - a null terminated list of property names and their
///   corresponding values.
///
/// returns a Result containing the new `OpenCL` image object
/// or the error code from the `OpenCL` C API function.
///
/// # Safety
///
/// This is unsafe because `cl_context` is a raw pointer.
#[cfg(any(feature = "cl_khr_egl_image", feature = "dynamic"))]
#[inline]
pub unsafe fn create_from_egl_image(
    platform: cl_platform_id,
    context: cl_context,
    display: CLeglDisplayKHR,
    image: CLeglImageKHR,
    flags: cl_mem_flags,
    properties: *const cl_egl_image_properties_khr,
) -> Result<cl_mem, cl_int> {
    let mut status: cl_int = CL_INVALID_VALUE;
    let mem = cl_call_ext!(
        platform,
        clCreateFromEGLImageKHR(context, display, image, flags, properties, &raw mut status),
        clCreateFromEGLImageKHR_t
    );
    if CL_SUCCESS == status {
        Ok(mem)
    } else {
        Err(status)
    }
}

/// Acquire `OpenCL` memory objects that have been created from EGL resources.
/// Requires the `cl_khr_egl_image` extension.
/// Calls `clEnqueueAcquireEGLObjectsKHR`.
///
/// * `platform` - the `cl_platform_id` of the context `OpenCL` platform.
/// * `command_queue` - a valid `OpenCL` `command_queue`.
/// * `num_objects` - the number of memory objects to acquire.
/// * `mem_objects` - the memory objects to acquire.
/// * `num_events_in_wait_list` - the number of events in the wait list.
/// * `event_wait_list` - the wait list events.
///
/// returns a Result containing the new `OpenCL` event
/// or the error code from the `OpenCL` C API function.
///
/// # Safety
///
/// This is unsafe because `command_queue` is a raw pointer.
#[cfg(any(feature = "cl_khr_egl_image", feature = "dynamic"))]
#[inline]
pub unsafe fn enqueue_acquire_egl_objects(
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
        clEnqueueAcquireEGLObjectsKHR(
            command_queue,
            num_objects,
            mem_objects,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueAcquireEGLObjectsKHR_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

/// Release `OpenCL` memory objects that have been created from EGL resources.
/// Requires the `cl_khr_egl_image` extension.
/// Calls `clEnqueueReleaseEGLObjectsKHR`.
///
/// * `platform` - the `cl_platform_id` of the context `OpenCL` platform.
/// * `command_queue` - a valid `OpenCL` `command_queue`.
/// * `num_objects` - the number of memory objects to acquire.
/// * `mem_objects` - the memory objects to acquire.
/// * `num_events_in_wait_list` - the number of events in the wait list.
/// * `event_wait_list` - the wait list events.
///
/// returns a Result containing the new `OpenCL` event
/// or the error code from the `OpenCL` C API function.
///
/// # Safety
///
/// This is unsafe because `command_queue` is a raw pointer.
#[cfg(any(feature = "cl_khr_egl_image", feature = "dynamic"))]
#[inline]
pub unsafe fn enqueue_release_egl_objects(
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
        clEnqueueReleaseEGLObjectsKHR(
            command_queue,
            num_objects,
            mem_objects,
            num_events_in_wait_list,
            event_wait_list,
            &raw mut event,
        ),
        clEnqueueReleaseEGLObjectsKHR_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}

/// Create an event object linked to an EGL fence sync object.
/// Requires the `cl_khr_egl_event` extension
/// Calls `clCreateEventFromEGLSyncKHR`.
///
/// * `platform` - the `cl_platform_id` of the context `OpenCL` platform.
/// * `context` - a valid `OpenCL` context.
/// * `sync` - the handle to an `EGLSync` object.
/// * `display` - the handle to an `EGLDisplay`.
///
/// returns a Result containing the new `OpenCL` event
/// or the error code from the `OpenCL` C API function.
///
/// # Safety
///
/// This is unsafe because context is a raw pointer.
#[cfg(any(feature = "cl_khr_egl_event", feature = "dynamic"))]
#[inline]
pub unsafe fn create_event_from_egl_sync_khr(
    platform: cl_platform_id,
    context: cl_context,
    sync: CLeglSyncKHR,
    display: CLeglDisplayKHR,
) -> Result<cl_event, cl_int> {
    let mut status: cl_int = CL_INVALID_VALUE;
    let event: cl_event = cl_call_ext!(
        platform,
        clCreateEventFromEGLSyncKHR(context, sync, display, &raw mut status),
        clCreateEventFromEGLSyncKHR_t
    );
    if CL_SUCCESS == status {
        Ok(event)
    } else {
        Err(status)
    }
}
