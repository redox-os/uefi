// SPDX-License-Identifier: MIT

use crate::TableHeader;
use crate::memory::{MemoryDescriptor, MemoryType};
use crate::prelude::*;

#[repr(C)]
pub enum InterfaceType {
    Native,
}

#[repr(C)]
pub enum LocateSearchType {
    /// Retrieve all the handles in the handle database.
    AllHandles,
    /// Retrieve the next handle fron a RegisterProtocolNotify() event.
    ByRegisterNotify,
    /// Retrieve the set of handles from the handle database that support a specified protocol.
    ByProtocol,
}

#[repr(C)]
pub struct BootServices {
    pub hdr: TableHeader,
    raise_tpl: extern "efiapi" fn(new_tpl: Tpl) -> usize,
    restore_tpl: extern "efiapi" fn(old_tpl: Tpl),
    pub allocate_pages: extern "efiapi" fn(
        alloc_type: usize,
        memory_type: MemoryType,
        pages: usize,
        memory: &mut usize,
    ) -> Status,
    pub free_pages: extern "efiapi" fn(memory: usize, pages: usize) -> Status,
    pub get_memory_map: extern "efiapi" fn(
        memory_map_size: &mut usize,
        memory_map: *mut MemoryDescriptor,
        map_key: &mut usize,
        descriptor_size: &mut usize,
        descriptor_version: &mut u32,
    ) -> Status,
    pub allocate_pool:
        extern "efiapi" fn(pool_type: MemoryType, size: usize, buffer: &mut usize) -> Status,
    pub free_pool: extern "efiapi" fn(buffer: usize) -> Status,
    pub create_event: extern "efiapi" fn(
        kind: u32,
        notify_tpl: Tpl,
        notify_function: extern "efiapi" fn(event: Event, context: usize /* *mut c_void */),
        notify_context: usize, /* *mut c_void */
        event: &mut Event,
    ) -> Status,
    set_timer: extern "efiapi" fn(),
    pub wait_for_event:
        extern "efiapi" fn(number_of_events: usize, event: *const Event, index: &mut usize) -> Status,
    signal_event: extern "efiapi" fn(),
    close_event: extern "efiapi" fn(),
    check_event: extern "efiapi" fn(),
    pub install_protocol_interface: extern "efiapi" fn(
        handle: &mut Handle,
        protocol: &Guid,
        interface_type: InterfaceType,
        interface: usize,
    ) -> Status,
    reinstall_protocol_interface: extern "efiapi" fn(),
    pub uninstall_protocol_interface:
        extern "efiapi" fn(handle: Handle, protocol: &Guid, interface: usize) -> Status,
    pub handle_protocol:
        extern "efiapi" fn(handle: Handle, protocol: &Guid, interface: &mut usize) -> Status,
    _rsvd: usize,
    register_protocol_notify: extern "efiapi" fn(),
    pub locate_handle: extern "efiapi" fn(
        search_type: LocateSearchType,
        protocol: *const Guid,
        search_key: *const usize,
        buffer_size: &mut usize,
        buffer: *mut Handle,
    ) -> Status,
    locate_device_path: extern "efiapi" fn(),
    install_configuration_table: extern "efiapi" fn(),
    pub load_image: extern "efiapi" fn(
        boot_policy: bool,
        parent_image_handle: Handle,
        device_path: usize, /*TODO*/
        source_buffer: *const u8,
        source_size: usize,
        image_handle: &mut Handle,
    ) -> Status,
    pub start_image: extern "efiapi" fn(
        image_handle: Handle,
        exit_data_size: &mut usize,
        exit_data: &mut *mut u16,
    ) -> Status,
    pub exit: extern "efiapi" fn(
        image_handle: Handle,
        exit_status: isize,
        exit_data_size: usize,
        exit_data: *const u16,
    ) -> Status,
    unload_image: extern "efiapi" fn(),
    pub exit_boot_services: extern "efiapi" fn(image_handle: Handle, map_key: usize) -> Status,
    get_next_monotonic_count: extern "efiapi" fn(),
    pub stall: extern "efiapi" fn(microseconds: usize) -> Status,
    pub set_watchdog_timer: extern "efiapi" fn(
        timeout: usize,
        watchdog_code: u64,
        data_size: usize,
        watchdog_data: *const u16,
    ) -> Status,
    connect_controller: extern "efiapi" fn(),
    disconnect_controller: extern "efiapi" fn(),
    open_protocol: extern "efiapi" fn(),
    close_protocol: extern "efiapi" fn(),
    open_protocol_information: extern "efiapi" fn(),
    pub protocols_per_handle: extern "efiapi" fn(
        handle: Handle,
        protocol_buffer: *mut Guid,
        protocol_buffer_count: usize,
    ) -> Status,
    pub locate_handle_buffer: extern "efiapi" fn(
        search_type: LocateSearchType,
        protocol: *const Guid,
        search_key: *const usize,
        no_handles: &mut usize,
        buffer: &mut *mut Handle,
    ) -> Status,
    pub locate_protocol:
        extern "efiapi" fn(protocol: &Guid, registration: usize, interface: &mut usize) -> Status,
    install_multiple_protocol_interfaces: extern "efiapi" fn(),
    uninstall_multiple_protocol_interfaces: extern "efiapi" fn(),
    calculate_crc32: extern "efiapi" fn(),
    copy_mem: extern "efiapi" fn(),
    set_mem: extern "efiapi" fn(),
    pub create_event_ex: extern "efiapi" fn(
        kind: u32,
        notify_tpl: Tpl,
        notify_function: extern "efiapi" fn(event: Event, context: usize /* *mut c_void */),
        notify_context: usize, /* *mut c_void */
        event_group: *const Guid,
        event: &mut Event,
    ) -> Status,
}
