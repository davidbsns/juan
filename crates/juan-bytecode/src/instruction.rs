use crate::{for_each_value_type, macros::define_opcodes};

macro_rules! define_instructions {
    (
        integers {
            $( $int:ident => $int_ty:ty, $int_op:ident; )*
        }
        floats {
            $( $float:ident => $float_ty:ty, $float_op:ident; )*
        }
        other $other:tt
    ) => {
        define_opcodes! {
            $( $int_op(value: $int_ty), )*
            $( $float_op(value: $float_ty), )*

            PushUnit(),
            PushBool(value: u8),

            LoadLocal(slot: u32),
            StoreLocal(slot: u32),

            Add(),
            Sub(),
            Mul(),
            Div(),
            Rem(),
            Neg(),
            Not(),

            Eq(),
            Ne(),
            Ge(),
            Gt(),
            Le(),
            Lt(),

            Pop(),

            Call(function: u32, arguments: u32),

            Jump(target: u32),
            JumpIfTrue(target: u32),
            JumpIfFalse(target: u32),

            Return(),
        }
    };
}

for_each_value_type!(define_instructions);
