macro_rules! define_opcodes {
    (
        $(
            $name:ident (
                $( $field:ident : $ty:ty ),*
            )
        ),* $(,)?
    ) => {
        #[repr(u8)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, ::num_enum::TryFromPrimitive)]
        pub enum Opcode {
            $(
                $name,
            )*
        }

        impl Opcode {
            pub const fn name(self) -> &'static str {
                match self {
                    $(
                        Self::$name => stringify!($name),
                    )*
                }
            }

            pub const fn size(self) -> usize {
                match self {
                    $(
                        Self::$name => 1 $(+ size_of::<$ty>())*,
                    )*
                }
            }
        }

        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Instruction {
            $(
                $name {
                    $( $field: $ty, )*
                },
            )*
        }

        impl Instruction {
            pub const fn opcode(&self) -> Opcode {
                match self {
                    $(
                        Self::$name { .. } => Opcode::$name,
                    )*
                }
            }

            pub fn encode(&self, bytes: &mut Vec<u8>) {
                bytes.push(self.opcode() as u8);

                match self {
                    $(
                        Self::$name { $( $field ),* } => {
                            $(
                                bytes.extend_from_slice(&$field.to_le_bytes());
                            )*
                        }
                    )*
                }
            }

            pub fn decode(bytes: &mut &[u8]) -> Result<Self, $crate::error::InstructionError> {
                let (&byte, rest) = bytes
                    .split_first()
                    .ok_or($crate::error::InstructionError::UnexpectedEnd)?;

                let opcode = Opcode::try_from(byte)
                    .map_err(|_| $crate::error::InstructionError::InvalidOpcode(byte))?;

                let mut remaining = rest;

                let instruction = match opcode {
                    $(
                        Opcode::$name => Self::$name {
                            $(
                                $field: {
                                    let (value, rest) = remaining
                                        .split_first_chunk::<{ size_of::<$ty>() }>()
                                        .ok_or($crate::error::InstructionError::UnexpectedEnd)?;

                                    remaining = rest;

                                    <$ty>::from_le_bytes(*value)
                                },
                            )*
                        },
                    )*
                };

                *bytes = remaining;

                Ok(instruction)
            }
        }
    };
}

#[macro_export]
macro_rules! for_each_value_type {
    ($callback:ident) => {
        $callback! {
            integers {
                I8 => i8, PushI8;
                I16 => i16, PushI16;
                I32 => i32, PushI32;
                I64 => i64, PushI64;
                U8 => u8, PushU8;
                U16 => u16, PushU16;
                U32 => u32, PushU32;
                U64 => u64, PushU64;
            }
            floats {
            }
            other {
                Bool(bool) => PushBool;
                Unit => PushUnit;
            }
        }
    };
}

pub(crate) use define_opcodes;
