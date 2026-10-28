// SPDX-License-Identifier: MIT

use crate::TableHeader;
use crate::capsule::CapsuleHeader;
use crate::memory::{MemoryDescriptor, PhysicalAddress};
use crate::prelude::*;
use crate::reset::ResetType;
use crate::time::{Time, TimeCapabilities};

#[repr(C)]
pub struct RuntimeServices {
    pub hdr: TableHeader,

    pub get_time: extern "efiapi" fn(time: &mut Time, capabilities: *mut TimeCapabilities) -> Status,

    pub set_time: extern "efiapi" fn(time: &Time) -> Status,

    pub get_wakeup_time:
        extern "efiapi" fn(enabled: &mut bool, pending: &mut bool, time: &mut Time) -> Status,

    pub set_wakeup_time: extern "efiapi" fn(enable: bool, time: *const Time) -> Status,

    pub set_virtual_address_map: extern "efiapi" fn(
        memory_map_size: usize,
        descriptor_size: usize,
        descriptor_version: u32,
        virtual_map: *const MemoryDescriptor,
    ) -> Status,

    pub convert_pointer: extern "efiapi" fn(debug_disposition: usize, address: &mut usize) -> Status,

    pub get_variable: extern "efiapi" fn(
        variable_name: *const u16,
        vendor_guid: &Guid,
        attributes: *mut u32,
        data_size: &mut usize,
        data: *mut u8,
    ) -> Status,

    pub get_next_variable_name: extern "efiapi" fn(
        variable_name_size: &mut usize,
        variable_name: *mut u16,
        vendor_guid: &mut Guid,
    ) -> Status,

    pub set_variable: extern "efiapi" fn(
        variable_name: *const u16,
        vendor_guid: &Guid,
        attributes: u32,
        data_size: usize,
        data: *const u8,
    ) -> Status,

    pub get_next_high_monotonic_count: extern "efiapi" fn(high_count: &mut u32) -> Status,

    pub reset_system: extern "efiapi" fn(
        reset_type: ResetType,
        reset_status: Status,
        data_size: usize,
        reset_data: *const u8,
    ) -> !,

    pub update_capsule: extern "efiapi" fn(
        capsule_header_array: *const *const CapsuleHeader,
        capsule_count: usize,
        scatter_gather_list: PhysicalAddress,
    ) -> Status,

    pub query_capsule_capabilities: extern "efiapi" fn(
        capsule_header_array: *const *const CapsuleHeader,
        capsule_count: usize,
        maximum_capsule_size: &mut u64,
        reset_type: &mut ResetType,
    ) -> Status,

    pub query_variable_info: extern "efiapi" fn(
        attributes: u32,
        maximum_variable_storage_size: &mut u64,
        remaining_variable_storage_size: &mut u64,
        maximum_variable_size: &mut u64,
    ) -> Status,
}
