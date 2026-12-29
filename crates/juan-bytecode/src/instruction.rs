use crate::macros::define_opcodes;

define_opcodes! {
    PushInt(value: i32),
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
