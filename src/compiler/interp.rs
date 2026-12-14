use crate::compiler::ir::ir::*;
use std::collections::HashMap;

#[allow(dead_code)]
pub struct Interpreter {
    variables: HashMap<String, IRValue>,
}

#[allow(dead_code)]
impl Interpreter {
    pub fn new() -> Self {
        Self {
            variables: HashMap::new(),
        }
    }

    pub fn execute(&mut self, function: &IRFunction) {
        for instr in &function.body {
            self.execute_instr(instr);
        }
    }

    fn execute_instr(&mut self, instr: &IRInstr) {
        match instr {
            IRInstr::Assign { target, value } => {
                let val = self.resolve_value(value);
                self.variables.insert(target.clone(), val);
            }

            IRInstr::Binary {
                target,
                op,
                lhs,
                rhs,
            } => {
                let left = self.resolve_value(lhs);
                let right = self.resolve_value(rhs);

                let result = match (left, right) {
                    (IRValue::Int(l), IRValue::Int(r)) => match op {
                        BinOp::Add => IRValue::Int(l + r),
                        BinOp::Sub => IRValue::Int(l - r),
                        BinOp::Mul => IRValue::Int(l * r),
                        BinOp::Div => IRValue::Int(l / r),
                    },
                    _ => panic!("Invalid operands for binary operation"),
                };

                self.variables.insert(target.clone(), result);
            }

            IRInstr::Print(value) => {
                let val = self.resolve_value(value);
                match val {
                    IRValue::Int(n) => println!("{}", n),
                    IRValue::Float(f) => println!("{}", f),
                    IRValue::Bool(b) => println!("{}", b),
                    IRValue::Char(c) => println!("{}", c),
                    IRValue::String(s) => println!("{}", s),
                    IRValue::Temp(name) => println!("{}", name),
                    IRValue::Identifier(id) => println!("{}", id),
                }
            }
        }
    }

    fn resolve_value(&self, value: &IRValue) -> IRValue {
        match value {
            IRValue::Temp(name) | IRValue::Identifier(name) => self
                .variables
                .get(name)
                .cloned()
                .unwrap_or_else(|| panic!("Undefined variable: {}", name)),
            other => other.clone(),
        }
    }
}
