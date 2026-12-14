#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub enum Type {
    Cqlo,
    Bulevo,
    Niz,
    Drobno,
    Simvol,
    Vremenno(Box<Type>),
}

#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub enum Expr {
    IntLiteral(i64),
    FloatLiteral(f64),
    BoolLiteral(bool),
    CharLiteral(char),
    StringLiteral(String),
    Identifier(String),
    BinaryOp {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
    },
}

#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
pub enum BinaryOp {
    Plus,
    Minus,
    Star,
    Slash,
    Greater,
    Equal,
}

#[derive(Debug, Clone, PartialEq)]
#[allow(dead_code)]
#[allow(clippy::enum_variant_names)]
pub enum Stmt {
    VarDecl {
        name: String,
        typ: Type,
        value: Expr,
    },
    Assign {
        name: String,
        value: Expr,
    },
    If {
        cond: Expr,
        body: Vec<Stmt>,
        else_body: Option<Vec<Stmt>>,
    },
    While {
        cond: Expr,
        body: Vec<Stmt>,
    },
    Print(Expr),
    ExprStmt(Expr),
}
