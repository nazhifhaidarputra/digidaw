use std::fmt::{Display, Formatter, Result as FmtResult};

use crate::keyword::Keyword;

/// The types of values that can be compiled so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ValueType {
    I32,
    U32,
    I64,
    U64,
    F32,
    F64,
    Bool,
    /// A byte address in the module's memory.
    Ptr,
    V4F32,
    V2F64,
    /// The result of comparing two `v4f32` vectors.
    V4Mask,
    /// The result of comparing two `v2f64` vectors.
    V2Mask,
}

impl ValueType {
    pub(crate) fn from_keyword(keyword: Keyword) -> Option<Self> {
        Some(match keyword {
            Keyword::I32 => Self::I32,
            Keyword::U32 => Self::U32,
            Keyword::I64 => Self::I64,
            Keyword::U64 => Self::U64,
            Keyword::F32 => Self::F32,
            Keyword::F64 => Self::F64,
            Keyword::Bool => Self::Bool,
            Keyword::Ptr => Self::Ptr,
            Keyword::V4F32 => Self::V4F32,
            Keyword::V2F64 => Self::V2F64,
            Keyword::V4Mask => Self::V4Mask,
            Keyword::V2Mask => Self::V2Mask,
            _ => return None,
        })
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::I32 => "i32",
            Self::U32 => "u32",
            Self::I64 => "i64",
            Self::U64 => "u64",
            Self::F32 => "f32",
            Self::F64 => "f64",
            Self::Bool => "bool",
            Self::Ptr => "ptr",
            Self::V4F32 => "v4f32",
            Self::V2F64 => "v2f64",
            Self::V4Mask => "v4mask",
            Self::V2Mask => "v2mask",
        }
    }

    pub fn is_integer(self) -> bool {
        matches!(self, Self::I32 | Self::U32 | Self::I64 | Self::U64)
    }

    pub fn is_signed_integer(self) -> bool {
        matches!(self, Self::I32 | Self::I64)
    }

    pub fn is_float(self) -> bool {
        matches!(self, Self::F32 | Self::F64)
    }

    pub fn is_float_vector(self) -> bool {
        matches!(self, Self::V4F32 | Self::V2F64)
    }

    pub fn is_mask(self) -> bool {
        matches!(self, Self::V4Mask | Self::V2Mask)
    }

    pub fn is_vector(self) -> bool {
        self.is_float_vector() || self.is_mask()
    }

    /// The type of one lane, for vectors of numbers.
    pub fn lane_type(self) -> Option<Self> {
        match self {
            Self::V4F32 => Some(Self::F32),
            Self::V2F64 => Some(Self::F64),
            _ => None,
        }
    }

    /// The vector whose lanes have this type.
    pub(crate) fn vector_of(self) -> Option<Self> {
        match self {
            Self::F32 => Some(Self::V4F32),
            Self::F64 => Some(Self::V2F64),
            _ => None,
        }
    }

    pub(crate) fn mask_type(self) -> Option<Self> {
        match self {
            Self::V4F32 => Some(Self::V4Mask),
            Self::V2F64 => Some(Self::V2Mask),
            _ => None,
        }
    }

    pub(crate) fn lanes(self) -> u8 {
        match self {
            Self::V4F32 | Self::V4Mask => 4,
            Self::V2F64 | Self::V2Mask => 2,
            _ => 1,
        }
    }

    /// The size in memory as a power of two: 2 means 4 bytes. Masks and `bool` cannot be stored.
    pub fn size_log2(self) -> Option<u32> {
        match self {
            Self::I32 | Self::U32 | Self::F32 | Self::Ptr => Some(2),
            Self::I64 | Self::U64 | Self::F64 => Some(3),
            Self::V4F32 | Self::V2F64 => Some(4),
            Self::Bool | Self::V4Mask | Self::V2Mask => None,
        }
    }
}

impl Display for ValueType {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
        formatter.write_str(self.as_str())
    }
}
