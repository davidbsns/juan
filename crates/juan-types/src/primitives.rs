use crate::{IntType, Signedness, TypeKind, macros::define_primitives};

define_primitives! {
    integers {
        I8, U8 => W8: i8, u8;
        I16, U16 => W16: i16, u16;
        I32, U32 => W32: i32, u32;
        I64, U64 => W64: i64, u64;
        I128, U128 => W128: i128, u128;
        ISIZE, USIZE => Pointer: isize, usize;
    }
    floats {
        F32 => f32;
        F64 => f64;
    }
    other {
        bool => "bool": TypeKind::Bool;
        unit => "Unit": TypeKind::Unit;
    }
}
