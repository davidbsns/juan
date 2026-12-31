use juan_ast::{Expr, ExprId, ParsedModule, Stmt, SyntaxTree};

pub fn print(module: &ParsedModule, input: &str) {
    println!("Module {}", module.decl.path_span.text(input));
    for f in &module.functions {
        let ret = f
            .return_type
            .as_ref()
            .map(|ty| ty.name.text(input))
            .unwrap_or("()");
        println!("  Function {} -> {ret}", f.name.text(input));
        for param in &f.params {
            println!(
                "    Param {}: {}",
                param.name.text(input),
                param.ty.name.text(input)
            );
        }
        expression(&module.tree, input, f.body, 4, "body");
    }
}

fn expression(tree: &SyntaxTree, input: &str, id: ExprId, depth: usize, role: &str) {
    let node = &tree[id];
    let child = |role, id| expression(tree, input, id, depth + 2, role);
    print!("{:depth$}{role} {:?} ", "", node.span.range());
    match &node.expr {
        Expr::Identifier => println!("Identifier {}", node.span.text(input)),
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
                        let name = name.text(input);
                        if let Some(ty) = var_type {
                            println!("{:depth$}  let {name}: {}", "", ty.name.text(input));
                        } else {
                            println!("{:depth$}  let {name}", "");
                        }
                        expression(tree, input, *value, depth + 4, "value");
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
