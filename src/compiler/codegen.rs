use crate::compiler::ir::ir::*;
use std::collections::HashMap;

#[allow(dead_code)]
pub struct CodeGenerator;

#[allow(dead_code)]
impl CodeGenerator {
    pub fn generate_c(function: &IRFunction) -> String {
        let mut code = String::new();

        code.push_str("#include <stdio.h>\n");
        code.push_str("#include <stdint.h>\n");
        code.push_str("#include <string.h>\n\n");

        code.push_str("int main() {\n");

        let mut var_types: HashMap<String, String> = function
            .var_types
            .iter()
            .map(|(name, ty)| (name.clone(), Self::ir_type_to_c(ty)))
            .collect();
        Self::collect_temp_var_types(&function.body, &mut var_types);

        for (var, ty) in &var_types {
            code.push_str(&format!("    {} {};\n", ty, var));
        }

        if !var_types.is_empty() {
            code.push('\n');
        }

        for instr in &function.body {
            code.push_str(&Self::generate_instr(instr, &var_types));
        }

        code.push_str("    return 0;\n");
        code.push_str("}\n");

        code
    }

    fn collect_temp_var_types(instrs: &[IRInstr], var_types: &mut HashMap<String, String>) {
        for instr in instrs {
            match instr {
                IRInstr::Binary { target, .. } => {
                    var_types
                        .entry(target.clone())
                        .or_insert_with(|| "int64_t".to_string());
                }
                IRInstr::Assign { target, value } => {
                    if !var_types.contains_key(target) {
                        let ty = Self::get_type(value);
                        var_types.insert(target.clone(), ty);
                    }
                }
                IRInstr::Print(_) => {}
            }
        }
    }

    fn ir_type_to_c(ir_type: &IRType) -> String {
        match ir_type {
            IRType::Int => "int64_t".to_string(),
            IRType::Bool => "int".to_string(),
            IRType::String => "const char*".to_string(),
            IRType::Float => "double".to_string(),
            IRType::Char => "char".to_string(),
        }
    }

    fn get_type(value: &IRValue) -> String {
        match value {
            IRValue::Int(_) => "int64_t".to_string(),
            IRValue::Bool(_) => "int".to_string(),
            IRValue::String(_) => "const char*".to_string(),
            IRValue::Float(_) => "double".to_string(),
            IRValue::Char(_) => "char".to_string(),
            IRValue::Temp(_) => "int64_t".to_string(),
            IRValue::Identifier(_) => "int64_t".to_string(),
        }
    }

    fn generate_instr(instr: &IRInstr, var_types: &HashMap<String, String>) -> String {
        match instr {
            IRInstr::Assign { target, value } => {
                let val = Self::generate_value(value);
                format!("    {} = {};\n", target, val)
            }

            IRInstr::Binary {
                target,
                op,
                lhs,
                rhs,
            } => {
                let left = Self::generate_value(lhs);
                let right = Self::generate_value(rhs);
                let op_str = match op {
                    BinOp::Add => "+",
                    BinOp::Sub => "-",
                    BinOp::Mul => "*",
                    BinOp::Div => "/",
                };
                format!("    {} = {} {} {};\n", target, left, op_str, right)
            }

            IRInstr::Print(value) => {
                match value {
                    IRValue::Int(_) => {
                        let val = Self::generate_value(value);
                        format!("    printf(\"%lld\\n\", {});\n", val)
                    }
                    IRValue::Float(_) => {
                        let val = Self::generate_value(value);
                        format!("    printf(\"%f\\n\", {});\n", val)
                    }
                    IRValue::String(_) => {
                        let val = Self::generate_value(value);
                        format!("    printf(\"%s\\n\", {});\n", val)
                    }
                    IRValue::Bool(_) => {
                        let val = Self::generate_value(value);
                        format!("    printf(\"%d\\n\", {});\n", val)
                    }
                    IRValue::Char(_) => {
                        let val = Self::generate_value(value);
                        format!("    printf(\"%c\\n\", {});\n", val)
                    }
                    IRValue::Temp(name) => {
                        let format_str = if let Some(ty) = var_types.get(name) {
                            if ty.contains("char*") {
                                "%s"
                            } else if ty.contains("double") {
                                "%f"
                            } else if ty.contains("char") && !ty.contains("*") {
                                "%c"
                            } else {
                                "%lld"
                            }
                        } else {
                            "%lld"
                        };
                        let val = Self::generate_value(value);
                        format!("    printf(\"{}\\n\", {});\n", format_str, val)
                    }
                    IRValue::Identifier(name) => {
                        let format_str = if let Some(ty) = var_types.get(name) {
                            if ty.contains("char*") {
                                "%s"
                            } else if ty.contains("double") {
                                "%f"
                            } else if ty == "char" {
                                "%c"
                            } else if ty == "int" {
                                "%d"
                            } else {
                                "%lld"
                            }
                        } else {
                            "%lld"
                        };
                        let val = Self::generate_value(value);
                        format!("    printf(\"{}\\n\", {});\n", format_str, val)
                    }
                }
            }
        }
    }

    fn generate_value(value: &IRValue) -> String {
        match value {
            IRValue::Int(n) => n.to_string(),
            IRValue::Float(f) => f.to_string(),
            IRValue::Bool(b) => if *b { "1" } else { "0" }.to_string(),
            IRValue::Char(c) => format!("'{}'", c),
            IRValue::String(s) => format!("\"{}\"", s),
            IRValue::Temp(name) => name.clone(),
            IRValue::Identifier(name) => name.clone(),
        }
    }
}
