// SPDX-License-Identifier: MIT

use crate::memory::MemoryType;
use crate::prelude::*;

#[repr(C)]
pub struct LoadedImage {
    pub revision: u32,
    pub parent_handle: Handle,
    pub system_table: &'static mut SystemTable,
    pub device_handle: Handle,
    pub file_path: usize,
    pub reserved: usize,
    pub load_options_size: u32,
    pub load_options: *const u16,
    pub image_base: usize,
    pub image_size: u64,
    pub image_code_type: MemoryType,
    pub image_data_type: MemoryType,
    pub unload: extern "efiapi" fn(image_handle: Handle) -> Status,
}

impl LoadedImage {
    pub const GUID: Guid = guid!("5b1b31a1-9562-11d2-8e3f-00a0c969723b");
}
