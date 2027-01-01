// Copyright (c) 2020-2027 Via Technology Ltd.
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

//! `OpenCL` Platform API.

#![allow(unused_unsafe)]
#![allow(non_camel_case_types)]
#![allow(clippy::wildcard_in_or_patterns)]

pub use opencl_sys::{
    CL_PLATFORM_COMMAND_BUFFER_CAPABILITIES_KHR, CL_PLATFORM_EXTENSIONS,
    CL_PLATFORM_EXTENSIONS_WITH_VERSION, CL_PLATFORM_EXTERNAL_MEMORY_IMPORT_HANDLE_TYPES_KHR,
    CL_PLATFORM_HOST_TIMER_RESOLUTION, CL_PLATFORM_ICD_SUFFIX_KHR, CL_PLATFORM_NAME,
    CL_PLATFORM_NUMERIC_VERSION, CL_PLATFORM_PROFILE,
    CL_PLATFORM_SEMAPHORE_EXPORT_HANDLE_TYPES_KHR, CL_PLATFORM_SEMAPHORE_IMPORT_HANDLE_TYPES_KHR,
    CL_PLATFORM_SEMAPHORE_TYPES_KHR, CL_PLATFORM_SVM_TYPE_CAPABILITIES_KHR,
    CL_PLATFORM_UNLOADABLE_KHR, CL_PLATFORM_VENDOR, CL_PLATFORM_VERSION, CL_SUCCESS, cl_int,
    cl_name_version, cl_platform_id, cl_platform_info, cl_uint, cl_ulong, cl_version,
};

#[allow(unused_imports)]
use crate::error_codes::EXT_FUNCTION_NOT_AVAILABLE;
use crate::info_type::InfoType;
use crate::{api_info_size, api_info_value, api_info_vector};

use core::ffi::c_void;
use std::{
    collections::HashMap,
    ffi::CString,
    mem, ptr,
    sync::{LazyLock, RwLock},
};

/// A `HashMap` key for an extension function on a platform.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct Key {
    pub platform_id: usize,
    pub name: String,
}

/// A `HashMap` to cache of extension function pointers.
static EXTENSION_FUNCTIONS_CACHE: RwLock<LazyLock<HashMap<Key, usize>>> =
    RwLock::new(LazyLock::new(HashMap::default));

/// Get the available platforms.
/// Calls clGetPlatformIDs to get the available platform ids.
///  # Examples
/// ```
/// use cl3::platform::get_platform_ids;
///
/// let platform_ids = get_platform_ids().unwrap();
/// println!("Number of `OpenCL` platforms: {}", platform_ids.len());
/// assert!(0 < platform_ids.len());
/// ```
/// returns a Result containing a vector of available platform ids
/// or the error code from the `OpenCL` C API function.
#[allow(unused_unsafe)]
pub fn get_platform_ids() -> Result<Vec<cl_platform_id>, cl_int> {
    // Get the number of platforms
    let mut count: cl_uint = 0;
    let mut status = unsafe { cl_call!(clGetPlatformIDs(0, ptr::null_mut(), &raw mut count)) };

    if CL_SUCCESS != status {
        Err(status)
    } else if 0 < count {
        // Get the platform ids.
        let len = count as usize;
        let mut ids: Vec<cl_platform_id> = Vec::with_capacity(len);
        unsafe {
            status = cl_call!(clGetPlatformIDs(count, ids.as_mut_ptr(), ptr::null_mut()));
            ids.set_len(len);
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

/// Get data about an `OpenCL` platform.
/// Calls clGetPlatformInfo to get the desired data about the platform.
pub fn get_platform_data(
    platform: cl_platform_id,
    param_name: cl_platform_info,
) -> Result<Vec<u8>, cl_int> {
    api_info_size!(get_size, clGetPlatformInfo);
    let size = get_size(platform, param_name)?;
    api_info_vector!(get_vector, u8, clGetPlatformInfo);
    get_vector(platform, param_name, size)
}

/// Get specific information about an `OpenCL` platform.
/// Calls `clGetPlatformInfo` to get the desired information about the platform.
///
///  # Examples
/// ```
/// use cl3::platform::{get_platform_ids, get_platform_info, CL_PLATFORM_NAME, CL_PLATFORM_VERSION};
///
/// let platform_ids = get_platform_ids().unwrap();
/// assert!(0 < platform_ids.len());
///
/// // Choose a the first platform
/// let platform_id = platform_ids[0];
///
/// let value = get_platform_info(platform_id, CL_PLATFORM_NAME).unwrap();
/// let value: String = value.into();
/// println!("CL_PLATFORM_NAME: {}", value);
/// assert!(!value.is_empty());
///
/// let value = get_platform_info(platform_id, CL_PLATFORM_VERSION).unwrap();
/// let value = String::from(value);
/// println!("CL_PLATFORM_VERSION: {}", value);
/// assert!(!value.is_empty());
/// ```
/// * `platform` - the `cl_platform_id` of the `OpenCL` platform.
/// * `param_name` - the type of platform information being queried, see
///   [Platform Queries](https://www.khronos.org/registry/OpenCL/specs/3.0-unified/html/OpenCL_API.html#platform-queries-table).
///
/// returns a Result containing the desired information in an `InfoType` enum
/// or the error code from the `OpenCL` C API function.
pub fn get_platform_info(
    platform: cl_platform_id,
    param_name: cl_platform_info,
) -> Result<InfoType, cl_int> {
    match param_name {
        // CL_VERSION_3_0
        CL_PLATFORM_NUMERIC_VERSION
        | CL_PLATFORM_UNLOADABLE_KHR // cl_khr_icd_unloadable
        => {
            api_info_value!(get_value, cl_uint, clGetPlatformInfo);
            Ok(InfoType::Uint(get_value(platform, param_name)?))
        }

        // CL_VERSION_2_1
        CL_PLATFORM_HOST_TIMER_RESOLUTION
        | CL_PLATFORM_COMMAND_BUFFER_CAPABILITIES_KHR // cl_khr_command_buffer_multi_device
        | CL_PLATFORM_SVM_TYPE_CAPABILITIES_KHR // cl_khr_unified_svm (beta)
        => {
            api_info_value!(get_value, cl_ulong, clGetPlatformInfo);
            Ok(InfoType::Ulong(get_value(platform, param_name)?))
        }

        // CL_VERSION_3_0
        CL_PLATFORM_EXTENSIONS_WITH_VERSION => {
            api_info_size!(get_size, clGetPlatformInfo);
            let size = get_size(platform, param_name)?;
            api_info_vector!(get_vec, cl_name_version, clGetPlatformInfo);
            Ok(InfoType::VecNameVersion(get_vec(
                platform, param_name, size,
            )?))
        }

        CL_PLATFORM_EXTERNAL_MEMORY_IMPORT_HANDLE_TYPES_KHR // cl_khr_external_memory
        | CL_PLATFORM_SEMAPHORE_IMPORT_HANDLE_TYPES_KHR // cl_khr_external_semaphore
        | CL_PLATFORM_SEMAPHORE_EXPORT_HANDLE_TYPES_KHR // cl_khr_external_semaphore
        | CL_PLATFORM_SEMAPHORE_TYPES_KHR // cl_khr_semaphore
        => {
            api_info_size!(get_size, clGetPlatformInfo);
            api_info_vector!(get_vec, cl_uint, clGetPlatformInfo);
            let size = get_size(platform, param_name)?;
            Ok(InfoType::VecUshort(get_vec(platform, param_name, size)?))
        }

        CL_PLATFORM_PROFILE
        | CL_PLATFORM_VERSION
        | CL_PLATFORM_NAME
        | CL_PLATFORM_VENDOR
        | CL_PLATFORM_EXTENSIONS
        | CL_PLATFORM_ICD_SUFFIX_KHR // cl_khr_icd
        | _ => Ok(InfoType::VecUchar(get_platform_data(platform, param_name)?)),
    }
}

/// Gets an extension function pointer.
/// Calls `clGetExtensionFunctionAddressForPlatform` to get the extension function pointer for the platform.
///
/// * `platform` - the `cl_platform_id` of the `OpenCL` platform.
/// * `function_name` - the extension function name.
///
/// returns a Result containing the extension function pointer as a const void pointer.
///
/// Note: a non-NULL return value does NOT guarantee that the extension function is
/// actually supported by the platform.
///
/// # Panics
///
/// If `function_name` cannot be converted to a `CString`.
pub fn get_extension_function_address_for_platform(
    platform: cl_platform_id,
    function_name: &str,
) -> Result<*const c_void, cl_int> {
    // create a key for the HashMap
    let platform_id = platform as usize;
    let name = function_name.to_string();
    let key = Key { platform_id, name };

    // search for the extension function for the platform in the cache
    if let Some(&p) = EXTENSION_FUNCTIONS_CACHE
        .read()
        .expect("Could not read EXTENSION_FUNCTIONS_CACHE")
        .get(&key)
    {
        // extension function for the platform was cached

        // cast the cached function pointer back to a *const c_void type
        Ok(unsafe { (p as *const usize).cast::<core::ffi::c_void>() })
    } else {
        // extension function for the platform was NOT cached
        let func_name = CString::new(function_name)
            .expect("Could not convert extension function name to CString")
            .into_raw();
        let ptr = unsafe {
            cl_call!(clGetExtensionFunctionAddressForPlatform(
                platform, func_name
            ))
        };
        if ptr.is_null() {
            Err(EXT_FUNCTION_NOT_AVAILABLE)
        } else {
            // cache the extension function for the platform

            // Rust does not permit the Sync trait for *const c_void, so cast to a usize
            let p = ptr as usize;
            EXTENSION_FUNCTIONS_CACHE
                .write()
                .expect("Could not write EXTENSION_FUNCTIONS_CACHE")
                .insert(key, p);
            Ok(ptr)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error_codes::error_text;
    use crate::info_type::get_major_version_character;

    #[test]
    fn test_get_platform_info() {
        let platform_ids = get_platform_ids().unwrap();
        println!("Number of platforms: {}", platform_ids.len());
        assert!(0 < platform_ids.len());

        // Choose the first platform
        let platform_id = platform_ids[0];

        let value = get_platform_info(platform_id, CL_PLATFORM_PROFILE).unwrap();
        let value: String = value.into();
        println!("CL_PLATFORM_PROFILE: {}", value);
        assert!(!value.is_empty());

        let value = get_platform_info(platform_id, CL_PLATFORM_VERSION).unwrap();
        let value: String = value.into();
        println!("CL_PLATFORM_VERSION: {}", value);
        assert!(!value.is_empty());

        let value = get_platform_info(platform_id, CL_PLATFORM_NAME).unwrap();
        let value: String = value.into();
        println!("CL_PLATFORM_NAME: {}", value);
        assert!(!value.is_empty());

        let value = get_platform_info(platform_id, CL_PLATFORM_VENDOR).unwrap();
        let value: String = value.into();
        println!("CL_PLATFORM_VENDOR: {}", value);
        assert!(!value.is_empty());

        let value = get_platform_info(platform_id, CL_PLATFORM_EXTENSIONS).unwrap();
        let value: String = value.into();
        println!("CL_PLATFORM_EXTENSIONS: {}", value);
        assert!(!value.is_empty());

        // CL_VERSION_2_1 value, may not be supported
        match get_platform_info(platform_id, CL_PLATFORM_HOST_TIMER_RESOLUTION) {
            Ok(value) => {
                let value = cl_ulong::from(value);
                println!("CL_PLATFORM_HOST_TIMER_RESOLUTION: {}", value)
            }
            Err(e) => println!(
                "OpenCL error, CL_PLATFORM_HOST_TIMER_RESOLUTION: {}",
                error_text(e)
            ),
        };
    }

    #[test]
    fn test_get_platform_info_3_0() {
        let platform_ids = get_platform_ids().unwrap();

        // Choose the first platform with an OpenCL 3 version
        let mut platform_3: Option<cl_platform_id> = None;
        for id in platform_ids {
            let platform_version: Vec<u8> =
                get_platform_info(id, CL_PLATFORM_VERSION).unwrap().into();
            let is_opencl_3 =
                get_major_version_character(&platform_version).is_some_and(|c| c == b'3');
            if is_opencl_3 {
                platform_3 = Some(id);
                break;
            }
        }

        if let Some(platform_id) = platform_3 {
            let value = get_platform_info(platform_id, CL_PLATFORM_NUMERIC_VERSION).unwrap();
            let value = cl_uint::from(value);
            println!("CL_PLATFORM_NUMERIC_VERSION: {}", value);
            assert!(0 < value);

            let value =
                get_platform_info(platform_id, CL_PLATFORM_EXTENSIONS_WITH_VERSION).unwrap();
            println!("CL_PLATFORM_EXTENSIONS_WITH_VERSION: {}", value);

            let value = Vec::<cl_name_version>::from(value);
            println!("CL_PLATFORM_EXTENSIONS_WITH_VERSION count: {}", value.len());
            assert!(0 < value.len());
        }
    }

    #[test]
    fn test_get_extension_function_address_for_platform() {
        let platform_ids = get_platform_ids().unwrap();

        // Choose the first platform
        let platform_id = platform_ids[0];

        let value = get_extension_function_address_for_platform(platform_id, "clImportMemoryARM");
        if value.is_err() {
            assert_eq!(Err(EXT_FUNCTION_NOT_AVAILABLE), value);
        } else {
            assert!(!value.unwrap().is_null());
        }
    }
}
