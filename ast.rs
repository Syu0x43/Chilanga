#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Type {
    Int,
    Char,
    Float,
}

pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
}

pub struct Program {
    pub functions: Vec<Function>,
}

pub struct Function {
    pub ret: Type,
    pub name: String,
    pub params: Vec<Param>,
    pub body: Vec<Stmt>,
}

pub struct Param {
    pub ty: Type,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Int(i64),
    Char(char),
    Var { name: String, line: usize },
    Unary { name: String, value: Box<Expr> },
    Binary { name: String, value: Box<Expr> },
    Assign { name: String, value: Box<Expr> },
    Call { name: String, args: Vec<Expr> },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    VariableDeclaration {
        ty: Type,
        name: String,
        init: Option<Expr>,
    },

    Expr(Expr),
    Return(Option<Expr>),
    If {
        cond: Expr,
        then: Box<Stmt>,
        else_branch: Option<Box<Stmt>>,
    },

    For {
        init: Option<Box<Stmt>>,
        cond: Option<Expr>,
        step: Option<Expr>,
        body: Box<Stmt>,
    },
    Block(Vec<Stmt>),
}
