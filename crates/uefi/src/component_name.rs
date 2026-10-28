// SPDX-License-Identifier: MIT

use crate::prelude::*;

#[repr(C)]
pub struct ComponentName {
    pub get_driver_name: extern "efiapi" fn(
        &ComponentName,
        language: *const u8,
        driver_name: &mut *mut u16,
    ) -> Status,
    pub get_controller_name: extern "efiapi" fn(
        &ComponentName,
        controller_handle: Handle,
        child_handle: Handle,
        language: *const u8,
        controller_name: &mut *mut u16,
    ) -> Status,
    pub supported_languages: *const u8,
}

impl ComponentName {
    pub const GUID: Guid = guid!("6a7a5cff-e8d9-4f70-bada-75ab3025ce14");
}
