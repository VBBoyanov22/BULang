# CODE dump of the project

This file contains the full contents of each source and project file in the workspace.

---

## src/compiler/lower.rs

```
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
```

---

## src/compiler/typechecker.rs

```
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
```

---

## src/compiler/codegen.rs

```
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
                        format!("    printf("%lld\\n", {});\n", val)
                    }
                    IRValue::Float(_) => {
                        let val = Self::generate_value(value);
                        format!("    printf("%f\\n", {});\n", val)
                    }
                    IRValue::String(_) => {
                        let val = Self::generate_value(value);
                        format!("    printf("%s\\n", {});\n", val)
                    }
                    IRValue::Bool(_) => {
                        let val = Self::generate_value(value);
                        format!("    printf("%d\\n", {});\n", val)
                    }
                    IRValue::Char(_) => {
                        let val = Self::generate_value(value);
                        format!("    printf("%c\\n", {});\n", val)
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
```

---

## src/compiler/interp.rs

```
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
```

---

## src/compiler/mod.rs

```
pub mod ir;
pub mod lower;
pub mod interp;
pub mod codegen;
pub mod asmgen;
pub mod typechecker;
```

---

## src/compiler/asmgen.rs

```
use crate::compiler::ir::ir::*;
use std::collections::HashMap;

pub struct AssemblyGenerator {
    var_stack_offsets: HashMap<String, i32>,
    var_types: HashMap<String, crate::compiler::ir::ir::IRType>,
    string_literals: HashMap<String, String>,
    string_counter: usize,
}

impl AssemblyGenerator {
    pub fn new(var_types: HashMap<String, crate::compiler::ir::ir::IRType>) -> Self {
        Self {
            var_stack_offsets: HashMap::new(),
            var_types,
            string_literals: HashMap::new(),
            string_counter: 0,
        }
    }

    fn get_string_label(&mut self, s: &str) -> String {
        if let Some(label) = self.string_literals.get(s) {
            label.clone()
        } else {
            let label = format!("L_str_{}", self.string_counter);
            self.string_counter += 1;
            self.string_literals.insert(s.to_string(), label.clone());
            label
        }
    }

    pub fn generate(&mut self, function: &IRFunction) -> String {
        let mut asm = String::new();

        asm.push_str(".globl _main\n");
        asm.push_str(".section __TEXT,__text,regular,pure_instructions\n");
        asm.push_str("_main:\n");
        asm.push_str("    stp fp, lr, [sp, #-16]!\n");
        asm.push_str("    mov fp, sp\n");

        let stack_size = self.calculate_stack_size(&function.body);
        let aligned_size = ((stack_size + 15) / 16) * 16;
        if aligned_size > 0 {
            asm.push_str(&format!("    sub sp, sp, #{}\n", aligned_size));
        }

        for instr in &function.body {
            asm.push_str(&self.generate_instr(instr));
        }

        if aligned_size > 0 {
            asm.push_str(&format!("    add sp, sp, #{}\n", aligned_size));
        }
        asm.push_str("    mov w0, #0\n");
        asm.push_str("    ldp fp, lr, [sp], #16\n");
        asm.push_str("    ret\n");

        asm
    }

    fn calculate_stack_size(&mut self, instrs: &[IRInstr]) -> i32 {
        let mut offset = 8;
        for instr in instrs {
            match instr {
                IRInstr::Assign { target, .. } => {
                    if !self.var_stack_offsets.contains_key(target) {
                        self.var_stack_offsets.insert(target.clone(), offset);
                        offset += 8;
                    }
                }
                IRInstr::Binary { target, .. } => {
                    if !self.var_stack_offsets.contains_key(target) {
                        self.var_stack_offsets.insert(target.clone(), offset);
                        offset += 8;
                    }
                }
                _ => {}
            }
        }
        offset
    }

    fn generate_instr(&mut self, instr: &IRInstr) -> String {
        match instr {
            IRInstr::Assign { target, value } => {
                let mut code = String::new();
                match value {
                    IRValue::Int(n) => {
                        code.push_str(&format!("    mov x8, #{}\n", n));
                        let offset = self.var_stack_offsets[target];
                        code.push_str(&format!("    str x8, [fp, #-{}]\n", offset));
                    }
                    IRValue::Float(f) => {
                        self.string_counter += 1;
                        code.push_str(&format!("    mov x8, #{}\n", (*f as i64)));
                        let offset = self.var_stack_offsets[target];
                        code.push_str(&format!("    str x8, [fp, #-{}]\n", offset));
                    }
                    IRValue::String(s) => {
                        let label = self.get_string_label(s);
                        code.push_str(&format!("    adrp x8, {}@PAGE\n", label));
                        code.push_str(&format!("    add x8, x8, {}@PAGEOFF\n", label));
                        let offset = self.var_stack_offsets[target];
                        code.push_str(&format!("    str x8, [fp, #-{}]\n", offset));
                    }
                    IRValue::Char(c) => {
                        code.push_str(&format!("    mov w8, #{}\n", *c as u8));
                        let offset = self.var_stack_offsets[target];
                        code.push_str(&format!("    str w8, [fp, #-{}]\n", offset));
                    }
                    IRValue::Bool(b) => {
                        let val = if *b { 1 } else { 0 };
                        code.push_str(&format!("    mov w8, #{}\n", val));
                        let offset = self.var_stack_offsets[target];
                        code.push_str(&format!("    str w8, [fp, #-{}]\n", offset));
                    }
                    IRValue::Temp(name) => {
                        let src_offset = self.var_stack_offsets[name];
                        code.push_str(&format!("    ldr x8, [fp, #-{}]\n", src_offset));
                        let dst_offset = self.var_stack_offsets[target];
                        code.push_str(&format!("    str x8, [fp, #-{}]\n", dst_offset));
                    }
                    IRValue::Identifier(name) => {
                        let src_offset = self.var_stack_offsets[name];
                        code.push_str(&format!("    ldr x8, [fp, #-{}]\n", src_offset));
                        let dst_offset = self.var_stack_offsets[target];
                        code.push_str(&format!("    str x8, [fp, #-{}]\n", dst_offset));
                    }
                }
                code
            }

            IRInstr::Binary {
                target,
                op,
                lhs,
                rhs,
            } => {
                let mut code = String::new();
                match lhs {
                    IRValue::Int(n) => {
                        code.push_str(&format!("    mov x8, #{}\n", n));
                    }
                    IRValue::Temp(name) => {
                        let offset = self.var_stack_offsets[name];
                        code.push_str(&format!("    ldr x8, [fp, #-{}]\n", offset));
                    }
                    IRValue::Identifier(name) => {
                        let offset = self.var_stack_offsets[name];
                        code.push_str(&format!("    ldr x8, [fp, #-{}]\n", offset));
                    }
                    _ => {}
                }

                match rhs {
                    IRValue::Int(n) => {
                        code.push_str(&format!("    mov x9, #{}\n", n));
                    }
                    IRValue::Temp(name) => {
                        let offset = self.var_stack_offsets[name];
                        code.push_str(&format!("    ldr x9, [fp, #-{}]\n", offset));
                    }
                    IRValue::Identifier(name) => {
                        let offset = self.var_stack_offsets[name];
                        code.push_str(&format!("    ldr x9, [fp, #-{}]\n", offset));
                    }
                    _ => {}
                }

                match op {
                    BinOp::Add => code.push_str("    add x8, x8, x9\n"),
                    BinOp::Sub => code.push_str("    sub x8, x8, x9\n"),
                    BinOp::Mul => code.push_str("    mul x8, x8, x9\n"),
                    BinOp::Div => code.push_str("    sdiv x8, x8, x9\n"),
                }

                let offset = self.var_stack_offsets[target];
                code.push_str(&format!("    str x8, [fp, #-{}]\n", offset));
                code
            }

            IRInstr::Print(value) => {
                let mut code = String::new();
                match value {
                    IRValue::Char(_) => {
                        code.push_str("    sub sp, sp, #16\n");
                        match value {
                            IRValue::Char(c) => {
                                code.push_str(&format!("    mov w8, #{}\n", *c as u8));
                                code.push_str("    str w8, [sp]\n");
                            }
                            IRValue::Temp(name) => {
                                let offset = self.var_stack_offsets[name];
                                code.push_str(&format!("    ldr w8, [fp, #-{}]\n", offset));
                                code.push_str("    str w8, [sp]\n");
                            }
                            _ => {}
                        }
                        code.push_str("    adrp x0, L_fmt_char@PAGE\n");
                        code.push_str("    add x0, x0, L_fmt_char@PAGEOFF\n");
                        code.push_str("    bl _printf\n");
                        code.push_str("    add sp, sp, #16\n");
                    }
                    IRValue::Temp(name) => {
                        let offset = self.var_stack_offsets[name];
                        if let Some(ir_type) = self.var_types.get(name) {
                            match ir_type {
                                crate::compiler::ir::ir::IRType::Char => {
                                    code.push_str("    sub sp, sp, #16\n");
                                    code.push_str(&format!("    ldr w8, [fp, #-{}]\n", offset));
                                    code.push_str("    str w8, [sp]\n");
                                    code.push_str("    adrp x0, L_fmt_char@PAGE\n");
                                    code.push_str("    add x0, x0, L_fmt_char@PAGEOFF\n");
                                    code.push_str("    bl _printf\n");
                                    code.push_str("    add sp, sp, #16\n");
                                }
                                crate::compiler::ir::ir::IRType::String => {
                                    code.push_str("    sub sp, sp, #16\n");
                                    code.push_str(&format!("    ldr x8, [fp, #-{}]\n", offset));
                                    code.push_str("    str x8, [sp]\n");
                                    code.push_str("    adrp x0, L_fmt_str@PAGE\n");
                                    code.push_str("    add x0, x0, L_fmt_str@PAGEOFF\n");
                                    code.push_str("    bl _printf\n");
                                    code.push_str("    add sp, sp, #16\n");
                                }
                                _ => {
                                    code.push_str("    sub sp, sp, #16\n");
                                    code.push_str(&format!("    ldr x8, [fp, #-{}]\n", offset));
                                    code.push_str("    str x8, [sp]\n");
                                    code.push_str("    adrp x0, L_fmt_int@PAGE\n");
                                    code.push_str("    add x0, x0, L_fmt_int@PAGEOFF\n");
                                    code.push_str("    bl _printf\n");
                                    code.push_str("    add sp, sp, #16\n");
                                }
                            }
                        } else {
                            // Default to int
                            code.push_str("    sub sp, sp, #16\n");
                            code.push_str(&format!("    ldr x8, [fp, #-{}]\n", offset));
                            code.push_str("    str x8, [sp]\n");
                            code.push_str("    adrp x0, L_fmt_int@PAGE\n");
                            code.push_str("    add x0, x0, L_fmt_int@PAGEOFF\n");
                            code.push_str("    bl _printf\n");
                            code.push_str("    add sp, sp, #16\n");
                        }
                    }
                    IRValue::Identifier(name) => {
                        let offset = self.var_stack_offsets[name];
                        if let Some(ir_type) = self.var_types.get(name) {
                            match ir_type {
                                crate::compiler::ir::ir::IRType::Char => {
                                    code.push_str("    sub sp, sp, #16\n");
                                    code.push_str(&format!("    ldr w8, [fp, #-{}]\n", offset));
                                    code.push_str("    str w8, [sp]\n");
                                    code.push_str("    adrp x0, L_fmt_char@PAGE\n");
                                    code.push_str("    add x0, x0, L_fmt_char@PAGEOFF\n");
                                    code.push_str("    bl _printf\n");
                                    code.push_str("    add sp, sp, #16\n");
                                }
                                crate::compiler::ir::ir::IRType::String => {
                                    code.push_str("    sub sp, sp, #16\n");
                                    code.push_str(&format!("    ldr x8, [fp, #-{}]\n", offset));
                                    code.push_str("    str x8, [sp]\n");
                                    code.push_str("    adrp x0, L_fmt_str@PAGE\n");
                                    code.push_str("    add x0, x0, L_fmt_str@PAGEOFF\n");
                                    code.push_str("    bl _printf\n");
                                    code.push_str("    add sp, sp, #16\n");
                                }
                                _ => {
                                    code.push_str("    sub sp, sp, #16\n");
                                    code.push_str(&format!("    ldr x8, [fp, #-{}]\n", offset));
                                    code.push_str("    str x8, [sp]\n");
                                    code.push_str("    adrp x0, L_fmt_int@PAGE\n");
                                    code.push_str("    add x0, x0, L_fmt_int@PAGEOFF\n");
                                    code.push_str("    bl _printf\n");
                                    code.push_str("    add sp, sp, #16\n");
                                }
                            }
                        }
                    }
                    _ => {
                        code.push_str("    sub sp, sp, #16\n");
                        if let IRValue::Int(n) = value {
                            code.push_str(&format!("    mov x8, #{}\n", n));
                            code.push_str("    str x8, [sp]\n");
                        }
                        code.push_str("    adrp x0, L_fmt_int@PAGE\n");
                        code.push_str("    add x0, x0, L_fmt_int@PAGEOFF\n");
                        code.push_str("    bl _printf\n");
                        code.push_str("    add sp, sp, #16\n");
                    }
                }
                code
            }
        }
    }
}

pub fn generate_full_assembly(function: &IRFunction) -> String {
    let mut gen = AssemblyGenerator::new(function.var_types.clone());
    let code = gen.generate(function);
    let string_literals = gen.string_literals.clone();


    
    let mut full = String::new();
    full.push_str(".section __TEXT,__cstring,cstring_literals\n");
    full.push_str("L_fmt_int:\n");
    full.push_str("    .string \"%ld\\n\"\n");
    full.push_str("L_fmt_char:\n");
    full.push_str("    .string \"%c\\n\"\n");
    full.push_str("L_fmt_str:\n");
    full.push_str("    .string \"%s\\n\"\n");
    for (s, label) in &string_literals {
        full.push_str(&format!("{}:\n", label));
        let escaped = s
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t");
        full.push_str(&format!("    .string \"{}\"\n", escaped));
    }
    full.push('\n');
    full.push_str(".section __TEXT,__text,regular,pure_instructions\n");
    full.push_str(&code);

    full
}
```

---

## src/compiler/ir/mod.rs

```
#[allow(clippy::module_inception)]
pub mod ir;
```

---

## src/compiler/ir/ir.rs

```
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
```

---

## src/main.rs

```
mod span;
mod lexer;
mod parser;
mod sema;
mod compiler;

use lexer::lexer::lex;
use parser::parse;
use compiler::lower::LoweringContext;
use compiler::ir::ir::IRFunction;
use compiler::asmgen::generate_full_assembly;
use compiler::typechecker::TypeChecker;
use std::io::{self, Read};
use std::fs;
use std::env;
use std::process::Command;

fn main() {
    let source = if let Some(filename) = env::args().nth(1) {
        fs::read_to_string(&filename).expect("Failed to read file")
    } else {
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer).expect("Failed to read from stdin");
        buffer
    };

    let tokens = lex(&source);
    let ast = parse(tokens);

    let mut type_checker = TypeChecker::new();
    if let Err(err) = type_checker.check(&ast) {
        eprintln!("Type error: {}", err);
        return;
    }

    let mut ctx = LoweringContext::new();
    let mut body = Vec::new();

    for stmt in ast {
        ctx.lower_stmt(&stmt, &mut body);
    }

    let ir = IRFunction {
        name: "main".to_string(),
        body,
        var_types: ctx.var_types(),
    };

    let asm_code = generate_full_assembly(&ir);
    
    let build_dir = "build";
    fs::create_dir_all(build_dir).expect("Failed to create build directory");

    let asm_filename = format!("{}/output.s", build_dir);
    fs::write(&asm_filename, &asm_code).expect("Failed to write assembly code");
    
    println!("Generated {}", asm_filename);

    let output_path = format!("{}/output", build_dir);
    let output = Command::new("gcc")
        .args([asm_filename.as_str(), "-o", output_path.as_str()])
        .output()
        .expect("Failed to assemble code");
    
    if !output.status.success() {
        eprintln!("Assembly failed:");
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        return;
    }
    
    println!("Assembled to {} (native executable)", output_path);
    
    let result = Command::new(&output_path)
        .output()
        .expect("Failed to run compiled program");
    
    print!("{}", String::from_utf8_lossy(&result.stdout));
}
```

---

## src/span.rs

```
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

impl Span {
    #[allow(dead_code)]
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}
```

---

## src/parser/parser.rs

```
use crate::lexer::lexer::Token;
use crate::lexer::token::TokenKind;
use crate::parser::ast::*;

#[allow(dead_code)]
pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

#[allow(dead_code)]
impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn next(&mut self) -> Option<&Token> {
        let tok = self.tokens.get(self.pos);
        self.pos += 1;
        tok
    }

    fn expect(&mut self, kind: TokenKind) -> Token {
        let tok = self.next().expect("Unexpected end of input");
        if tok.kind != kind {
            panic!("Expected {:?}, found {:?}", kind, tok.kind);
        }
        tok.clone()
    }

    pub fn parse(&mut self) -> Vec<Stmt> {
        let mut stmts = Vec::new();
        while self.peek().is_some() {
            stmts.push(self.parse_stmt());
        }
        stmts
    }

    fn parse_stmt(&mut self) -> Stmt {
        match self.peek().unwrap().kind {
            TokenKind::Cqlo
            | TokenKind::Bulevo
            | TokenKind::Niz
            | TokenKind::Drobno
            | TokenKind::Simvol
            | TokenKind::Temp => self.parse_var_decl(),
            TokenKind::Identifier => self.parse_assign_or_expr(),
            TokenKind::Ako => self.parse_if(),
            TokenKind::Dokato => self.parse_while(),
            TokenKind::Izvezhdane => self.parse_print(),
            _ => panic!("Unexpected token: {:?}", self.peek().unwrap().kind),
        }
    }

    fn parse_var_decl(&mut self) -> Stmt {
        let typ = self.parse_type();

        let name = match self.next().unwrap().kind {
            TokenKind::Identifier => self.tokens[self.pos - 1].text().to_string(),
            _ => panic!("Expected identifier"),
        };

        self.expect(TokenKind::Equal);
        let value = self.parse_expr();
        self.expect(TokenKind::Semicolon);

        Stmt::VarDecl { name, typ, value }
    }

    fn parse_type(&mut self) -> Type {
        match &self.next().unwrap().kind {
            TokenKind::Cqlo => Type::Cqlo,
            TokenKind::Bulevo => Type::Bulevo,
            TokenKind::Niz => Type::Niz,
            TokenKind::Drobno => Type::Drobno,
            TokenKind::Simvol => Type::Simvol,
            TokenKind::Temp => {
                self.expect(TokenKind::Less);
                let inner = self.parse_type();
                self.expect(TokenKind::Greater);
                Type::Vremenno(Box::new(inner))
            }
            other => panic!("Expected type, found {:?}", other),
        }
    }

    fn parse_assign_or_expr(&mut self) -> Stmt {
        let name = match self.next().unwrap().kind {
            TokenKind::Identifier => self.tokens[self.pos - 1].text().to_string(),
            _ => unreachable!(),
        };

        if let Some(Token { kind: TokenKind::Equal, .. }) = self.peek() {
            self.next();
            let value = self.parse_expr();
            self.expect(TokenKind::Semicolon);
            Stmt::Assign { name, value }
        } else {
            let expr = self.parse_expr();
            self.expect(TokenKind::Semicolon);
            Stmt::ExprStmt(expr)
        }
    }

    fn parse_if(&mut self) -> Stmt {
        self.next();
        let cond = self.parse_expr();
        self.expect(TokenKind::LBrace);
        let mut body = Vec::new();
        while self.peek().unwrap().kind != TokenKind::RBrace {
            body.push(self.parse_stmt());
        }
        self.next();
        let else_body = if let Some(Token { kind: TokenKind::Inache, .. }) = self.peek() {
            self.next();
            self.expect(TokenKind::LBrace);
            let mut else_stmts = Vec::new();
            while self.peek().unwrap().kind != TokenKind::RBrace {
                else_stmts.push(self.parse_stmt());
            }
            self.next();
            Some(else_stmts)
        } else {
            None
        };
        Stmt::If { cond, body, else_body }
    }

    fn parse_while(&mut self) -> Stmt {
        self.next();
        let cond = self.parse_expr();
        self.expect(TokenKind::LBrace);
        let mut body = Vec::new();
        while self.peek().unwrap().kind != TokenKind::RBrace {
            body.push(self.parse_stmt());
        }
        self.next();
        Stmt::While { cond, body }
    }

    fn parse_print(&mut self) -> Stmt {
        self.next();
        let expr = self.parse_expr();
        self.expect(TokenKind::Semicolon);
        Stmt::Print(expr)
    }

    fn parse_expr(&mut self) -> Expr {
        match self.next().unwrap().kind {
            TokenKind::IntLiteral => {
                let val = self.tokens[self.pos - 1].text().parse::<i64>().unwrap();
                Expr::IntLiteral(val)
            }
            TokenKind::FloatLiteral => {
                let val = self.tokens[self.pos - 1].text().parse::<f64>().unwrap();
                Expr::FloatLiteral(val)
            }
            TokenKind::CharLiteral => {
                let text = self.tokens[self.pos - 1].text().to_string();
                // Remove surrounding quotes: 'a' -> a
                let ch = text.chars().nth(1).unwrap_or(' ');
                Expr::CharLiteral(ch)
            }
            TokenKind::StringLiteral => {
                let text = self.tokens[self.pos - 1].text().to_string();
                // Remove surrounding quotes and unescape
                let unquoted = text[1..text.len() - 1].to_string();
                Expr::StringLiteral(unquoted)
            }
            TokenKind::True => Expr::BoolLiteral(true),
            TokenKind::False => Expr::BoolLiteral(false),
            TokenKind::Identifier => Expr::Identifier(self.tokens[self.pos - 1].text().to_string()),
            _ => panic!("Unexpected token in expression"),
        }
    }
}
```

---

## src/parser/ast.rs

```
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
```

---

## src/parser/mod.rs

```
pub mod ast;
#[allow(clippy::module_inception)]
pub mod parser;

use parser::Parser;
use crate::lexer::lexer::Token;
use ast::Stmt;

pub fn parse(tokens: Vec<Token>) -> Vec<Stmt> {
    let mut parser = Parser::new(tokens);
    parser.parse()
}
```

---

## src/sema/mod.rs

```
pub mod types;
```

---

## src/sema/types.rs

```
use crate::parser::ast::Type;

#[allow(dead_code)]
pub fn type_eq(a: &Type, b: &Type) -> bool {
    matches!(
        (a, b),
        (Type::Cqlo, Type::Cqlo)
            | (Type::Bulevo, Type::Bulevo)
            | (Type::Niz, Type::Niz)
            | (Type::Drobno, Type::Drobno)
            | (Type::Simvol, Type::Simvol)
            | (Type::Vremenno(_), Type::Vremenno(_))
    )
}
```

---

## src/lexer/lexer.rs

```
use logos::Logos;
use super::token::TokenKind;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct Span {
    pub start: usize,
    pub end: usize,
}

#[allow(dead_code)]
impl Span {
    pub fn new(start: usize, end: usize) -> Self {
        Self { start, end }
    }
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    #[allow(dead_code)]
    pub span: Span,
    #[allow(dead_code)]
    pub text: String,
}

#[allow(dead_code)]
impl Token {
    pub fn text(&self) -> &str {
        &self.text
    }
}

#[allow(dead_code)]
pub fn lex(source: &str) -> Vec<Token> {
    let mut lexer = TokenKind::lexer(source);
    let mut tokens = Vec::new();

    while let Some(result) = lexer.next() {
        let kind = result.unwrap_or_else(|_| {
            panic!("Lexer error at {:?}", lexer.span());
        });

        let span = Span::new(lexer.span().start, lexer.span().end);
        let text = &source[span.start..span.end];
        tokens.push(Token {
            kind,
            span,
            text: text.to_string(),
        });
    }

    tokens
}
```

---

## src/lexer/mod.rs

```
pub mod token;
#[allow(clippy::module_inception)]
pub mod lexer;
```

---

## src/lexer/token.rs

```
use logos::Logos;

#[derive(Logos, Debug, PartialEq, Clone)]
pub enum TokenKind {
    #[token("ако")]
    Ako,
    #[token("иначе")]
    Inache,
    #[token("докато")]
    Dokato,
    #[token("функция")]
    Funkciya,
    #[token("върни")]
    Vurni,
    #[token("извеждане")]
    Izvezhdane,

    #[token("цяло")]
    Cqlo,
    #[token("булево")]
    Bulevo,
    #[token("низ")]
    Niz,
    #[token("дробно")]
    Drobno,
    #[token("символ")]
    Simvol,
    #[token("времево")]
    Temp,

    #[regex(r"[0-9]+")]
    IntLiteral,

    #[regex(r"[0-9]+\.[0-9]+")]
    FloatLiteral,

    #[regex(r"'([^'\\]|\\.)'")]
    CharLiteral,

    #[regex(r#""([^"\\]|\\.)*""#)]
    StringLiteral,

    #[token("вярно")]
    True,
    #[token("невярно")]
    False,

    #[regex(r"[a-zA-Zа-яА-Я_][a-zA-Zа-яА-Я0-9_]*")]
    Identifier,

    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    #[token("*")]
    Star,
    #[token("/")]
    Slash,
    #[token(">")]
    Greater,
    #[token("=")]
    Equal,

    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("<")]
    Less,
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token(";")]
    Semicolon,

    #[regex(r"[ \t\n\f]+", logos::skip)]
    Whitespace,
}
```

---

## Cargo.lock

```
# This file is automatically @generated by Cargo.
# It is not intended for manual editing.
version = 4

[[package]]
name = "aho-corasick"
version = "1.1.4"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ddd31a130427c27518df266943a5308ed92d4b226cc639f5a8f1002816174301"
dependencies = [
 "memchr",
]

[[package]]
name = "bulang"
version = "0.1.0"
dependencies = [
 "logos",
 "thiserror",
]

[[package]]
name = "fnv"
version = "1.0.7"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "3f9eec918d3f24069decb9af1554cad7c880e2da24a9afd88aca000531ab82c1"

[[package]]
name = "logos"
version = "0.16.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "eb2c55a318a87600ea870ff8c2012148b44bf18b74fad48d0f835c38c7d07c5f"
dependencies = [
 "logos-derive",
]

[[package]]
name = "logos-codegen"
version = "0.16.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "58b3ffaa284e1350d017a57d04ada118c4583cf260c8fb01e0fe28a2e9cf8970"
dependencies = [
 "fnv",
 "proc-macro2",
 "quote",
 "regex-automata",
 "regex-syntax",
 "syn",
]

[[package]]
name = "logos-derive"
version = "0.16.1"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "52d3a9855747c17eaf4383823f135220716ab49bea5fbea7dd42cc9a92f8aa31"
dependencies = [
 "logos-codegen",
]

[[package]]
name = "memchr"
version = "2.7.6"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "f52b00d39961fc5b2736ea853c9cc86238e165017a493d1d5c8eac6bdc4cc273"

[[package]]
name = "proc-macro2"
version = "1.0.106"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "8fd00f0bb2e90d81d1044c2b32617f68fcb9fa3bb7640c23e9c748e53fb30934"
dependencies = [
 "unicode-ident",
]

[[package]]
name = "quote"
version = "1.0.44"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "21b2ebcf727b7760c461f091f9f0f539b77b8e87f2fd88131e7f1b433b3cece4"
dependencies = [
 "proc-macro2",
]

[[package]]
name = "regex-automata"
version = "0.4.14"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "6e1dd4122fc1595e8162618945476892eefca7b88c52820e74af6262213cae8f"
dependencies = [
 "aho-corasick",
 "memchr",
 "regex-syntax",
]

[[package]]
name = "regex-syntax"
version = "0.8.9"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "a96887878f22d7bad8a3b6dc5b7440e0ada9a245242924394987b21cf2210a4c"

[[package]]
name = "syn"
version = "2.0.114"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "d4d107df263a3013ef9b1879b0df87d706ff80f65a86ea879bd9c31f9b307c2a"
dependencies = [
 "proc-macro2",
 "quote",
 "unicode-ident",
]

[[package]]
name = "thiserror"
version = "2.0.18"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "4288b5bcbc7920c07a1149a35cf9590a2aa808e0bc1eafaade0b80947865fbc4"
dependencies = [
 "thiserror-impl",
]

[[package]]
name = "thiserror-impl"
version = "2.0.18"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "ebc4ee7f67670e9b64d05fa4253e753e016c6c95ff35b89b7941d6b856dec1d5"
dependencies = [
 "proc-macro2",
 "quote",
 "syn",
]

[[package]]
name = "unicode-ident"
version = "1.0.22"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "9312f7c4f6ff9069b165498234ce8be658059c6728633667c526e27dc2cf1df5"
```

---

## .gitignore

```
.github
target
.idea
.DS_Store
```

---

## README.md

```
# Bulang
```

---

## Cargo.toml

```
[package]
name = "bulang"
version = "0.1.0"
edition = "2021"

[dependencies]
logos = "0.16.1"
thiserror = "2.0.18"
```

---

## tests/test_int.bg

```
цяло х = 5;

извеждане х;
w
```

---

## tests/test_temp.bg

```
времево<цяло> т = 1;
времево<низ> име = "Bulang";
времево<символ> буква = 'B';
времево<булево> активно = вярно;

извеждане т;
извеждане име;
извеждане буква;
извеждане активно;
```

---

## tests/test_string.bg

```
низ а = "Добър ден";
извеждане а;
```

---

## tests/test_char.bg

```
символ а = 'A';

извеждане а;
```

---

## tests/test_float.bg

```
дробно а = 5.5;
извеждане а;
```
