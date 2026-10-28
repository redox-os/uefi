// SPDX-License-Identifier: MIT

use crate::prelude::*;

#[repr(C)]
pub struct BlockIoMedia {
    pub media_id: u32,
    pub removable_media: bool,
    pub media_present: bool,
    pub logical_partition: bool,
    pub read_only: bool,
    pub write_caching: bool,
    pub block_size: u32,
    pub io_align: u32,
    pub last_block: u64,
}

#[repr(C)]
pub struct BlockIo {
    pub revision: u64,
    pub media: &'static BlockIoMedia,
    pub reset: extern "efiapi" fn(&BlockIo, extended_verification: bool) -> Status,
    pub read_blocks: extern "efiapi" fn(
        &BlockIo,
        media_id: u32,
        lba: u64,
        buffer_size: usize,
        buffer: *mut u8,
    ) -> Status,
    pub write_blocks: extern "efiapi" fn(
        &BlockIo,
        media_id: u32,
        lba: u64,
        buffer_size: usize,
        buffer: *const u8,
    ) -> Status,
    pub flush_blocks: extern "efiapi" fn(&BlockIo) -> Status,
}

impl BlockIo {
    pub const GUID: Guid = guid!("964e5b21-6459-11d2-8e39-00a0c969723b");
}
