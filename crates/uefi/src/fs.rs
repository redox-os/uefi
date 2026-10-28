// SPDX-License-Identifier: MIT

use crate::prelude::*;
use crate::time::Time;

// Open modes
pub const FILE_MODE_READ: u64 = 0x0000000000000001;
pub const FILE_MODE_WRITE: u64 = 0x0000000000000002;
pub const FILE_MODE_CREATE: u64 = 0x8000000000000000;

// Attributes
pub const FILE_READ_ONLY: u64 = 0x01;
pub const FILE_HIDDEN: u64 = 0x02;
pub const FILE_SYSTEM: u64 = 0x04;
pub const FILE_RESERVED: u64 = 0x08;
pub const FILE_DIRECTORY: u64 = 0x10;
pub const FILE_ARCHIVE: u64 = 0x20;

#[repr(C)]
pub struct SimpleFileSystem {
    pub revision: u64,
    pub open_volume: extern "efiapi" fn(&mut SimpleFileSystem, root: &mut *mut File) -> Status,
}

impl SimpleFileSystem {
    pub const GUID: Guid = guid!("964e5b22-6459-11d2-8e39-00a0c969723b");
}

#[repr(C)]
pub struct FileInfo {
    pub size: u64,
    pub file_size: u64,
    pub physical_size: u64,
    pub create_time: Time,
    pub last_access_time: Time,
    pub modification_time: Time,
    pub attribute: u64,
    pub file_name: [u16; 256],
}

impl Default for FileInfo {
    fn default() -> Self {
        FileInfo {
            size: Default::default(),
            file_size: Default::default(),
            physical_size: Default::default(),
            create_time: Default::default(),
            last_access_time: Default::default(),
            modification_time: Default::default(),
            attribute: Default::default(),
            file_name: [0; 256],
        }
    }
}

impl FileInfo {
    pub const ID: Guid = guid!("09576e92-6d3f-11d2-8e39-00a0c969723b");
}

#[repr(C)]
pub struct File {
    pub revision: u64,
    pub open: extern "efiapi" fn(
        &mut File,
        new_handle: &mut *mut File,
        file_name: *const u16,
        open_mode: u64,
        attributes: u64,
    ) -> Status,
    pub close: extern "efiapi" fn(&mut File) -> Status,
    pub delete: extern "efiapi" fn(&mut File) -> Status,
    pub read: extern "efiapi" fn(&mut File, buffer_size: &mut usize, buffer: *mut u8) -> Status,
    pub write: extern "efiapi" fn(&mut File, buffer_size: &mut usize, buffer: *const u8) -> Status,
    pub set_position: extern "efiapi" fn(&mut File, position: u64) -> Status,
    pub get_position: extern "efiapi" fn(&mut File, position: &mut u64) -> Status,
    pub get_info: extern "efiapi" fn(
        &mut File,
        information_type: &Guid,
        buffer_size: &mut usize,
        buffer: *mut u8,
    ) -> Status,
    pub set_info: extern "efiapi" fn(
        &mut File,
        information_type: &Guid,
        buffer_size: &mut usize,
        buffer: *const u8,
    ) -> Status,
    pub flush: extern "efiapi" fn(&mut File) -> Status,
}
