// Copyright (c) 2020-2025 Via Technology Ltd.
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

//! `OpenCL` Program Object API.

#![allow(unused_unsafe)]
#![allow(non_camel_case_types)]
#![allow(clippy::not_unsafe_ptr_arg_deref, clippy::wildcard_in_or_patterns)]

pub use opencl_sys::{
    CL_BUILD_ERROR, CL_BUILD_IN_PROGRESS, CL_BUILD_NONE, CL_BUILD_SUCCESS, CL_FALSE,
    CL_INVALID_VALUE, CL_PROGRAM_BINARIES, CL_PROGRAM_BINARY_SIZES, CL_PROGRAM_BINARY_TYPE,
    CL_PROGRAM_BINARY_TYPE_COMPILED_OBJECT, CL_PROGRAM_BINARY_TYPE_EXECUTABLE,
    CL_PROGRAM_BINARY_TYPE_LIBRARY, CL_PROGRAM_BINARY_TYPE_NONE,
    CL_PROGRAM_BUILD_GLOBAL_VARIABLE_TOTAL_SIZE, CL_PROGRAM_BUILD_LOG, CL_PROGRAM_BUILD_OPTIONS,
    CL_PROGRAM_BUILD_STATUS, CL_PROGRAM_CONTEXT, CL_PROGRAM_DEVICES, CL_PROGRAM_IL,
    CL_PROGRAM_KERNEL_NAMES, CL_PROGRAM_NUM_DEVICES, CL_PROGRAM_NUM_KERNELS,
    CL_PROGRAM_REFERENCE_COUNT, CL_PROGRAM_SOURCE, CL_SUCCESS, CL_TRUE, cl_context, cl_device_id,
    cl_int, cl_platform_id, cl_program, cl_program_build_info, cl_program_info, cl_uchar, cl_uint,
};

use super::info_type::InfoType;
use super::{
    api_info_size, api_info_value, api_info_vector, api2_info_size, api2_info_value,
    api2_info_vector,
};
use libc::{c_char, c_uchar, c_void, intptr_t, size_t};
use std::ffi::CStr;
use std::mem;
use std::ptr;

// Missing from cl_sys
pub const CL_PROGRAM_SCOPE_GLOBAL_CTORS_PRESENT: cl_program_info = 0x116A;
pub const CL_PROGRAM_SCOPE_GLOBAL_DTORS_PRESENT: cl_program_info = 0x116B;

/// Create an `OpenCL` program object for a context and load source code into that object.
/// Calls `clCreateProgramWithSource` to create an `OpenCL` program object.
///
/// * `context` - a valid `OpenCL` context.
/// * `sources` - an array of slices of source code strings.
///
/// returns a Result containing the new `OpenCL` program object
/// or the error code from the `OpenCL` C API function.
#[allow(clippy::cast_possible_truncation)]
#[inline]
pub fn create_program_with_source(
    context: cl_context,
    sources: &[&str],
) -> Result<cl_program, cl_int> {
    let lengths: Vec<size_t> = sources.iter().map(|src| src.len()).collect();
    let mut status: cl_int = CL_INVALID_VALUE;
    let program: cl_program = unsafe {
        cl_call!(clCreateProgramWithSource(
            context,
            sources.len() as cl_uint,
            sources.as_ptr().cast::<*const c_char>(),
            lengths.as_ptr(),
            &raw mut status,
        ))
    };

    if CL_SUCCESS == status {
        Ok(program)
    } else {
        Err(status)
    }
}

/// Create an `OpenCL` program object for a context and load binary bits into that object.
/// Calls `clCreateProgramWithBinary` to create an `OpenCL` program object.
///
/// * `context` - a valid `OpenCL` context.
/// * `devices` - a slice of devices that are in context.
/// * `binaries` - a slice of program binaries slices.
///
/// returns a Result containing the new `OpenCL` program object
/// or the error code from the `OpenCL` C API function.
///
/// # Safety
///
/// This is unsafe when a device is not a member of context.
#[allow(clippy::cast_possible_truncation)]
pub unsafe fn create_program_with_binary(
    context: cl_context,
    devices: &[cl_device_id],
    binaries: &[&[u8]],
) -> Result<cl_program, cl_int> {
    let binaries_length = binaries.len();
    let lengths: Vec<size_t> = binaries.iter().map(|bin| bin.len()).collect();
    let mut binary_status: Vec<cl_int> = Vec::with_capacity(binaries_length);
    let mut status: cl_int = CL_INVALID_VALUE;
    let program: cl_program = cl_call!(clCreateProgramWithBinary(
        context,
        devices.len() as cl_uint,
        devices.as_ptr(),
        lengths.as_ptr(),
        binaries.as_ptr().cast::<*const c_uchar>(),
        binary_status.as_mut_ptr(),
        &raw mut status,
    ));
    if CL_SUCCESS == status {
        Ok(program)
    } else {
        Err(status)
    }
}

/// Create an `OpenCL` program object for a context and  loads the information
/// related to the built-in kernels into that object.
///
/// Calls `clCreateProgramWithBuiltInKernels` to create an `OpenCL` program object.
///
/// * `context` - a valid `OpenCL` context.
/// * `devices` - a slice of devices that are in context.
/// * `kernel_names` - a semi-colon separated list of built-in kernel names.
///
/// returns a Result containing the new `OpenCL` program object
/// or the error code from the `OpenCL` C API function.
///
/// # Safety
///
/// This is unsafe when a device is not a member of context.
#[cfg(any(feature = "CL_VERSION_1_2", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
#[inline]
pub unsafe fn create_program_with_builtin_kernels(
    context: cl_context,
    devices: &[cl_device_id],
    kernel_names: &CStr,
) -> Result<cl_program, cl_int> {
    let mut status: cl_int = CL_INVALID_VALUE;
    let program: cl_program = cl_call!(clCreateProgramWithBuiltInKernels(
        context,
        devices.len() as cl_uint,
        devices.as_ptr(),
        kernel_names.as_ptr(),
        &raw mut status,
    ));
    if CL_SUCCESS == status {
        Ok(program)
    } else {
        Err(status)
    }
}

/// Create an `OpenCL` program object for a context and load code in an intermediate
/// language into that object.
/// Calls `clCreateProgramWithIL` to create an `OpenCL` program object.
/// `CL_VERSION_2_1`
///
/// * `context` - a valid `OpenCL` context.
/// * `il` - a slice of program intermediate language code.
///
/// returns a Result containing the new `OpenCL` program object
/// or the error code from the `OpenCL` C API function.
#[cfg(any(feature = "CL_VERSION_2_1", feature = "dynamic"))]
#[inline]
pub fn create_program_with_il(context: cl_context, il: &[u8]) -> Result<cl_program, cl_int> {
    let mut status: cl_int = CL_INVALID_VALUE;
    let program: cl_program = unsafe {
        cl_call!(clCreateProgramWithIL(
            context,
            il.as_ptr().cast::<c_void>(),
            il.len() as size_t,
            &raw mut status,
        ))
    };
    if CL_SUCCESS == status {
        Ok(program)
    } else {
        Err(status)
    }
}

/// Retain an `OpenCL` program.
/// Calls `clRetainProgram` to increment the program reference count.
///
/// * `program` - the `OpenCL` program.
///
/// returns an empty Result or the error code from the `OpenCL` C API function.
///
/// # Safety
///
/// This function is unsafe because it changes the `OpenCL` object reference count.
#[inline]
pub unsafe fn retain_program(program: cl_program) -> Result<(), cl_int> {
    let status: cl_int = cl_call!(clRetainProgram(program));
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

/// Release an `OpenCL` program.
/// Calls `clReleaseProgram` to decrement the program reference count.
///
/// * `program` - the `OpenCL` program.
///
/// returns an empty Result or the error code from the `OpenCL` C API function.
///
/// # Safety
///
/// This function is unsafe because it changes the `OpenCL` object reference count.
#[inline]
pub unsafe fn release_program(program: cl_program) -> Result<(), cl_int> {
    let status: cl_int = cl_call!(clReleaseProgram(program));
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

/// Build (compile & link) a program executable.
/// Calls `clBuildProgram` to build an `OpenCL` program object.
///
/// * `program` - a valid `OpenCL` program.
/// * `devices` - a slice of devices that are in context.
/// * `options` - the build options in a null-terminated string.
/// * `pfn_notify` - an optional function pointer to a notification routine.
/// * `user_data` - passed as an argument when `pfn_notify` is called, or `ptr::null_mut()`.
///
/// returns a Result containing the new `OpenCL` program object
/// or the error code from the `OpenCL` C API function.
#[allow(clippy::cast_possible_truncation)]
#[inline]
pub fn build_program(
    program: cl_program,
    devices: &[cl_device_id],
    options: &CStr,
    pfn_notify: Option<unsafe extern "C" fn(cl_program, *mut c_void)>,
    user_data: *mut c_void,
) -> Result<(), cl_int> {
    let status: cl_int = unsafe {
        let devices_ptr = if devices.is_empty() {
            ptr::null()
        } else {
            devices.as_ptr()
        };
        cl_call!(clBuildProgram(
            program,
            devices.len() as cl_uint,
            devices_ptr,
            options.as_ptr(),
            pfn_notify,
            user_data,
        ))
    };
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

/// Compile a program’s source for the devices the `OpenCL` context associated
/// with the program.
/// Calls clCompileProgram to compile an `OpenCL` program object.
///
/// * `program` - a valid `OpenCL` program.
/// * `devices` - a slice of devices that are in context.
/// * `options` - the compilation options in a null-terminated string.
/// * `input_headers` - a slice of programs that describe headers in the `input_headers`.
/// * `header_include_names` - an array that has a one to one correspondence with
///   `input_headers`.
/// * `pfn_notify` - an optional function pointer to a notification routine.
/// * `user_data` - passed as an argument when `pfn_notify` is called, or `ptr::null_mut()`.
///
/// returns a Result containing the new `OpenCL` program object
/// or the error code from the `OpenCL` C API function.
///
/// # Panics
///
/// Panics if `input_headers.len()` != `header_include_names.len()`.
#[cfg(any(feature = "CL_VERSION_1_2", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
#[inline]
pub fn compile_program(
    program: cl_program,
    devices: &[cl_device_id],
    options: &CStr,
    input_headers: &[cl_program],
    header_include_names: &[&CStr],
    pfn_notify: Option<unsafe extern "C" fn(program: cl_program, user_data: *mut c_void)>,
    user_data: *mut c_void,
) -> Result<(), cl_int> {
    assert_eq!(input_headers.len(), header_include_names.len());
    let status: cl_int = unsafe {
        let devices_ptr = if devices.is_empty() {
            ptr::null()
        } else {
            devices.as_ptr()
        };
        let input_headers_ptr = if input_headers.is_empty() {
            ptr::null()
        } else {
            input_headers.as_ptr()
        };
        let header_include_names_ptr = if header_include_names.is_empty() {
            ptr::null()
        } else {
            header_include_names.as_ptr()
        };
        cl_call!(clCompileProgram(
            program,
            devices.len() as cl_uint,
            devices_ptr,
            options.as_ptr(),
            input_headers.len() as cl_uint,
            input_headers_ptr,
            header_include_names_ptr.cast::<*const c_char>(),
            pfn_notify,
            user_data,
        ))
    };
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

/// Link a set of compiled program objects and libraries for the devices in the
/// `OpenCL` context associated with the program.
/// Calls clLinkProgram to link an `OpenCL` program object.
///
/// * `context` - a valid `OpenCL` context.
/// * `devices` - a slice of devices that are in context.
/// * `options` - the link options in a null-terminated string.
/// * `input_programs` - a slice of programs that are to be linked to create the program executable.
/// * `pfn_notify` - an optional function pointer to a notification routine.
/// * `user_data` - passed as an argument when `pfn_notify` is called, or `ptr::null_mut()`.
///
/// returns a Result containing the new `OpenCL` program object
/// or the error code from the `OpenCL` C API function.
///
/// # Panics
///
/// Panics if `input_programs.is_empty()`.
///
/// # Safety
///
/// This is unsafe when a device is not a member of context.
#[cfg(any(feature = "CL_VERSION_1_2", feature = "dynamic"))]
#[allow(clippy::cast_possible_truncation)]
#[inline]
pub unsafe fn link_program(
    context: cl_context,
    devices: &[cl_device_id],
    options: &CStr,
    input_programs: &[cl_program],
    pfn_notify: Option<unsafe extern "C" fn(program: cl_program, user_data: *mut c_void)>,
    user_data: *mut c_void,
) -> Result<cl_program, cl_int> {
    assert_ne!(input_programs, []);
    let devices_ptr = if devices.is_empty() {
        ptr::null()
    } else {
        devices.as_ptr()
    };
    let mut status: cl_int = CL_INVALID_VALUE;
    let programme: cl_program = cl_call!(clLinkProgram(
        context,
        devices.len() as cl_uint,
        devices_ptr,
        options.as_ptr(),
        input_programs.len() as cl_uint,
        input_programs.as_ptr(),
        pfn_notify,
        user_data,
        &raw mut status,
    ));
    if CL_SUCCESS == status {
        Ok(programme)
    } else {
        Err(status)
    }
}

/// Set the value of a specialization constant.
/// Calls `clSetProgramSpecializationConstant`.
/// `CL_VERSION_2_2`
///
/// * `program` - the program.
/// * `spec_id` - the specialization constant whose value will be set.
/// * `spec_size` - size in bytes of the data pointed to by `spec_value`.
/// * `spec_value` - pointer to the memory location that contains the value
///   of the specialization constant.
///
/// returns an empty Result or the error code from the `OpenCL` C API function.
///
/// # Safety
///
/// This function is unsafe because `spec_size` and `spec_value` must be valid.
#[cfg(any(feature = "CL_VERSION_2_2", feature = "dynamic"))]
#[inline]
pub unsafe fn set_program_specialization_constant(
    program: cl_program,
    spec_id: cl_uint,
    spec_size: size_t,
    spec_value: *const c_void,
) -> Result<(), cl_int> {
    let status: cl_int = cl_call!(clSetProgramSpecializationConstant(
        program, spec_id, spec_size, spec_value
    ));
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

/// Release the resources allocated by the `OpenCL` compiler for platform.
/// Calls clUnloadPlatformCompiler.
///
/// * `platform` - the platform.
///
/// returns an empty Result or the error code from the `OpenCL` C API function.
///
/// # Safety
///
/// This function is unsafe because the platform compiler is not valid after this call.
#[cfg(any(feature = "CL_VERSION_1_2", feature = "dynamic"))]
#[inline]
pub unsafe fn unload_platform_compiler(platform: cl_platform_id) -> Result<(), cl_int> {
    let status: cl_int = cl_call!(clUnloadPlatformCompiler(platform));
    if CL_SUCCESS == status {
        Ok(())
    } else {
        Err(status)
    }
}

/// Get data about an `OpenCL` program.
/// Calls clGetProgramInfo to get the desired data about the program.
pub fn get_program_data(
    program: cl_program,
    param_name: cl_program_info,
) -> Result<Vec<u8>, cl_int> {
    api_info_size!(get_size, clGetProgramInfo);
    let size = get_size(program, param_name)?;
    api_info_vector!(get_vector, u8, clGetProgramInfo);
    get_vector(program, param_name, size)
}

/// Get specific information about an `OpenCL` program.
/// Calls clGetProgramInfo to get the desired information about the program.
///
/// * `program` - the `OpenCL` program.
/// * `param_name` - the type of program information being queried, see:
///   [Program Object Queries](https://www.khronos.org/registry/OpenCL/specs/3.0-unified/html/OpenCL_API.html#program-info-table).
///
/// returns a Result containing the desired information in an `InfoType` enum
/// or the error code from the `OpenCL` C API function.
pub fn get_program_info(
    program: cl_program,
    param_name: cl_program_info,
) -> Result<InfoType, cl_int> {
    api_info_size!(get_size, clGetProgramInfo);

    match param_name {
        CL_PROGRAM_REFERENCE_COUNT
        | CL_PROGRAM_NUM_DEVICES
        | CL_PROGRAM_SCOPE_GLOBAL_CTORS_PRESENT // CL_VERSION_2_2 only
        | CL_PROGRAM_SCOPE_GLOBAL_DTORS_PRESENT // CL_VERSION_2_2 only
        => {
            api_info_value!(get_value, cl_uint, clGetProgramInfo);
            Ok(InfoType::Uint(get_value(program, param_name)?))
        }

        CL_PROGRAM_CONTEXT => {
            api_info_value!(get_value, intptr_t, clGetProgramInfo);
            Ok(InfoType::Ptr(get_value(program, param_name)?))
        }

        CL_PROGRAM_DEVICES => {
            api_info_vector!(get_vec, intptr_t, clGetProgramInfo);
            let size = get_size(program, param_name)?;
            Ok(InfoType::VecIntPtr(get_vec(program, param_name, size)?))
        }

        CL_PROGRAM_BINARY_SIZES => {
            api_info_vector!(get_vec, size_t, clGetProgramInfo);
            let size = get_size(program, param_name)?;
            Ok(InfoType::VecSize(get_vec(program, param_name, size)?))
        }

        CL_PROGRAM_BINARIES => {
            // Gets the binaries for all the devices in the context

            // get the binary sizes, as the case above
            api_info_vector!(get_size_vec, size_t, clGetProgramInfo);
            let size = get_size(program, CL_PROGRAM_BINARY_SIZES as cl_program_info)?;
            let binary_sizes = get_size_vec(program, CL_PROGRAM_BINARY_SIZES as cl_program_info, size)?;

            // A vector of vectors to hold the binaries of each device
            let binaries = binary_sizes.into_iter().map(|size| {
                vec![0u8; size]
            }).collect::<Vec<Vec<u8>>>();

            // Create a vector of pointers to the vectors in binaries
            let mut binary_ptrs = binaries.iter().map(|vec| {
                vec.as_ptr()
            }).collect::<Vec<_>>();

            let status = unsafe {
                cl_call!(clGetProgramInfo(
                    program,
                    param_name,
                    binary_ptrs.len() * mem::size_of::<*mut c_void>(),
                    binary_ptrs.as_mut_ptr().cast(),
                    ptr::null_mut(),
                ))
            };
            if CL_SUCCESS == status {
                Ok(InfoType::VecVecUchar(binaries))
            } else {
                Err(status)
            }
        }

        CL_PROGRAM_NUM_KERNELS => {
            api_info_value!(get_value, size_t, clGetProgramInfo);
            Ok(InfoType::Size(get_value(program, param_name)?))
        }

        CL_PROGRAM_SOURCE
        | CL_PROGRAM_KERNEL_NAMES
        | CL_PROGRAM_IL
        | _ => {
            Ok(InfoType::VecUchar(get_program_data(program, param_name)?))
        }
    }
}

/// Get data about an `OpenCL` program build.
/// Calls clGetProgramBuildInfo to get the desired data about the program build.
pub fn get_program_build_data(
    program: cl_program,
    device: cl_device_id,
    param_name: cl_program_info,
) -> Result<Vec<u8>, cl_int> {
    api2_info_size!(get_size, cl_device_id, clGetProgramBuildInfo);
    let size = get_size(program, device, param_name)?;
    api2_info_vector!(get_vector, cl_device_id, u8, clGetProgramBuildInfo);
    get_vector(program, device, param_name, size)
}

/// Get specific information about an `OpenCL` program build.
/// Calls clGetProgramBuildInfo to get the desired information about the program build.
///
/// * `program` - the `OpenCL` program.
/// * `device` - -the device for which build information is being queried.
/// * `param_name` - the type of program build information being queried, see:
///   [Program Build Queries](https://www.khronos.org/registry/OpenCL/specs/3.0-unified/html/OpenCL_API.html#program-build-info-table).
///
/// returns a Result containing the desired information in an `InfoType` enum
/// or the error code from the `OpenCL` C API function.
pub fn get_program_build_info(
    program: cl_program,
    device: cl_device_id,
    param_name: cl_program_build_info,
) -> Result<InfoType, cl_int> {
    match param_name {
        CL_PROGRAM_BUILD_STATUS => {
            api2_info_value!(
                get_device_value,
                cl_device_id,
                cl_int,
                clGetProgramBuildInfo
            );
            Ok(InfoType::Int(get_device_value(
                program, device, param_name,
            )?))
        }

        CL_PROGRAM_BINARY_TYPE => {
            api2_info_value!(
                get_device_value,
                cl_device_id,
                cl_uint,
                clGetProgramBuildInfo
            );
            Ok(InfoType::Uint(get_device_value(
                program, device, param_name,
            )?))
        }

        // CL_VERSION_2_0
        CL_PROGRAM_BUILD_GLOBAL_VARIABLE_TOTAL_SIZE => {
            api2_info_value!(
                get_device_value,
                cl_device_id,
                size_t,
                clGetProgramBuildInfo
            );
            Ok(InfoType::Size(get_device_value(
                program, device, param_name,
            )?))
        }

        CL_PROGRAM_BUILD_OPTIONS | CL_PROGRAM_BUILD_LOG | _ => Ok(InfoType::VecUchar(
            get_program_build_data(program, device, param_name)?,
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::context::{create_context, release_context};
    use crate::device::{
        CL_DEVICE_TYPE_ALL, CL_DEVICE_TYPE_GPU, CL_DEVICE_VERSION, get_device_ids, get_device_info,
    };
    use crate::error_codes::error_text;
    #[allow(unused_imports)]
    use crate::info_type::{get_major_version_character, get_minor_version_character};
    use crate::platform::{CL_PLATFORM_VERSION, get_platform_ids, get_platform_info};
    use std::ffi::CString;
    use std::fs;

    #[test]
    fn test_program() {
        let platform_ids = get_platform_ids().unwrap();

        let mut platform_id = platform_ids[0];
        let mut device_count: usize = 0;

        // Search for a platform with the most devices
        for p in platform_ids {
            let ids = get_device_ids(p, CL_DEVICE_TYPE_ALL).unwrap();
            let count = ids.len();
            if device_count < count {
                device_count = count;
                platform_id = p;
            }
        }

        println!("Platform device_count: {}", device_count);

        let device_ids = get_device_ids(platform_id, CL_DEVICE_TYPE_ALL).unwrap();
        let device_id = device_ids[0];

        let context = create_context(&device_ids, ptr::null(), None, ptr::null_mut());
        let context = context.unwrap();

        let source = r#"
            kernel void saxpy_float (global float* z,
                global float const* x,
                global float const* y,
                float a)
            {
            size_t i = get_global_id(0);
            z[i] = a*x[i] + y[i];
            }
        "#;

        // Convert source to an array
        let sources = [source];
        let program = create_program_with_source(context, &sources).unwrap();

        let value = get_program_info(program, CL_PROGRAM_REFERENCE_COUNT).unwrap();
        let value = cl_uint::from(value);
        println!("CL_PROGRAM_REFERENCE_COUNT: {}", value);
        assert!(0 < value);

        let value = get_program_info(program, CL_PROGRAM_CONTEXT).unwrap();
        let value = intptr_t::from(value);
        println!("CL_PROGRAM_CONTEXT: {}", value);
        assert!(0 < value);

        let value = get_program_info(program, CL_PROGRAM_NUM_DEVICES).unwrap();
        let value = cl_uint::from(value);
        println!("CL_PROGRAM_NUM_DEVICES: {}", value);
        assert!(0 < value);

        let value = get_program_info(program, CL_PROGRAM_DEVICES).unwrap();
        let value = Vec::<intptr_t>::from(value);
        println!("CL_PROGRAM_DEVICES: {}", value.len());
        assert!(0 < value.len());

        let value = get_program_info(program, CL_PROGRAM_SOURCE).unwrap();
        let value = String::from(value);
        println!("CL_PROGRAM_SOURCE: {}", value);
        assert!(0 < value.len());

        let options = CString::default();
        let empty_device_ids = Vec::new();
        build_program(program, &empty_device_ids, &options, None, ptr::null_mut()).unwrap();

        let value = get_program_build_info(program, device_id, CL_PROGRAM_BUILD_STATUS).unwrap();
        let value: cl_int = From::from(value);
        println!("CL_PROGRAM_BUILD_STATUS: {}", value);
        assert_eq!(CL_BUILD_SUCCESS, value);

        let value = get_program_build_info(program, device_id, CL_PROGRAM_BUILD_OPTIONS).unwrap();
        let value = String::from(value);
        println!("CL_PROGRAM_BUILD_OPTIONS: {}", value);

        let value = get_program_build_info(program, device_id, CL_PROGRAM_BUILD_LOG).unwrap();
        let value = String::from(value);
        println!("CL_PROGRAM_BUILD_LOG: {}", value);

        let value = get_program_build_info(program, device_id, CL_PROGRAM_BINARY_TYPE).unwrap();
        let value = cl_uint::from(value);
        println!("CL_PROGRAM_BINARY_TYPE: {:?}", value);
        assert_eq!(CL_PROGRAM_BINARY_TYPE_EXECUTABLE as cl_uint, value);

        #[cfg(any(feature = "CL_VERSION_2_0", feature = "dynamic"))]
        match get_program_build_info(
            program,
            device_id,
            CL_PROGRAM_BUILD_GLOBAL_VARIABLE_TOTAL_SIZE,
        ) {
            Ok(value) => {
                let value = size_t::from(value);
                println!("CL_PROGRAM_BUILD_GLOBAL_VARIABLE_TOTAL_SIZE: {:?}", value)
            }
            Err(e) => println!(
                "OpenCL error, CL_PROGRAM_BUILD_GLOBAL_VARIABLE_TOTAL_SIZE: {}",
                error_text(e)
            ),
        }

        let value = get_program_info(program, CL_PROGRAM_BINARY_SIZES).unwrap();
        let value = Vec::<size_t>::from(value);
        println!("CL_PROGRAM_BINARY_SIZES: {}", value.len());
        println!("CL_PROGRAM_BINARY_SIZES: {:?}", value);
        assert!(0 < value.len());

        let value = get_program_info(program, CL_PROGRAM_BINARIES).unwrap();
        // println!("CL_PROGRAM_BINARIES: {:?}", value);
        let value = Vec::<Vec<u8>>::from(value);
        println!("CL_PROGRAM_BINARIES count: {}", value.len());
        println!("CL_PROGRAM_BINARIES length[0]: {}", value[0].len());
        assert!(0 < value.len());

        let value = get_program_info(program, CL_PROGRAM_NUM_KERNELS).unwrap();
        let value = size_t::from(value);
        println!("CL_PROGRAM_NUM_KERNELS: {}", value);
        assert!(0 < value);

        let value = get_program_info(program, CL_PROGRAM_KERNEL_NAMES).unwrap();
        let value = String::from(value);
        println!("CL_PROGRAM_KERNEL_NAMES: {}", value);
        assert!(0 < value.len());

        #[cfg(any(feature = "CL_VERSION_2_1", feature = "dynamic"))]
        match get_program_info(program, CL_PROGRAM_IL) {
            Ok(value) => {
                let value = String::from(value);
                println!("CL_PROGRAM_IL: {}", value)
            }
            Err(e) => println!("OpenCL error, CL_PROGRAM_IL: {}", error_text(e)),
        };

        #[cfg(any(feature = "CL_VERSION_2_2", feature = "dynamic"))]
        match get_program_info(program, CL_PROGRAM_SCOPE_GLOBAL_CTORS_PRESENT) {
            Ok(value) => {
                let value = cl_uint::from(value);
                println!("CL_PROGRAM_SCOPE_GLOBAL_CTORS_PRESENT: {}", value)
            }
            Err(e) => println!(
                "OpenCL error, CL_PROGRAM_SCOPE_GLOBAL_CTORS_PRESENT: {}",
                error_text(e)
            ),
        };

        #[cfg(any(feature = "CL_VERSION_2_2", feature = "dynamic"))]
        match get_program_info(program, CL_PROGRAM_SCOPE_GLOBAL_CTORS_PRESENT) {
            Ok(value) => {
                let value = cl_uint::from(value);
                println!("CL_PROGRAM_SCOPE_GLOBAL_DTORS_PRESENT: {}", value)
            }
            Err(e) => println!(
                "OpenCL error, CL_PROGRAM_SCOPE_GLOBAL_DTORS_PRESENT: {}",
                error_text(e)
            ),
        };

        #[cfg(any(feature = "CL_VERSION_1_2", feature = "dynamic"))]
        if let Err(e) = unsafe { unload_platform_compiler(platform_id) } {
            println!("OpenCL error, clUnloadPlatformCompiler: {}", error_text(e));
        }

        unsafe {
            release_program(program).unwrap();
            release_context(context).unwrap();
        }
    }

    #[test]
    fn test_compile_and_link_program() {
        let platform_ids = get_platform_ids().unwrap();

        let mut platform_id = platform_ids[0];
        let mut device_count: usize = 0;

        // Search for a platform with the most devices
        for p in platform_ids {
            let ids = get_device_ids(p, CL_DEVICE_TYPE_ALL).unwrap();
            let count = ids.len();
            if device_count < count {
                device_count = count;
                platform_id = p;
            }
        }

        println!("Platform device_count: {}", device_count);

        let device_ids = get_device_ids(platform_id, CL_DEVICE_TYPE_ALL).unwrap();

        let context = create_context(&device_ids, ptr::null(), None, ptr::null_mut());
        let context = context.unwrap();

        let source = r#"
            kernel void saxpy_float (global float* z,
                global float const* x,
                global float const* y,
                float a)
            {
            size_t i = get_global_id(0);
            z[i] = a*x[i] + y[i];
            }
        "#;

        // Convert source to an array
        let sources = [source];
        let program = create_program_with_source(context, &sources).unwrap();

        use std::ffi::CString;
        let no_options = CString::new("").unwrap();
        compile_program(
            program,
            &device_ids,
            &no_options,
            &[],
            &[],
            None,
            ptr::null_mut(),
        )
        .unwrap();

        let programs = [program];
        unsafe {
            link_program(
                context,
                &device_ids,
                &no_options,
                &programs,
                None,
                ptr::null_mut(),
            )
            .unwrap()
        };

        unsafe {
            release_program(program).unwrap();
            release_context(context).unwrap();
        }
    }

    #[cfg(any(feature = "CL_VERSION_2_1", feature = "dynamic"))]
    #[test]
    fn test_create_and_build_spirv_program() {
        let platform_ids = get_platform_ids().unwrap();

        // Choose the first device that supports OpenCL 2.1 or above
        let mut device_id: Option<cl_device_id> = None;
        'outer: for id in platform_ids {
            let platform_version: Vec<u8> =
                get_platform_info(id, CL_PLATFORM_VERSION).unwrap().into();
            let ver_major = get_major_version_character(&platform_version).unwrap();
            let ver_minor = get_minor_version_character(&platform_version).unwrap();
            let platform_is_opencl_3 = ver_major == b'3' || ver_major == b'2' && ver_minor != b'0';
            if platform_is_opencl_3 {
                let device_ids = get_device_ids(id, CL_DEVICE_TYPE_GPU).unwrap();
                for id in device_ids {
                    let device_version: Vec<u8> =
                        get_device_info(id, CL_DEVICE_VERSION).unwrap().into();
                    let ver_major = get_major_version_character(&device_version).unwrap();
                    let ver_minor = get_minor_version_character(&device_version).unwrap();
                    let device_is_opencl_3 =
                        ver_major == b'3' || ver_major == b'2' && ver_minor != b'0';
                    if device_is_opencl_3 {
                        device_id = Some(id);
                        break 'outer;
                    }
                }
            }
        }

        if let Some(device_id) = device_id {
            let device_ids = vec![device_id];
            let context = create_context(&device_ids, ptr::null(), None, ptr::null_mut()).unwrap();

            let spirv_il: Vec<u8> = fs::read("examples/saxpy_float.spv").unwrap();

            let program = create_program_with_il(context, &spirv_il).unwrap();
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
}
