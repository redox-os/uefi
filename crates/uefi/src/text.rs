// SPDX-License-Identifier: MIT

use crate::prelude::*;

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct TextInputKey {
    pub scan_code: u16,
    pub unicode_char: u16,
}

#[repr(C)]
pub struct TextInput {
    pub reset: extern "efiapi" fn(&TextInput, bool) -> Status,
    pub read_key_stroke: extern "efiapi" fn(&TextInput, &mut TextInputKey) -> Status,
    pub wait_for_key: Event,
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct TextOutputMode {
    pub max_mode: i32,
    pub mode: i32,
    pub attribute: i32,
    pub cursor_column: i32,
    pub cursor_row: i32,
    pub cursor_visible: bool,
}

#[repr(C)]
pub struct TextOutput {
    pub reset: extern "efiapi" fn(&TextOutput, bool) -> Status,
    pub output_string: extern "efiapi" fn(&TextOutput, *const u16) -> Status,
    pub test_string: extern "efiapi" fn(&TextOutput, *const u16) -> Status,
    pub query_mode: extern "efiapi" fn(&TextOutput, usize, &mut usize, &mut usize) -> Status,
    pub set_mode: extern "efiapi" fn(&TextOutput, usize) -> Status,
    pub set_attribute: extern "efiapi" fn(&TextOutput, usize) -> Status,
    pub clear_screen: extern "efiapi" fn(&TextOutput) -> Status,
    pub set_cursor_position: extern "efiapi" fn(&TextOutput, usize, usize) -> Status,
    pub enable_cursor: extern "efiapi" fn(&TextOutput, bool) -> Status,
    pub mode: &'static TextOutputMode,
}

impl TextOutput {
    pub const GUID: Guid = guid!("387477c2-69c7-11d2-8e39-00a0c969723b");
}
