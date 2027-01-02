use crate::{VMError, Value};
use juan_bytecode::{Opcode, for_each_value_type};

fn compare_values<T: PartialOrd>(lhs: T, op: Opcode, rhs: T) -> bool {
    match op {
        Opcode::Gt => lhs > rhs,
        Opcode::Ge => lhs >= rhs,
        Opcode::Lt => lhs < rhs,
        Opcode::Le => lhs <= rhs,
        _ => unreachable!(),
    }
}

macro_rules! define_operations {
    (
        integers { $( $int:ident => $int_ty:ty, $int_op:ident; )* }
        floats { $( $float:ident => $float_ty:ty, $float_op:ident; )* }
        other $other:tt
    ) => {
        impl Value {
            pub fn arithmetic(self, op: Opcode, rhs: Self) -> Result<Self, VMError> {
                match (self, rhs) {
                    $(
                        (Self::$int(lhs), Self::$int(rhs)) => {
                            let (op_char, result) = match op {
                                Opcode::Add => ('+', lhs.checked_add(rhs)),
                                Opcode::Sub => ('-', lhs.checked_sub(rhs)),
                                Opcode::Mul => ('*', lhs.checked_mul(rhs)),
                                Opcode::Div => {
                                    if rhs == 0 {
                                        return Err(VMError::DivisionByZero);
                                    }

                                    ('/', lhs.checked_div(rhs))
                                }
                                Opcode::Rem => {
                                    if rhs == 0 {
                                        return Err(VMError::RemainderByZero);
                                    }

                                    ('%', lhs.checked_rem(rhs))
                                }
                                _ => unreachable!(),
                            };

                            result.map(Self::$int).ok_or(VMError::IntegerOverflow {
                                lhs: Self::$int(lhs),
                                rhs: Self::$int(rhs),
                                op_char,
                            })
                        }
                    )*

                    _ => Err(VMError::InvalidOperandType {
                        expected: self.kind(),
                        got: rhs.kind(),
                    }),
                }
            }

            pub fn compare(self, op: Opcode, rhs: Self) -> Result<bool, VMError> {
                match (self, rhs) {
                    $(
                        (Self::$int(lhs), Self::$int(rhs)) =>
                            Ok(compare_values(lhs, op, rhs)),
                    )*
                    $(
                        (Self::$float(lhs), Self::$float(rhs)) =>
                            Ok(compare_values(lhs, op, rhs)),
                    )*
                    _ => Err(VMError::InvalidOperandType {
                        expected: self.kind(),
                        got: rhs.kind(),
                    }),
                }
            }

            pub fn negate(self) -> Result<Self, VMError> {
                match self {
                    $(
                        Self::$int(value) if self.kind().is_signed_integer() => {
                            value.checked_neg()
                                .map(Self::$int)
                                .ok_or(VMError::UnaryIntegerOverflow {
                                    operand: self,
                                    op_char: '-',
                                })
                        }
                    )*
                    $(
                        Self::$float(value) => Ok(Self::$float(-value)),
                    )*
                    _ => Err(VMError::InvalidNegation(self.kind())),
                }
            }
        }
    };
}

for_each_value_type!(define_operations);
