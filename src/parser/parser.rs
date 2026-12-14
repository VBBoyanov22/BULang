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
