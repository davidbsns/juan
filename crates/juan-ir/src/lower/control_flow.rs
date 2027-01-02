use juan_ast::ExprId;
use juan_sema::Binding;
use juan_types::LocalId;

use crate::{
    BlockId, Constant, InstructionKind, MachineType, Operand, Rvalue, TerminatorKind,
    lower::FunctionLowerer,
};

impl FunctionLowerer<'_> {
    pub(super) fn lower_call(&mut self, id: ExprId, callee: ExprId, args: &[ExprId]) -> Operand {
        let Binding::Function(function) = self.function.bindings[&callee] else {
            unreachable!("expected function binding")
        };

        let arguments = args.iter().map(|&arg| self.lower_expr(arg)).collect();

        let destination = self.new_temp(id);
        let target = self.builder.new_block();

        self.builder.terminate(
            TerminatorKind::Call {
                function,
                arguments,
                destination,
                target,
            },
            self.ast[id].span,
        );

        self.builder.switch_to(target);

        Operand::Local(destination)
    }

    pub(super) fn lower_if(
        &mut self,
        id: ExprId,
        condition: ExprId,
        then_branch: ExprId,
        else_branch: Option<ExprId>,
    ) -> Operand {
        let span = self.ast[id].span;
        let condition = self.lower_expr(condition);

        let then_block = self.builder.new_block();
        let else_block = self.builder.new_block();
        let merge_block = self.builder.new_block();

        let destination = (self.expr_type(id) != MachineType::Unit).then(|| self.new_temp(id));

        self.builder.terminate(
            TerminatorKind::Branch {
                condition,
                then_block,
                else_block,
            },
            span,
        );

        self.builder.switch_to(then_block);
        self.lower_branch(then_branch, destination, merge_block);

        self.builder.switch_to(else_block);

        if let Some(branch) = else_branch {
            self.lower_branch(branch, destination, merge_block);
        } else {
            assert!(destination.is_none());
            self.builder
                .terminate(TerminatorKind::Goto(merge_block), span);
        }

        self.builder.switch_to(merge_block);

        match destination {
            Some(local) => Operand::Local(local),
            None => Operand::Constant(Constant::Unit),
        }
    }

    fn lower_branch(&mut self, id: ExprId, destination: Option<LocalId>, merge_block: BlockId) {
        let span = self.ast[id].span;
        let operand = self.lower_expr(id);

        if let Some(destination) = destination {
            self.builder.emit(
                InstructionKind::Assign {
                    destination,
                    value: Rvalue::Use(operand),
                },
                span,
            );
        }

        self.builder
            .terminate(TerminatorKind::Goto(merge_block), span);
    }
}
