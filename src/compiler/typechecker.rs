use crate::parser::ast::*;
use std::collections::HashMap;

pub struct TypeChecker {
    variables: HashMap<String, Type>,
}

impl TypeChecker {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }

    pub fn check(&mut self, stmts: &[Stmt]) -> Result<(), String> {
        for stmt in stmts {
            self.check_stmt(stmt)?;
        }
        Ok(())
    }

    fn check_stmt(&mut self, stmt: &Stmt) -> Result<(), String> {
        match stmt {
            Stmt::VarDecl { name, typ, value } => {
                let expr_type = self.infer_type(value)?;
                if !Self::is_assignable(typ, &expr_type) {
                    return Err(format!(
                        "Type mismatch for variable '{}': declared as {:?}, but got {:?}",
                        name, typ, expr_type
                    ));
                }
                self.variables.insert(name.clone(), typ.clone());
                Ok(())
            }

            Stmt::Assign { name, value } => {
                let var_type = self
                    .variables
                    .get(name)
                    .ok_or_else(|| format!("Undefined variable: {}", name))?
                    .clone();

                let expr_type = self.infer_type(value)?;
                if !Self::is_assignable(&var_type, &expr_type) {
                    return Err(format!(
                        "Type mismatch for assignment to '{}': expected {:?}, but got {:?}",
                        name, var_type, expr_type
                    ));
                }
                Ok(())
            }

            Stmt::If { cond, body, else_body } => {
                let cond_type = self.infer_type(cond)?;
                if cond_type != Type::Bulevo {
                    return Err(format!(
                        "If condition must be boolean, got {:?}",
                        cond_type
                    ));
                }

                for s in body {
                    self.check_stmt(s)?;
                }

                if let Some(else_stmts) = else_body {
                    for s in else_stmts {
                        self.check_stmt(s)?;
                    }
                }
                Ok(())
            }

            Stmt::While { cond, body } => {
                let cond_type = self.infer_type(cond)?;
                if cond_type != Type::Bulevo {
                    return Err(format!(
                        "While condition must be boolean, got {:?}",
                        cond_type
                    ));
                }

                for s in body {
                    self.check_stmt(s)?;
                }
                Ok(())
            }

            Stmt::Print(_) => Ok(()),

            Stmt::ExprStmt(_) => Ok(()),
        }
    }

    fn infer_type(&self, expr: &Expr) -> Result<Type, String> {
        match expr {
            Expr::IntLiteral(_) => Ok(Type::Cqlo),
            Expr::FloatLiteral(_) => Ok(Type::Drobno),
            Expr::BoolLiteral(_) => Ok(Type::Bulevo),
            Expr::CharLiteral(_) => Ok(Type::Simvol),
            Expr::StringLiteral(_) => Ok(Type::Niz),
            Expr::Identifier(name) => self
                .variables
                .get(name)
                .cloned()
                .ok_or_else(|| format!("Undefined variable: {}", name)),
            Expr::BinaryOp { left, op, right } => {
                let left_type = Self::value_type(&self.infer_type(left)?);
                let right_type = Self::value_type(&self.infer_type(right)?);

                if left_type != right_type {
                    return Err(format!(
                        "Binary operation type mismatch: {:?} and {:?}",
                        left_type, right_type
                    ));
                }

                match op {
                    BinaryOp::Plus | BinaryOp::Minus | BinaryOp::Star | BinaryOp::Slash => {
                        if left_type != Type::Cqlo {
                            return Err(format!(
                                "Arithmetic operations only work on integers, got {:?}",
                                left_type
                            ));
                        }
                        Ok(Type::Cqlo)
                    }
                    BinaryOp::Greater | BinaryOp::Equal => {
                        if left_type != Type::Cqlo {
                            return Err(format!(
                                "Comparison operations only work on integers, got {:?}",
                                left_type
                            ));
                        }
                        Ok(Type::Bulevo)
                    }
                }
            }
        }
    }

    fn is_assignable(expected: &Type, actual: &Type) -> bool {
        Self::value_type(expected) == Self::value_type(actual)
    }

    fn value_type(typ: &Type) -> Type {
        match typ {
            Type::Vremenno(inner) => Self::value_type(inner),
            other => other.clone(),
        }
    }
}
