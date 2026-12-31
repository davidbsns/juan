use index_vec::define_index_type;

define_index_type! {
    pub struct TypeId = u32;
}

define_index_type! {
    pub struct FunctionId = u32;
}

define_index_type! {
    pub struct LocalId = u32;
}

define_index_type! {
    pub struct ModuleId = u32;
}
