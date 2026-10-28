// SPDX-License-Identifier: MIT

#[derive(Copy, Clone, Debug, Default)]
#[repr(C)]
pub struct Time {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    _pad1: u8,
    pub nanosecond: u32,
    pub time_zone: u16,
    pub daylight: u8,
    _pad2: u8,
}

#[derive(Copy, Clone, Debug, Default)]
#[repr(C)]
pub struct TimeCapabilities {
    pub resolution: u32,
    pub accuracy: u32,
    pub sets_to_zero: bool,
}
