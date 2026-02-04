mod span;
mod lexer;
mod parser;
mod sema;
mod compiler;

use lexer::lexer::lex;
use parser::parse;
use compiler::lower::LoweringContext;
use compiler::ir::ir::IRFunction;
use compiler::interp::Interpreter;
use std::io::{self, Read};
use std::fs;
use std::env;

fn main() {
    let source = if let Some(filename) = env::args().nth(1) {
        // Read from file if argument is provided
        fs::read_to_string(&filename).expect("Failed to read file")
    } else {
        // Read from stdin
        let mut buffer = String::new();
        io::stdin().read_to_string(&mut buffer).expect("Failed to read from stdin");
        buffer
    };

    // Lexing phase: convert source code to tokens
    let tokens = lex(&source);
    
    // Parsing phase: convert tokens to AST
    let ast = parse(tokens);

    // Lowering phase: convert AST to IR
    let mut ctx = LoweringContext::new();
    let mut body = Vec::new();

    for stmt in ast {
        ctx.lower_stmt(&stmt, &mut body);
    }

    let ir = IRFunction {
        name: "main".to_string(),
        body,
    };

    // Execute the IR
    let mut interpreter = Interpreter::new();
    interpreter.execute(&ir);
}