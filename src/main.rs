mod span;
mod lexer;
mod parser;
mod sema;

use lexer::lexer::lex;

fn main() {
    let source = r#"
        цяло x = 5;
    "#;

    let tokens = lex(source);

    for token in tokens {
        println!("{:?} {:?}", token.kind, token.span);
    }
}