pub mod ast;
pub mod parser;

use parser::Parser;
use crate::lexer::lexer::Token;
use ast::Stmt;

pub fn parse(tokens: Vec<Token>) -> Vec<Stmt> {
    let mut parser = Parser::new(tokens);
    parser.parse()
}