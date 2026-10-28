// SPDX-License-Identifier: MIT

use crate::prelude::*;

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct SimplePointerMode {
    pub resolution_x: u64,
    pub resolution_y: u64,
    pub resolution_z: u64,
    pub left_button: bool,
    pub right_button: bool,
}

#[derive(Clone, Copy, Debug, Default)]
#[repr(C)]
pub struct SimplePointerState {
    pub relative_movement_x: i32,
    pub relative_movement_y: i32,
    pub relative_movement_z: i32,
    pub left_button: bool,
    pub right_button: bool,
}

#[repr(C)]
pub struct SimplePointer {
    pub reset: extern "efiapi" fn(&mut SimplePointer, extended_verification: bool) -> Status,
    pub get_state: extern "efiapi" fn(&mut SimplePointer, state: &mut SimplePointerState) -> Status,
    pub wait_for_input: Event,
    pub mode: &'static mut SimplePointerMode,
}

impl SimplePointer {
    pub const GUID: Guid = guid!("31878c87-0b75-11d5-9a4f-0090273fc14d");
}
