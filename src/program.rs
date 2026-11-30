use std::collections::BTreeMap;

#[derive(Clone, Copy)]
pub(crate) enum Instruction {
    Add(i32),
    Move(i32),
    Input,
    Output,
    JumpIfZero(usize),
    JumpIfNonzero(usize),
    Reset,
    Jump(u8),
    Call(u8),
    Return,
    LoadArgument(usize),
    StoreArgument(usize),
    LoadReturn,
}

pub(crate) struct Program {
    pub(crate) instructions: Vec<Instruction>,
    pub(crate) labels: BTreeMap<u8, usize>,
}
