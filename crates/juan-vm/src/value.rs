use juan_bytecode::{Instruction, for_each_value_type};
use juan_types::{IntType, TypeKind};

macro_rules! define_values {
    (
        integers {
            $( $int:ident => $int_ty:ty, $int_op:ident; )*
        }
        floats {
            $( $float:ident => $float_ty:ty, $float_op:ident; )*
        }
        other {
            $( $other:ident $(($other_ty:ty))? => $other_op:ident; )*
        }
    ) => {
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub enum Value {
            $( $int($int_ty), )*
            $( $float($float_ty), )*
            $( $other $(($other_ty))?, )*
        }

        impl std::fmt::Display for Value {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                match self {
                    $( Self::$int(value) => std::fmt::Display::fmt(value, f), )*
                    $( Self::$float(value) => std::fmt::Display::fmt(value, f), )*
                    Self::Bool(value) => std::fmt::Display::fmt(value, f),
                    Self::Unit => f.write_str("()"),
                }
            }
        }

        impl Value {
            pub fn kind(&self) -> TypeKind {
                match self {
                    $( Self::$int(_) => TypeKind::Int(IntType::$int), )*
                    $( Self::$float(_) => TypeKind::Float(FloatType::$float), )*
                    $( Self::$other { .. } => TypeKind::$other, )*
                }
            }

            pub fn from_push(instruction: Instruction) -> Option<Self> {
                match instruction {
                    $(
                        Instruction::$int_op { value } => Some(Self::$int(value)),
                    )*
                    $(
                        Instruction::$float_op { value } => Some(Self::$float(value)),
                    )*
                    Instruction::PushBool { value } => Some(Self::Bool(value != 0)),
                    Instruction::PushUnit {} => Some(Self::Unit),
                    _ => None,
                }
            }
        }

        macro_rules! push_instruction {
            () => {
                $( Instruction::$int_op { .. } | )*
                $( Instruction::$float_op { .. } | )*
                $( Instruction::$other_op { .. } )|*
            };
        }

        pub(super) use push_instruction;
    };
}

for_each_value_type!(define_values);
