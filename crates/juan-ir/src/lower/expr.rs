use juan_ast::{Expr, ExprId, Literal, UnaryOp};
use juan_sema::Binding;
use juan_types::Sign;

use crate::{Constant, MachineType, Operand, Rvalue, lower::FunctionLowerer};

impl FunctionLowerer<'_> {
    pub(super) fn lower_expr(&mut self, id: ExprId) -> Operand {
        let node = &self.ast[id];

        match &node.expr {
            Expr::Literal(literal) => {
                Operand::Constant(self.lower_literal(*literal, self.expr_type(id)))
            }

            Expr::Identifier(_) => {
                let Binding::Local(local) = self.function.bindings[&id] else {
                    unreachable!("expected local binding")
                };

                Operand::Local(local)
            }

            Expr::Group { inner } => self.lower_expr(*inner),

            Expr::BinaryOp { op, left, right } => {
                let lhs = self.lower_expr(*left);
                let rhs = self.lower_expr(*right);

                self.assign_temp(id, Rvalue::Binary { op: *op, lhs, rhs })
            }

            Expr::UnaryOp { op, operand } => self.lower_unary(id, *op, *operand),

            Expr::Block { statements, tail } => {
                for stmt in statements {
                    self.lower_stmt(stmt);
                }

                match tail {
                    Some(id) => self.lower_expr(*id),
                    None => Operand::Constant(Constant::Unit),
                }
            }

            Expr::Call { callee, args } => self.lower_call(id, *callee, args),

            Expr::If {
                condition,
                then_branch,
                else_branch,
            } => self.lower_if(id, *condition, *then_branch, *else_branch),
        }
    }

    fn lower_literal(&self, literal: Literal, ty: MachineType) -> Constant {
        match (literal, ty) {
            (Literal::Int(bits), MachineType::Int(ty)) => Constant::Int { bits, ty },
            (Literal::Bool(value), MachineType::Bool) => Constant::Bool(value),

            _ => unreachable!("literal and resolved type disagree"),
        }
    }

    fn lower_unary(&mut self, id: ExprId, op: UnaryOp, operand: ExprId) -> Operand {
        if op == UnaryOp::Neg
            && let Expr::Literal(Literal::Int(value)) = &self.ast[self.ast.ungroup(operand)].expr
        {
            let MachineType::Int(ty) = self.expr_type(id) else {
                unreachable!("expected integer type")
            };

            let bits = ty.literal_bits(*value, Sign::Negative);
            return Operand::Constant(Constant::Int { bits, ty });
        }

        let operand = self.lower_expr(operand);
        self.assign_temp(id, Rvalue::Unary { op, operand })
    }
}
