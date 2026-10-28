// SPDX-License-Identifier: MIT

use core::{mem, slice};

use crate::guid::Guid;
use crate::util::c_str_at_end;

use super::StringId;

#[derive(Clone, Copy, Debug)]
#[repr(u8)]
pub enum HiiPackageKind {
    /// Pseudo-package type used when exporting package lists
    All = 0x00,
    /// Package type where the format of the data is specified using a GUID immediately following the package header
    Guid = 0x01,
    /// Forms package
    Forms = 0x02,
    /// Strings package
    Strings = 0x04,
    /// Fonts package
    Fonts = 0x05,
    /// Images package
    Images = 0x06,
    /// Simplified (8x19, 16x19) Fonts package
    SimpleFonts = 0x07,
    /// Binary-encoded device path
    DevicePath = 0x08,
    /// Keyboard Layout package
    KeyboardLayout = 0x09,
    /// Animations package
    Animations = 0x0A,
    /// Used to mark the end of a package list
    End = 0xDF,
    // Package types reserved for firmware implementations
    //SystemBegin = 0xE0,
    //SystemEnd = 0xFF,
}

#[derive(Debug)]
#[repr(C)]
pub struct HiiPackageHeader {
    pub length_kind: u32,
}

impl HiiPackageHeader {
    pub fn length(&self) -> u32 {
        self.length_kind & 0xFFFFFF
    }

    pub fn kind(&self) -> HiiPackageKind {
        unsafe { mem::transmute((self.length_kind >> 24) as u8) }
    }

    pub fn data(&self) -> &[u8] {
        unsafe {
            slice::from_raw_parts(
                (self as *const Self).add(1) as *const u8,
                self.length() as usize - mem::size_of::<Self>(),
            )
        }
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct HiiStringPackageHeader {
    pub header: HiiPackageHeader,
    pub hdr_size: u32,
    pub string_info_offset: u32,
    pub language_window: [u16; 16],
    pub language_name: StringId,
}

impl HiiStringPackageHeader {
    pub fn language(&self) -> &[u8] {
        unsafe { c_str_at_end(self, 0) }
    }

    pub fn string_info(&self) -> &[u8] {
        unsafe {
            slice::from_raw_parts(
                (self as *const Self as *const u8).add(self.string_info_offset as usize),
                self.header.length() as usize - self.string_info_offset as usize,
            )
        }
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct HiiPackageListHeader {
    pub package_list_guid: Guid,
    pub package_length: u32,
}

impl HiiPackageListHeader {
    pub fn data(&self) -> &[u8] {
        unsafe {
            slice::from_raw_parts(
                (self as *const Self).add(1) as *const u8,
                self.package_length as usize - mem::size_of::<Self>(),
            )
        }
    }
}
