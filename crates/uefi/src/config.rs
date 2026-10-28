// SPDX-License-Identifier: MIT

use crate::prelude::*;

#[repr(C)]
pub struct ConfigurationTable {
    pub vendor_guid: Guid,
    pub vendor_table: usize,
}
