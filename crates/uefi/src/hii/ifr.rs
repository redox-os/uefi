// SPDX-License-Identifier: MIT

use core::mem;

use super::{FormId, QuestionId, StringId, VarStoreId};
use crate::guid::Guid;

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(u8)]
pub enum IfrTypeKind {
    U8 = 0x00,
    U16 = 0x01,
    U32 = 0x02,
    U64 = 0x03,
    Bool = 0x04,
    Time = 0x05,
    Date = 0x06,
    String = 0x07,
    Other = 0x08,
    Undefined = 0x09,
    Action = 0x0A,
    Buffer = 0x0B,
    Ref = 0x0C,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct HiiTime {
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C)]
pub struct HiiDate {
    pub year: u16,
    pub month: u8,
    pub day: u8,
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[repr(C, packed)] // Fails to have correct size with repr(C)
pub struct HiiRef {
    pub question_id: QuestionId,
    pub form_id: FormId,
    pub formset_guid: Guid,
    pub string_id: StringId,
}

#[derive(Clone, Copy)]
#[repr(C, packed)] // Fails to have correct size with repr(C)
pub union IfrTypeValue {
    u8: u8,
    u16: u16,
    u32: u32,
    u64: u64,
    b: bool,
    time: HiiTime,
    date: HiiDate,
    string: StringId,
    reference: HiiRef,
    // buffer: [u8]
}

impl IfrTypeValue {
    pub unsafe fn to_enum(self, kind: IfrTypeKind) -> IfrTypeValueEnum {
        unsafe {
            match kind {
                IfrTypeKind::U8 => IfrTypeValueEnum::U8(self.u8),
                IfrTypeKind::U16 => IfrTypeValueEnum::U16(self.u16),
                IfrTypeKind::U32 => IfrTypeValueEnum::U32(self.u32),
                IfrTypeKind::U64 => IfrTypeValueEnum::U64(self.u64),
                IfrTypeKind::Bool => IfrTypeValueEnum::Bool(self.b),
                IfrTypeKind::Time => IfrTypeValueEnum::Time(self.time),
                IfrTypeKind::Date => IfrTypeValueEnum::Date(self.date),
                IfrTypeKind::String => IfrTypeValueEnum::String(self.string),
                IfrTypeKind::Ref => IfrTypeValueEnum::Ref(self.reference),
                _ => IfrTypeValueEnum::Other(kind, mem::transmute(self)),
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IfrTypeValueEnum {
    U8(u8),
    U16(u16),
    U32(u32),
    U64(u64),
    Bool(bool),
    Time(HiiTime),
    Date(HiiDate),
    String(StringId),
    Ref(HiiRef),
    Other(IfrTypeKind, [u8; 22]),
}

impl IfrTypeValueEnum {
    pub unsafe fn to_union(self) -> (IfrTypeKind, IfrTypeValue) {
        match self {
            IfrTypeValueEnum::U8(u8) => (IfrTypeKind::U8, IfrTypeValue { u8 }),
            IfrTypeValueEnum::U16(u16) => (IfrTypeKind::U16, IfrTypeValue { u16 }),
            IfrTypeValueEnum::U32(u32) => (IfrTypeKind::U32, IfrTypeValue { u32 }),
            IfrTypeValueEnum::U64(u64) => (IfrTypeKind::U64, IfrTypeValue { u64 }),
            IfrTypeValueEnum::Bool(b) => (IfrTypeKind::Bool, IfrTypeValue { b }),
            IfrTypeValueEnum::Time(time) => (IfrTypeKind::Time, IfrTypeValue { time }),
            IfrTypeValueEnum::Date(date) => (IfrTypeKind::Date, IfrTypeValue { date }),
            IfrTypeValueEnum::String(string) => (IfrTypeKind::String, IfrTypeValue { string }),
            IfrTypeValueEnum::Ref(reference) => (IfrTypeKind::Ref, IfrTypeValue { reference }),
            IfrTypeValueEnum::Other(kind, data) => (kind, unsafe { mem::transmute(data) }),
        }
    }
}

// XXX: Not part of spec
#[repr(C)]
pub struct HiiValue {
    pub kind: IfrTypeKind,
    pub buffer: *mut u8,
    pub buffer_len: u16,
    pub value: IfrTypeValue,
}

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct IfrStatementHeader {
    pub prompt: StringId,
    pub help: StringId,
}

pub const IFR_FLAG_READ_ONLY: u8 = 0x01;
pub const IFR_FLAG_CALLBACK: u8 = 0x04;
pub const IFR_FLAG_RESET_REQUIRED: u8 = 0x10;
pub const IFR_FLAG_RECONNECT_REQUIRED: u8 = 0x40;
pub const IFR_FLAG_OPTIONS_ONLY: u8 = 0x80;

#[derive(Clone, Copy, Debug)]
#[repr(C, packed)] // Has incorrect size if not packed
pub struct IfrQuestionHeader {
    pub header: IfrStatementHeader,
    pub question_id: QuestionId,
    pub varstore_id: VarStoreId,
    // union { VarName: StringId, VarOffset: u16 }
    pub varstore_info: u16,
    pub flags: u8,
}

#[derive(Clone, Copy, Debug)]
#[repr(u8)]
pub enum IfrOpCode {
    Form = 0x01,
    Subtitle = 0x02,
    Text = 0x03,
    Image = 0x04,
    OneOf = 0x05,
    Checkbox = 0x06,
    Numeric = 0x07,
    Password = 0x08,
    OneOfOption = 0x09,
    SuppressIf = 0x0A,
    Locked = 0x0B,
    Action = 0x0C,
    ResetButton = 0x0D,
    FormSet = 0x0E,
    Ref = 0x0F,
    NoSubmitIf = 0x10,
    InconsistentIf = 0x11,
    EqIdVal = 0x12,
    EqIdId = 0x13,
    EqIdValList = 0x14,
    And = 0x15,
    Or = 0x16,
    Not = 0x17,
    Rule = 0x18,
    GrayOutIf = 0x19,
    Date = 0x1A,
    Time = 0x1B,
    String = 0x1C,
    Refresh = 0x1D,
    DisableIf = 0x1E,
    Animation = 0x1F,
    ToLower = 0x20,
    ToUpper = 0x21,
    Map = 0x22,
    OrderedList = 0x23,
    VarStore = 0x24,
    VarStoreNameValue = 0x25,
    VarStoreEfi = 0x26,
    VarStoreDevice = 0x27,
    Version = 0x28,
    End = 0x29,
    Match = 0x2A,
    Get = 0x2B,
    Set = 0x2C,
    Read = 0x2D,
    Write = 0x2E,
    Equal = 0x2F,
    NotEqual = 0x30,
    GreaterThan = 0x31,
    GreaterEqual = 0x32,
    LessThan = 0x33,
    LessEqual = 0x34,
    BitwiseAnd = 0x35,
    BitwiseOr = 0x36,
    BitwiseNot = 0x37,
    ShiftLeft = 0x38,
    ShiftRight = 0x39,
    Add = 0x3A,
    Subtract = 0x3B,
    Multiply = 0x3C,
    Divide = 0x3D,
    Modulo = 0x3E,
    RuleRef = 0x3F,
    QuestionRef1 = 0x40,
    QuestionRef2 = 0x41,
    Uint8 = 0x42,
    Uint16 = 0x43,
    Uint32 = 0x44,
    Uint64 = 0x45,
    True = 0x46,
    False = 0x47,
    ToUint = 0x48,
    ToString = 0x49,
    ToBoolean = 0x4A,
    Mid = 0x4B,
    Find = 0x4C,
    Token = 0x4D,
    StringRef1 = 0x4E,
    StringRef2 = 0x4F,
    Conditional = 0x50,
    QuestionRef3 = 0x51,
    Zero = 0x52,
    One = 0x53,
    Ones = 0x54,
    Undefined = 0x55,
    Length = 0x56,
    Dup = 0x57,
    This = 0x58,
    Span = 0x59,
    Value = 0x5A,
    Default = 0x5B,
    DefaultStore = 0x5C,
    FormMap = 0x5D,
    Catenate = 0x5E,
    Guid = 0x5F,
    Security = 0x60,
    ModelTag = 0x61,
    RefreshId = 0x62,
    WarningIf = 0x63,
    Match2 = 0x64,
}

#[derive(Copy, Clone, Debug)]
#[repr(C)]
pub struct IfrOpHeader {
    pub opcode: IfrOpCode,
    pub length_scope: u8,
}

impl IfrOpHeader {
    pub fn length(&self) -> u8 {
        self.length_scope & 0x7F
    }

    pub fn scope(&self) -> bool {
        self.length_scope & 0x80 == 0x80
    }

    pub unsafe fn cast<T>(&self) -> Option<&T> {
        if self.length() as usize >= mem::size_of::<T>() {
            unsafe { Some(&*(self as *const Self as *const T)) }
        } else {
            None
        }
    }
}

macro_rules! unsafe_field {
    ($struct: ident, $field:ident, $type:ty) => {
        pub fn $field(&self) -> Option<&$type> {
            unsafe {
                let self_ptr = self as *const Self;
                let unsafe_self = &*(self_ptr as *const $struct);
                let field_ptr = &unsafe_self.$field as *const $type;
                let length = field_ptr.add(1) as usize - self_ptr as usize;
                if self.header.length() as usize >= length {
                    Some(&*field_ptr)
                } else {
                    None
                }
            }
        }
    };
}

#[derive(Debug)]
#[repr(C)]
pub struct IfrAction {
    pub header: IfrOpHeader,
    pub question_header: IfrQuestionHeader,
}

#[repr(C)]
struct UnsafeIfrAction {
    safe: IfrAction,
    question_config: StringId,
}

impl IfrAction {
    unsafe_field!(UnsafeIfrAction, question_config, StringId);
}

#[derive(Debug)]
#[repr(C, packed)] // Has incorrect size if not packed
pub struct IfrCheckbox {
    pub header: IfrOpHeader,
    pub question: IfrQuestionHeader,
    pub flags: u8,
}

#[derive(Debug)]
#[repr(C)]
pub struct IfrForm {
    pub header: IfrOpHeader,
    pub form_id: FormId,
    pub form_title: StringId,
}

#[derive(Debug)]
#[repr(C, packed)] // Has incorrect size if not packed
pub struct IfrNumeric {
    pub header: IfrOpHeader,
    pub question: IfrQuestionHeader,
    pub flags: u8,
    //TODO: MinValue, MaxValue, Step
}

#[derive(Debug)]
#[repr(C)]
pub struct IfrOneOf {
    pub header: IfrOpHeader,
    pub question: IfrQuestionHeader,
    pub flags: u8,
    //TODO: MinValue, MaxValue, Step
}

#[repr(C)]
pub struct IfrOneOfOption {
    pub header: IfrOpHeader,
    pub option: StringId,
    pub flags: u8,
    pub kind: IfrTypeKind,
    pub value: IfrTypeValue,
}

#[derive(Debug)]
#[repr(C)]
pub struct IfrOrderedList {
    pub header: IfrOpHeader,
    pub question: IfrQuestionHeader,
    pub max_containers: u8,
    pub flags: u8,
}

#[derive(Debug)]
#[repr(C)]
pub struct IfrRef {
    pub header: IfrOpHeader,
    pub question: IfrQuestionHeader,
}

#[repr(C)]
struct UnsafeIfrRef {
    safe: IfrRef,
    form_id: FormId,
    question_id: QuestionId,
    formset_id: Guid,
    device_path: *const u16,
}

impl IfrRef {
    unsafe_field!(UnsafeIfrRef, form_id, FormId);
    unsafe_field!(UnsafeIfrRef, question_id, QuestionId);
    unsafe_field!(UnsafeIfrRef, formset_id, Guid);
    unsafe_field!(UnsafeIfrRef, device_path, *const u16);
}

#[repr(C, packed)] // Has incorrect size if not packed
pub struct IfrSubtitle {
    pub header: IfrOpHeader,
    pub statement: IfrStatementHeader,
    pub flags: u8,
}

#[derive(Debug)]
#[repr(C)]
pub struct IfrText {
    pub header: IfrOpHeader,
    pub statement: IfrStatementHeader,
    pub text_two: StringId,
}
