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