// SPDX-License-Identifier: MIT

use core::slice;

use crate::TableHeader;
use crate::boot::BootServices;
use crate::config::ConfigurationTable;
use crate::prelude::*;
use crate::runtime::RuntimeServices;
use crate::text::{TextInput, TextOutput};

#[repr(C)]
pub struct SystemTable {
    pub hdr: TableHeader,
    pub firmware_vendor: *const u16,
    pub firmware_revision: u32,
    pub console_in_handle: Handle,
    pub console_in: &'static mut TextInput,
    pub console_out_handle: Handle,
    pub console_out: &'static mut TextOutput,
    pub console_error_handle: Handle,
    pub console_error: &'static mut TextOutput,
    pub runtime_services: &'static mut RuntimeServices,
    pub boot_services: &'static mut BootServices,
    entries: usize,
    configuration_tables: *const ConfigurationTable,
}

impl SystemTable {
    pub fn config_tables(&self) -> &'static [ConfigurationTable] {
        unsafe { slice::from_raw_parts(self.configuration_tables, self.entries) }
    }
}
