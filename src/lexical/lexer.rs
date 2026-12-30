use crate::lexical::LexerError;
use crate::lexical::token::*;

use std::iter::Iterator;

pub struct Lexer {
    line: i32,
    // Index in source where the current line begins
    line_start: usize,
    // Column (starting at 1) where the current token starts
    tok_start: i32,
    line_str: String,
    tok: String,
    source: Vec<char>,
    it: usize,
    next: Option<char>,
    have_errored: bool,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self {
            line: 1,
            line_start: 0,
            tok_start: 0,
            line_str: String::new(),
            tok: String::new(),
            source: source.chars().collect(),
            it: 0,
            next: None,
            have_errored: false,
        }
    }

    fn throw_error(&mut self, message: &str) -> Result<Token, LexerError> {
        self.have_errored = true;
        Err(LexerError {
            message: String::from(message),
            line: self.line,
            line_len: self.tok_start,
            line_str: self.line_str.clone(),
        })
    }

    fn return_tok_with_val(&mut self, t: TokenType) -> Option<Result<Token, LexerError>> {
        self.it += 1;
        Some(Ok(Token {
            t,
            line: self.line,
            line_len: self.tok_start,
            line_str: self.line_str.clone(),
        }))
    }

    // For two-character operators, also records the second character
    fn return_two_char_tok(&mut self, t: TokenType) -> Option<Result<Token, LexerError>> {
        self.it += 1;
        self.line_str.push(self.source[self.it]);
        self.return_tok_with_val(t)
    }

    // Pushes current char to tok and line_str
    fn advance_str(&mut self) {
        self.tok.push(self.source[self.it]);
        self.line_str.push(self.source[self.it]);
    }

    fn whitespace_check(&mut self) -> bool {
        if self.source[self.it] == '\n' {
            self.line_start = self.it + 1;
            self.line += 1;
            self.tok.clear();
            self.line_str.clear();

            return true;
        }
        if self.source[self.it].is_whitespace() {
            self.tok.clear();

            return true;
        }

        false
    }

    fn string_literal(&mut self) -> Result<Token, LexerError> {
        // Quote at EOF check
        if self.next == None {
            return self.throw_error("Unexpected EOF, missing ending quote on string literal");
        }
        // newline during string
        let next = self.next.unwrap();
        if next == '\n' {
            return self.throw_error("Missing ending quote on string literal");
        }

        // Prepair to read string literal
        self.it += 1;
        self.tok.clear();

        while self.it < self.source.len() {
            let current = self.source[self.it];
            self.next = self.source.get(self.it + 1).copied();

            if current == '\\' {
                self.line_str.push(current);

                match self.next {
                    Some('\\') => self.tok.push('\\'),
                    Some('r') => self.tok.push('\r'),
                    Some('n') => self.tok.push('\n'),
                    Some('t') => self.tok.push('\t'),
                    Some('"') => self.tok.push('"'),
                    Some(v) => {
                        self.line_str.push(v);
                        return self.throw_error("Invalid escape sequence");
                    }
                    None => {
                        return self.throw_error(
                            "Unexpected EOF, missing ending quote on string literal and invalid escape sequence",
                        );
                    }
                }

                self.line_str.push(self.next.unwrap());
                self.it += 2;
            } else if current == '"' {
                let val = self.tok.clone();
                self.tok.clear();
                self.it += 1;
                self.line_str.push(current);

                return Ok(Token {
                    t: TokenType::StringLiteral(val),
                    line: self.line,
                    line_len: self.tok_start,
                    line_str: self.line_str.clone(),
                });
            } else if current == '\n' {
                self.line_str.push(current);
                self.it += 1;

                return self
                    .throw_error("Missing ending quote, cannot do multi-line string literal");
            } else {
                self.advance_str();
                self.it += 1;
            }
        }

        self.throw_error("Missing ending quote on string literal")
    }

    fn number_literal(&mut self) -> Result<Token, LexerError> {
        // The first char was already pushed by `next`
        self.it += 1;
        let mut is_float = false;

        while self.it < self.source.len() {
            let cur = self.source[self.it];

            if cur == '.' {
                if is_float {
                    self.line_str.push(cur);
                    return self.throw_error("Not a valid float, more than 1 decimal");
                }
                is_float = true;
                if !self.source.get(self.it + 1).is_some_and(char::is_ascii_digit) {
                    self.line_str.push(cur);
                    return self.throw_error("Not a valid float, expected a digit after the decimal");
                }
            } else if cur == '_' || cur.is_alphabetic() {
                self.line_str.push(cur);
                return self.throw_error("Invalid number, cannot contain letters");
            } else if !cur.is_ascii_digit() {
                break;
            }

            self.tok.push(cur);
            self.line_str.push(cur);
            self.it += 1;
        }

        Ok(Token {
            t: if is_float {
                TokenType::FloatLiteral(self.tok.clone())
            } else {
                TokenType::IntLiteral(self.tok.clone())
            },
            line: self.line,
            line_len: self.tok_start,
            line_str: self.line_str.clone(),
        })
    }

    fn identifier(&mut self) -> Option<Result<Token, LexerError>> {
        // The first char was already pushed by `next`
        self.it += 1;

        while self.it < self.source.len() {
            let cur = self.source[self.it];

            if !(cur.is_ascii_alphanumeric() || cur == '_') {
                break;
            }

            self.tok.push(cur);
            self.line_str.push(cur);
            self.it += 1;
        }

        let t = match self.tok.as_str() {
            "let" => TokenType::Let,
            "fn" => TokenType::Fn,
            "return" => TokenType::Return,
            "struct" => TokenType::Struct,
            "for" => TokenType::For,
            "if" => TokenType::If,
            "else" => TokenType::Else,
            "while" => TokenType::While,
            _ => TokenType::Ident(self.tok.clone()),
        };

        Some(Ok(Token {
            t,
            line: self.line,
            line_len: self.tok_start,
            line_str: self.line_str.clone(),
        }))
    }
}

impl Iterator for Lexer {
    type Item = Result<Token, LexerError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.have_errored {
            return None;
        }

        // So we don't have to rely on other functions clearing
        self.tok.clear();

        while self.it < self.source.len() {
            // Next char
            self.next = self.source.get(self.it + 1).copied();
            // Current working char and push to current token str and line_str
            self.tok.push(self.source[self.it]);
            self.line_str.push(self.source[self.it]);

            // Whitespace check
            if self.whitespace_check() {
                self.it += 1;
                continue;
            }
            self.tok_start = (self.it - self.line_start) as i32 + 1;

            // String literal check
            if self.source[self.it] == '"' {
                return Some(self.string_literal());
            }
            // Number literal check handles both int and float types
            if self.source[self.it].is_ascii_digit() {
                return Some(self.number_literal());
            }

            match self.tok.as_str() {
                "(" => return self.return_tok_with_val(TokenType::OpenParen),
                ")" => return self.return_tok_with_val(TokenType::CloseParen),
                "{" => return self.return_tok_with_val(TokenType::OpenBrace),
                "}" => return self.return_tok_with_val(TokenType::CloseBrace),
                "[" => return self.return_tok_with_val(TokenType::OpenBrack),
                "]" => return self.return_tok_with_val(TokenType::CloseBrack),
                "+" => {
                    if self.next == Some('=') {
                        return self.return_two_char_tok(TokenType::PlusAssign);
                    }
                    return self.return_tok_with_val(TokenType::Plus);
                }
                "-" => {
                    if self.next == Some('>') {
                        return self.return_two_char_tok(TokenType::Arrow);
                    }
                    if self.next == Some('=') {
                        return self.return_two_char_tok(TokenType::MinusAssign);
                    }
                    return self.return_tok_with_val(TokenType::Minus);
                }
                "*" => {
                    if self.next == Some('=') {
                        return self.return_two_char_tok(TokenType::MultAssign);
                    }
                    return self.return_tok_with_val(TokenType::Mult);
                }
                "/" => {
                    if self.next.is_some() && self.next.unwrap() == '/' {
                        self.it += 2;
                        while self.it < self.source.len() && self.source[self.it] != '\n' {
                            self.it += 1;
                        }
                        self.tok.clear();
                        continue;
                    } else if self.next == Some('=') {
                        return self.return_two_char_tok(TokenType::DivAssign);
                    } else {
                        return self.return_tok_with_val(TokenType::Div);
                    }
                }
                "<" => {
                    if self.next == Some('=') {
                        return self.return_two_char_tok(TokenType::LessThanEq);
                    }
                    return self.return_tok_with_val(TokenType::LessThan);
                }
                ">" => {
                    if self.next == Some('=') {
                        return self.return_two_char_tok(TokenType::GreaterThanEq);
                    }
                    return self.return_tok_with_val(TokenType::GreaterThan);
                }
                "=" => return self.return_tok_with_val(TokenType::Equals),
                "," => return self.return_tok_with_val(TokenType::Comma),
                "." => return self.return_tok_with_val(TokenType::Dot),
                ";" => return self.return_tok_with_val(TokenType::Semicolon),
                ":" => return self.return_tok_with_val(TokenType::Colon),
                _ => {}
            }

            // Identifier check
            if self.source[self.it] == '_' || self.source[self.it].is_ascii_alphabetic() {
                return self.identifier();
            }

            let message = format!("Unexpected character '{}'", self.source[self.it]);
            return Some(self.throw_error(&message));
        }

        None
    }
}
