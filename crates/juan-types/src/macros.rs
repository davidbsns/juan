macro_rules! define_int_types {
    ($($signed:ident, $unsigned:ident => $width:ident : $ty:ty),* $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
        pub enum IntWidth {
            $(
                $width,
            )*
        }

        impl IntWidth {
            pub const fn bits(self) -> u32 {
                match self {
                    $(
                        Self::$width => <$ty>::BITS,
                    )*
                }
            }
        }

        impl IntType {
            $(
                pub const $signed: Self = Self {
                    signedness: Signedness::Signed,
                    width: IntWidth::$width,
                };

                pub const $unsigned: Self = Self {
                    signedness: Signedness::Unsigned,
                    width: IntWidth::$width,
                };
            )*
        }
    };
}

pub(crate) use define_int_types;

macro_rules! define_float_types {
    ($($format:ident),+ $(,)?) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
        pub enum FloatType {
            $($format,)+
        }
    };
}

pub(crate) use define_float_types;

macro_rules! define_primitive_ids {
    ($($field:ident => ($name:expr, $kind:expr)),+ $(,)?) => {
        #[derive(Debug, Clone)]
        pub struct PrimitiveTypes {
            $(pub $field: $crate::TypeId,)+
        }

        impl std::fmt::Display for TypeKind {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                $(if *self == $kind { return f.write_str($name); })+
                unreachable!("missing primitive name for {self:?}")
            }
        }

        impl PrimitiveTypes {
            pub fn new(table: &mut $crate::TypeTable) -> Self {
                Self {
                    $($field: table.intern($kind),)+
                }
            }

            pub fn iter(&self) -> impl Iterator<Item = (&'static str, $crate::TypeId)> {
                [$(($name, self.$field),)+].into_iter()
            }
        }
    };
}

pub(crate) use define_primitive_ids;

macro_rules! define_primitives {
    (
        integers { $($signed:ident, $unsigned:ident => $width:ident : $i:ident, $u:ident;)+ }
        floats { $($format:ident => $float:ident;)+ }
        other { $($field:ident => $name:literal : $kind:expr;)+ }
    ) => {
        $crate::macros::define_int_types! {
            $($signed, $unsigned => $width : $i),+
        }
        $crate::macros::define_float_types! { $($format),+ }

        $crate::macros::define_primitive_ids! {
            $(
                $i => (stringify!($i), TypeKind::Int(IntType::$signed)),
                $u => (stringify!($u), TypeKind::Int(IntType::$unsigned)),
            )+
            $($float => (stringify!($float), TypeKind::Float(FloatType::$format)),)+
            $($field => ($name, $kind),)+
        }
    };
}

pub(crate) use define_primitives;
