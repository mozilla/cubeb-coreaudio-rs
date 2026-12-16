// Copyright © 2018 Mozilla Foundation
//
// This program is made available under an ISC-style license.  See the
// accompanying file LICENSE for details.

use crate::backend::{set_aggregate_device_enabled, AudioUnitContext};
use cubeb_backend::{capi, ffi};
use std::os::raw::{c_char, c_int};

/// # Safety
///
/// This function should only be called once per process.
#[no_mangle]
pub unsafe extern "C" fn audiounit_rust_init(
    c: *mut *mut ffi::cubeb,
    context_name: *const c_char,
) -> c_int {
    capi::capi_init::<AudioUnitContext>(c, context_name)
}

/// Takes effect for streams that are (re)initialized afterwards.
#[no_mangle]
pub extern "C" fn audiounit_rust_set_aggregate_device_enabled(enabled: bool) {
    set_aggregate_device_enabled(enabled);
}
