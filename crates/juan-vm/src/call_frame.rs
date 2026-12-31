use juan_types::{FunctionId, ModuleId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct CallFrame {
    pub module_id: ModuleId,
    pub function_id: FunctionId,
    pub ip: usize,
    pub stack_base: usize,
}
