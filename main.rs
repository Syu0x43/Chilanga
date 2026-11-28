mod ast;
mod lexer;

use ast::ASTNode;
use lexer::Lexer;
use std::{env, fs};

fn main() -> std::io::Result<()> {
    /*    let args: Vec<String> = env::args().collect();

       println!("Args: {}, {}, len: {}", args[0], args[1], args.len());

       if args.len() > 1 {
           println!("Path: {}", args[3]);
       }
    */
    let source = fs::read_to_string("sampleCode.c")?;

    for token in Lexer::new().tokenize(&source) {
        println!(
            "{:>3}:{:<3} {:<12} {:?}",
            token.line, token.column, token.lexeme, token.token_type
        );
    }

    Ok(())
}
