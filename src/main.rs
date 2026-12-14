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
