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
