use juan_span::Span;
use la_arena::{Arena, Idx};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Eq,
    Ne,
    Ge,
    Gt,
    Le,
    Lt,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum UnaryOp {
    Neg,
    Not,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone, Copy)]
pub enum Literal {
    Int(u128),
    Bool(bool),
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum Stmt {
    ExprStmt(ExprId),
    VariableDecl {
        name: Span,
        span: Span,
        var_type: TypeRef,
        value: ExprId,
    },
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum Expr {
    Literal(Literal),
    Identifier,
    BinaryOp {
        op: Op,
        left: ExprId,
        right: ExprId,
    },
    UnaryOp {
        op: UnaryOp,
        operand: ExprId,
    },
    Block {
        statements: Vec<Stmt>,
        tail: Option<ExprId>,
    },
    Call {
        callee: ExprId,
        args: Vec<ExprId>,
    },
    If {
        condition: ExprId,
        then_branch: ExprId,
        else_branch: Option<ExprId>,
    },
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ExprNode {
    pub expr: Expr,
    pub span: Span,
}

pub type SyntaxTree = Arena<ExprNode>;
pub type ExprId = Idx<ExprNode>;

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub struct TypeRef {
    pub name: Span,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ModuleDecl {
    pub path_span: Span,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct ParamDecl {
    pub name: Span,
    pub span: Span,
    pub ty: TypeRef,
}

#[derive(Debug, PartialEq, Eq, Clone)]
pub struct FunctionDecl {
    pub name: Span,
    pub span: Span,
    pub body: ExprId,
    pub return_type: Option<TypeRef>,
    pub params: Vec<ParamDecl>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParsedModule {
    pub tree: SyntaxTree,
    pub decl: ModuleDecl,
    pub functions: Vec<FunctionDecl>,
}
