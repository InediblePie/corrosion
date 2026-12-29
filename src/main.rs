mod lexical;

use lexical::LexerError;
use lexical::lexer::Lexer;
use lexical::token::*;

use std::fs::read_to_string;

fn main() {
    let source: String = read_to_string("examples/example.crs")
        .unwrap()
        .chars()
        .filter(|v| *v != '\r')
        .collect();

    let lexer = Lexer::new(&source);

    for tok in lexer {
        match tok {
            Ok(v) => println!("{:?}", v),
            Err(e) => println!("Error when parsing: {}", e),
        }
    }
}
