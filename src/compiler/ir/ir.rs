#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum IRType {
    Int,
    Bool,
    String,
    Float,
    Char,
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum IRValue{
    Int(i64),
    Bool(bool),
    String(String),
    Float(f64),
    Char(char),
    Temp(String),
    Identifier(String),
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum IRInstr {
    Assign {
        target: String,
        value: IRValue,
    },
    Binary {
        target: String,
        op: BinOp,
        lhs: IRValue,
        rhs: IRValue,
    },
    Print(IRValue),
}

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug)]
#[allow(dead_code)]
pub struct IRFunction {
    pub name: String,
    pub body: Vec<IRInstr>,
    pub var_types: std::collections::HashMap<String, IRType>,
}
