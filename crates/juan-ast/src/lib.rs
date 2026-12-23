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
    Int(i64),
    Bool(bool),
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Clone)]
pub enum Expr {
    Literal(Literal),
    Identifier,
    BinaryOp {
        op: Op,
        left: NodeId,
        right: NodeId,
    },
    UnaryOp {
        op: UnaryOp,
        operand: NodeId,
    },
    // TODO: once statements are in, change NodeId to like a statementid
    Block {
        statements: Vec<NodeId>,
        tail: Option<NodeId>,
    },
    Call {
        callee: NodeId,
        args: Vec<NodeId>,
    },
    If {
        condition: NodeId,
        then_branch: NodeId,
        else_branch: Option<NodeId>,
    },
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Node {
    pub expr: Expr,
    pub span: Span,
}

pub type SyntaxTree = Arena<Node>;
pub type NodeId = Idx<Node>;

#[derive(Debug, PartialEq, Eq, Clone)]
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
    pub body: NodeId,
    pub return_type: Option<TypeRef>,
    pub params: Vec<ParamDecl>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ParsedModule {
    pub tree: SyntaxTree,
    pub decl: ModuleDecl,
    pub functions: Vec<FunctionDecl>,
}
