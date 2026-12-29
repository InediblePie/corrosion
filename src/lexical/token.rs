#[derive(Clone, Debug)]
pub enum TokenType {
    StringLiteral(String),
    IntLiteral(String),
    FloatLiteral(String),
    Ident(String),
    Plus,
    Minus,
    Times,
    Div,
    LessThan,
    LessThanEq,
    GreaterThan,
    GreaterThanEq,
    Arrow,
    Equals,
    OpenBrace,
    CloseBrace,
    OpenBrack,
    CloseBrack,
    OpenParen,
    CloseParen,
    Comma,
    Dot,
    Colon,
    Semicolon,
    Let,
    Fn,
    Return,
    Struct,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub t: TokenType,
    pub line: i32,
    pub line_len: i32,
    pub line_str: String,
}
