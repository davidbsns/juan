use juan_ast::{Expr, ExprId, ParsedModule, Stmt, SyntaxTree};
use juan_span::Interner;

pub fn print(module: &ParsedModule, interner: &Interner) {
    println!("Module {}", module.decl.path.to_dotted_format(interner));
    for f in &module.functions {
        let ret = f
            .return_type
            .as_ref()
            .map(|ty| interner.resolve(ty.name.symbol))
            .unwrap_or("()");
        println!("  Function {} -> {ret}", interner.resolve(f.name.symbol));
        for param in &f.params {
            println!(
                "    Param {}: {}",
                interner.resolve(param.name.symbol),
                interner.resolve(param.ty.name.symbol)
            );
        }
        expression(&module.tree, interner, f.body, 4, "body");
    }
}

fn expression(tree: &SyntaxTree, interner: &Interner, id: ExprId, depth: usize, role: &str) {
    let node = &tree[id];
    let child = |role, id| expression(tree, interner, id, depth + 2, role);
    print!("{:depth$}{role} {:?} ", "", node.span.range());
    match &node.expr {
        Expr::Identifier(symbol) => println!("Identifier {}", interner.resolve(*symbol)),
        Expr::Literal(value) => println!("Literal {value:?}"),
        Expr::Group { inner } => {
            println!("Group");
            child("inner", *inner);
        }
        Expr::BinaryOp { op, left, right } => {
            println!("Binary {op:?}");
            child("left", *left);
            child("right", *right);
        }
        Expr::UnaryOp { op, operand } => {
            println!("Unary {op:?}");
            child("operand", *operand);
        }
        Expr::Block { statements, tail } => {
            println!("Block");
            for stmt in statements {
                match stmt {
                    Stmt::ExprStmt(id) => child("statement", *id),
                    Stmt::VariableDecl {
                        name,
                        var_type,
                        value,
                        ..
                    } => {
                        let name = interner.resolve(name.symbol);
                        if let Some(ty) = var_type {
                            println!(
                                "{:depth$}  let {name}: {}",
                                "",
                                interner.resolve(ty.name.symbol)
                            );
                        } else {
                            println!("{:depth$}  let {name}", "");
                        }
                        expression(tree, interner, *value, depth + 4, "value");
                    }
                }
            }
            if let Some(id) = tail {
                child("tail", *id);
            }
        }
        Expr::Call { callee, args } => {
            println!("Call");
            child("callee", *callee);
            for arg in args {
                child("argument", *arg);
            }
        }
        Expr::If {
            condition,
            then_branch,
            else_branch,
        } => {
            println!("If");
            child("condition", *condition);
            child("then", *then_branch);
            if let Some(id) = else_branch {
                child("else", *id);
            }
        }
    }
}
