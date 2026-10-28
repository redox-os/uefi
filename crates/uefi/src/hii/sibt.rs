// SPDX-License-Identifier: MIT

use crate::hii::{FontStyle, StringId};
use crate::util::{c_str_at_end, w_str_at_end};

#[derive(Clone, Copy, Debug)]
#[repr(u8)]
pub enum SibtKind {
    End = 0x00,
    StringScsu = 0x10,
    StringScsuFont = 0x11,
    StringsScsu = 0x12,
    StringsScsuFont = 0x13,
    StringUcs2 = 0x14,
    StringUcs2Font = 0x15,
    StringsUcs2 = 0x16,
    StringsUcs2Font = 0x17,
    Duplicate = 0x20,
    Skip2 = 0x21,
    Skip1 = 0x22,
    Ext1 = 0x30,
    Ext2 = 0x31,
    Ext4 = 0x32,
    Font = 0x40,
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtHeader {
    pub block_type: SibtKind,
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtDuplicate {
    pub header: SibtHeader,
    pub string_id: StringId,
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtEnd {
    pub header: SibtHeader,
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtExt1 {
    pub header: SibtHeader,
    pub block_type2: u8,
    pub length: u8,
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtExt2 {
    pub header: SibtHeader,
    pub block_type2: u8,
    pub length: u16,
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtExt4 {
    pub header: SibtHeader,
    pub block_type2: u8,
    pub length: u32,
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtFont {
    pub header: SibtHeader,
    pub font_id: u8,
    pub font_size: u16,
    pub font_style: FontStyle,
}

impl SibtFont {
    pub fn font_name(&self) -> &[u8] {
        unsafe { c_str_at_end(self, 0) }
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtSkip1 {
    pub header: SibtHeader,
    pub skip_count: u8,
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtSkip2 {
    pub header: SibtHeader,
    // For some reason using u16 caused the size of the struct to be 4
    // It seems that it should actually be 3
    pub skip_count_bytes: [u8; 2],
}

impl SibtSkip2 {
    // TODO: big endian?
    pub fn skip_count(&self) -> u16 {
        self.skip_count_bytes[0] as u16 | (self.skip_count_bytes[1] as u16) << 8
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtStringScsu {
    pub header: SibtHeader,
}

impl SibtStringScsu {
    pub fn string_text(&self) -> &[u8] {
        unsafe { c_str_at_end(self, 0) }
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtStringScsuFont {
    pub header: SibtHeader,
    pub font_identifier: u8,
}

impl SibtStringScsuFont {
    pub fn string_text(&self) -> &[u8] {
        unsafe { c_str_at_end(self, 0) }
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtStringsScsu {
    pub header: SibtHeader,
    pub string_count: u16,
}

impl SibtStringsScsu {
    pub fn string_text(&self, string: u16) -> &[u8] {
        if string < self.string_count {
            unsafe { c_str_at_end(self, string as usize) }
        } else {
            &[]
        }
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtStringsScsuFont {
    pub header: SibtHeader,
    pub font_identifier: u8,
    pub string_count: u16,
}

impl SibtStringsScsuFont {
    pub fn string_text(&self, string: u16) -> &[u8] {
        if string < self.string_count {
            unsafe { c_str_at_end(self, string as usize) }
        } else {
            &[]
        }
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtStringUcs2 {
    pub header: SibtHeader,
}

impl SibtStringUcs2 {
    pub fn string_text(&self) -> &[u16] {
        unsafe { w_str_at_end(self, 0) }
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtStringUcs2Font {
    pub header: SibtHeader,
    pub font_identifier: u8,
}

impl SibtStringUcs2Font {
    pub fn string_text(&self) -> &[u16] {
        unsafe { w_str_at_end(self, 0) }
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtStringsUcs2 {
    pub header: SibtHeader,
    pub string_count: u16,
}

impl SibtStringsUcs2 {
    pub fn string_text(&self, string: u16) -> &[u16] {
        if string < self.string_count {
            unsafe { w_str_at_end(self, string as usize) }
        } else {
            &[]
        }
    }
}

#[derive(Debug)]
#[repr(C)]
pub struct SibtStringsUcs2Font {
    pub header: SibtHeader,
    pub font_identifier: u8,
    pub string_count: u16,
}

impl SibtStringsUcs2Font {
    pub fn string_text(&self, string: u16) -> &[u16] {
        if string < self.string_count {
            unsafe { w_str_at_end(self, string as usize) }
        } else {
            &[]
        }
    }
}
