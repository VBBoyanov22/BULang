mod span;
mod lexer;
mod parser;
mod sema;
mod compiler;

use lexer::lexer::lex;
use parser::parse;
use compiler::lower::LoweringContext;
use compiler::ir::ir::IRFunction;
use compiler::codegen::CodeGenerator;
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

    // Type checking phase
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
    };

    let c_code = CodeGenerator::generate_c(&ir);
    
    let c_filename = "output.c";
    fs::write(c_filename, &c_code).expect("Failed to write C code");
    
    println!("Generated {}", c_filename);
    
    let output = Command::new("gcc")
        .args(&[c_filename, "-o", "output"])
        .output()
        .expect("Failed to compile C code");
    
    if !output.status.success() {
        eprintln!("Compilation failed:");
        eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        return;
    }
    
    println!("Compiled to output");
    
    let result = Command::new("./output")
        .output()
        .expect("Failed to run compiled program");
    
    print!("{}", String::from_utf8_lossy(&result.stdout));
}