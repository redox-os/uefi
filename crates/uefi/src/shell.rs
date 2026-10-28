// SPDX-License-Identifier: MIT

use crate::prelude::*;

#[repr(C)]
pub struct Shell {
    pub execute: extern "efiapi" fn(
        image_handle: &Handle,
        command_line: *const u16,
        environment: *const *const u16,
        status: *mut Status,
    ) -> Status,
    //TODO
}

impl Shell {
    pub const GUID: Guid = guid!("6302d008-7f9b-4f30-87ac-60c9fef5da4e");
}

#[repr(C)]
pub struct ShellParameters {
    pub argv: *const *const u16,
    pub argc: usize,
    pub stdin: Handle,
    pub stdout: Handle,
    pub stderr: Handle,
}

impl ShellParameters {
    pub const GUID: Guid = guid!("752f3136-4e16-4fdc-a22a-e5f46812f4ca");
}
