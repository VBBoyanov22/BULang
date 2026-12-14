use crate::compiler::ir::ir::*;
use crate::parser::ast::*;
use std::collections::HashMap;

pub struct LoweringContext {
    temp_counter: usize,
    var_types: HashMap<String, IRType>,
}

impl LoweringContext {
    pub fn new() -> Self {
        Self {
            temp_counter: 0,
            var_types: HashMap::new(),
        }
    }

    fn new_temp(&mut self) -> String {
        let t = format!("t{}", self.temp_counter);
        self.temp_counter += 1;
        t
    }

    pub fn lower_stmt(&mut self, stmt: &Stmt, out: &mut Vec<IRInstr>) {
        match stmt {
            Stmt::VarDecl { name, typ, value } => {
                let ir_type = Self::type_to_ir(typ);
                self.var_types.insert(name.clone(), ir_type);
                let v = self.lower_expr(value, out);
                out.push(IRInstr::Assign {
                    target: name.clone(),
                    value: v,
                });
            }

            Stmt::Assign { name, value } => {
                let v = self.lower_expr(value, out);
                out.push(IRInstr::Assign {
                    target: name.clone(),
                    value: v,
                });
            }

            // Ignore control flow for now
            Stmt::If { .. } => {
                panic!("If lowering not implemented yet");
            }

            Stmt::While { .. } => {
                panic!("While lowering not implemented yet");
            }

            Stmt::Print(expr) => {
                let v = self.lower_expr(expr, out);
                out.push(IRInstr::Print(v));
            }

            Stmt::ExprStmt(expr) => {
                self.lower_expr(expr, out);
            }
        }
    }

    fn lower_expr(&mut self, expr: &Expr, out: &mut Vec<IRInstr>) -> IRValue {
        match expr {
            Expr::IntLiteral(n) => IRValue::Int(*n),

            Expr::FloatLiteral(f) => IRValue::Float(*f),

            Expr::BoolLiteral(b) => IRValue::Bool(*b),

            Expr::CharLiteral(c) => IRValue::Char(*c),

            Expr::StringLiteral(s) => IRValue::String(s.clone()),

            Expr::Identifier(name) => IRValue::Identifier(name.clone()),

            Expr::BinaryOp { left, op, right } => {
                let l = self.lower_expr(left, out);
                let r = self.lower_expr(right, out);

                let temp = self.new_temp();

                let ir_op = match op {
                    BinaryOp::Plus => BinOp::Add,
                    BinaryOp::Minus => BinOp::Sub,
                    BinaryOp::Star => BinOp::Mul,
                    BinaryOp::Slash => BinOp::Div,

                    BinaryOp::Greater | BinaryOp::Equal => {
                        panic!("Comparison operators not lowered yet");
                    }
                };

                out.push(IRInstr::Binary {
                    target: temp.clone(),
                    op: ir_op,
                    lhs: l,
                    rhs: r,
                });

                IRValue::Temp(temp)
            }
        }
    }

    pub fn var_types(&self) -> HashMap<String, IRType> {
        self.var_types.clone()
    }

    fn type_to_ir(typ: &Type) -> IRType {
        match typ {
            Type::Cqlo => IRType::Int,
            Type::Bulevo => IRType::Bool,
            Type::Niz => IRType::String,
            Type::Drobno => IRType::Float,
            Type::Simvol => IRType::Char,
            Type::Vremenno(inner) => Self::type_to_ir(inner),
        }
    }
}
