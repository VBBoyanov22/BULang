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
