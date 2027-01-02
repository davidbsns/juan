use juan_ast::{ExprId, FunctionDecl, SyntaxTree};
use juan_sema::SemanticFunction;
use juan_types::{LocalId, TypeTable};

use crate::{
    Function, InstructionKind, MachineType, Operand, Rvalue, TerminatorKind,
    builder::FunctionBuilder, lower::FunctionLowerer,
};

impl<'a> FunctionLowerer<'a> {
    pub fn new(ast: &'a SyntaxTree, function: SemanticFunction, types: &'a TypeTable) -> Self {
        let mut builder = FunctionBuilder::new();

        for (id, local) in function.locals.iter_enumerated() {
            let ty = MachineType::from(*types.get(local.type_id));
            let span = local.type_span.unwrap_or(local.name);

            let allocated = builder.new_local(ty, span);

            debug_assert_eq!(id, allocated);
        }

        Self {
            ast,
            function,
            types,
            builder,
        }
    }

    pub(super) fn lower(mut self, decl: &FunctionDecl) -> Function {
        let result = self.lower_expr(decl.body);

        self.builder
            .terminate(TerminatorKind::Return(result), self.ast[decl.body].span);

        let return_type = MachineType::from(*self.types.get(self.function.signature.return_type));

        let return_type_span = decl
            .return_type
            .as_ref()
            .map_or(decl.name.span, |ty| ty.name.span);

        self.builder.finish(
            decl.name.symbol,
            self.function.signature,
            return_type,
            decl.span,
            return_type_span,
        )
    }

    pub(super) fn expr_type(&self, id: ExprId) -> MachineType {
        let ty = self.function.expr_types[&id];
        MachineType::from(*self.types.get(ty))
    }

    pub(super) fn new_temp(&mut self, id: ExprId) -> LocalId {
        self.builder
            .new_local(self.expr_type(id), self.ast[id].span)
    }

    pub(super) fn assign_temp(&mut self, id: ExprId, value: Rvalue) -> Operand {
        let destination = self.new_temp(id);

        self.builder.emit(
            InstructionKind::Assign { destination, value },
            self.ast[id].span,
        );

        Operand::Local(destination)
    }
}
