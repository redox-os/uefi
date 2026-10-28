// SPDX-License-Identifier: MIT

use crate::memory::PhysicalAddress;
use crate::prelude::*;

pub const CAPSULE_FLAGS_PERSIST_ACROSS_RESET: u32 = 0x00010000;
pub const CAPSULE_FLAGS_POPULATE_SYSTEM_TABLE: u32 = 0x00020000;
pub const CAPSULE_FLAGS_INITIATE_RESET: u32 = 0x00040000;

#[repr(C)]
pub struct CapsuleHeader {
    capsule_guid: Guid,
    header_size: u32,
    flags: u32,
    capsule_image_size: u32,
}

#[repr(C)]
pub struct CapsuleBlockDescriptor {
    pub length: u64,
    pub data_block: PhysicalAddress,
}
