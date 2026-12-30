use super::LexerError;
use super::lexer::Lexer;
use super::token::TokenType::{self, *};

fn lex(source: &str) -> Vec<TokenType> {
    Lexer::new(source)
        .map(|tok| tok.expect("lexing failed").t)
        .collect()
}

fn lex_error(source: &str) -> LexerError {
    Lexer::new(source)
        .find_map(Result::err)
        .expect("expected a lexer error")
}

#[test]
fn single_character_tokens() {
    assert_eq!(
        lex("+ - * / < > = { } [ ] ( ) , . : ;"),
        [
            Plus, Minus, Mult, Div, LessThan, GreaterThan, Equals, OpenBrace, CloseBrace,
            OpenBrack, CloseBrack, OpenParen, CloseParen, Comma, Dot, Colon, Semicolon,
        ]
    );
}

#[test]
fn two_character_operators() {
    assert_eq!(
        lex("+= -= *= /= <= >= ->"),
        [
            PlusAssign, MinusAssign, MultAssign, DivAssign, LessThanEq, GreaterThanEq, Arrow,
        ]
    );
}

#[test]
fn two_character_operators_are_kept_whole_in_line_str() {
    let source = "a->b <= c >= d += e -= f *= g /= h";
    let last = Lexer::new(source).last().unwrap().unwrap();
    assert_eq!(last.line_str, source);
}

#[test]
fn keywords_and_identifiers() {
    assert_eq!(
        lex("let fn return struct for if else while"),
        [Let, Fn, Return, Struct, For, If, Else, While]
    );
    assert_eq!(
        lex("_a a_1 format"),
        [Ident("_a".into()), Ident("a_1".into()), Ident("format".into())]
    );
}

#[test]
fn number_literals() {
    assert_eq!(
        lex("24 1.5 a.b"),
        [
            IntLiteral("24".into()),
            FloatLiteral("1.5".into()),
            Ident("a".into()),
            Dot,
            Ident("b".into()),
        ]
    );
}

#[test]
fn invalid_numbers() {
    for source in ["1.", "1. ", "1..2", "1.a", "1.2.3", "12ab", "1_000", "12²"] {
        lex_error(source);
    }
}

#[test]
fn string_literals_and_escapes() {
    assert_eq!(lex(r#""""#), [StringLiteral(String::new())]);
    assert_eq!(
        lex(r#""a\t\n\r\\\"b""#),
        [StringLiteral("a\t\n\r\\\"b".into())]
    );
}

#[test]
fn invalid_strings() {
    for source in ["\"", "\"abc", "\"abc\nx\"", r#""\q""#, "\"\\"] {
        lex_error(source);
    }
}

#[test]
fn comments_are_skipped() {
    assert_eq!(
        lex("a // @ \"ignored\nb // at end of file"),
        [Ident("a".into()), Ident("b".into())]
    );
}

#[test]
fn unexpected_characters_are_errors() {
    for source in ["!x", "@5", "@(y)", "a % b", "a && b", "é = 1", "²"] {
        lex_error(source);
    }
}

#[test]
fn lexing_stops_after_an_error() {
    let mut lexer = Lexer::new("@ a");
    assert!(lexer.next().unwrap().is_err());
    assert!(lexer.next().is_none());
}

#[test]
fn lines_and_columns_start_at_one() {
    let token = Lexer::new("a\n  b").nth(1).unwrap().unwrap();
    assert_eq!((token.line, token.line_len), (2, 3));

    let error = lex_error("a\n  @");
    assert_eq!((error.line, error.line_len), (2, 3));
}
