// SPDX-License-Identifier: MIT

use crate::prelude::*;

use super::package::{HiiPackageHeader, HiiPackageKind, HiiPackageListHeader};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(transparent)]
pub struct HiiHandle(pub usize);

pub type HiiDatabaseNotify = extern "efiapi" fn(
    package_kind: HiiPackageKind,
    package_guid: &Guid,
    package: &HiiPackageHeader,
    handle: HiiHandle,
    notify_kind: HiiDatabaseNotifyKind,
) -> Status;

#[repr(usize)]
pub enum HiiDatabaseNotifyKind {
    NewPack = 1,
    RemovePack = 2,
    ExportPack = 4,
    AddPack = 8,
}

#[repr(C)]
pub struct HiiKeyboardLayout {
    /// The length of the current keyboard layout
    pub layout_length: u16,
    /// The unique ID associated with this keyboard layout
    pub guid: Guid,
    /// An offset location of the string which describes this keyboard layout, as a DescriptionStringBundle
    pub layout_descriptor_string_offset: u32,
    /// The number of Descriptor entries in this layout
    pub descriptor_count: u8,
    //Descriptors: [KeyDescriptor; DescriptorCount]
}

#[repr(C)]
pub struct HiiDatabase {
    /// Adds the packages in the package list to the HII database
    pub new_package_list: extern "efiapi" fn(
        &HiiDatabase,
        package_list: &HiiPackageListHeader,
        driver_handle: Handle,
        handle: &mut HiiHandle,
    ) -> Status,

    /// Removes a package list from the HII database
    pub remove_package_list: extern "efiapi" fn(&HiiDatabase, handle: HiiHandle) -> Status,

    /// Update a package list in the HII database
    pub update_package_list: extern "efiapi" fn(
        &HiiDatabase,
        handle: HiiHandle,
        package_list: &HiiPackageListHeader,
    ) -> Status,

    /// Determines the handles that are currently active in the database
    pub list_package_lists: extern "efiapi" fn(
        &HiiDatabase,
        package_kind: HiiPackageKind,
        package_guid: &Guid,
        handle_buffer_length: &mut usize,
        handle: *mut HiiHandle,
    ) -> Status,

    /// Exports the contents of one or all package lists in the HII database into a buffer
    pub export_package_lists: extern "efiapi" fn(
        &HiiDatabase,
        handle: HiiHandle,
        buffer_size: &mut usize,
        buffer: &mut HiiPackageListHeader,
    ) -> Status,

    /// Registers a notification function for HII database-related events
    pub register_package_notify: extern "efiapi" fn(
        &HiiDatabase,
        package_kind: HiiPackageKind,
        package_guid: &Guid,
        package_notify_fn: HiiDatabaseNotify,
        notify_kind: HiiDatabaseNotifyKind,
        notify_handle: &mut Handle,
    ) -> Status,

    /// Removes the specified HII database package-related notification
    pub unregister_package_notify:
        extern "efiapi" fn(&HiiDatabase, notification_handle: Handle) -> Status,

    /// Retrieves a list of the keyboard layouts in the system
    pub find_keyboard_layouts: extern "efiapi" fn(
        &HiiDatabase,
        key_guid_buffer_length: &mut u16,
        key_guid_buffer: *mut Guid,
    ) -> Status,

    /// Retrieves the requested keyboard layout
    pub get_keyboard_layout: extern "efiapi" fn(
        &HiiDatabase,
        key_guid: &Guid,
        keyboard_layout_length: &mut u16,
        keyboard_layout: *mut HiiKeyboardLayout,
    ) -> Status,

    /// Sets the currently active keyboard layout
    pub set_keyboard_layout: extern "efiapi" fn(&HiiDatabase, key_guid: &Guid) -> Status,

    /// Return the EFI handle associated with a package list
    pub get_package_list_handle: extern "efiapi" fn(
        &HiiDatabase,
        package_list_handle: HiiHandle,
        driver_handle: &mut Handle,
    ) -> Status,
}

impl HiiDatabase {
    pub const GUID: Guid = guid!("ef9fc172-a1b2-4693-b327-6d32fc416042");
}
