// SPDX-License-Identifier: MIT

#![no_std]

#[macro_use]
pub mod macros;

pub mod block_io;
pub mod boot;
pub mod capsule;
pub mod component_name;
pub mod config;
pub mod device;
pub mod firmware_volume;
pub mod fs;
pub mod graphics;
pub mod guid;
pub mod hii;
pub mod loaded_image;
pub mod memory;
pub mod pointer;
pub mod prelude;
pub mod reset;
pub mod runtime;
pub mod shell;
pub mod status;
pub mod system;
pub mod text;
pub mod time;

pub(crate) mod util;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(transparent)]
pub struct Event(pub usize);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(transparent)]
pub struct Handle(pub usize);

#[repr(C)]
pub struct TableHeader {
    signature: u64,
    revision: u32,
    header_size: u32,
    crc32: u32,
    reserved: u32,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(transparent)]
pub struct Tpl(pub usize);
