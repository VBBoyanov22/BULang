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
