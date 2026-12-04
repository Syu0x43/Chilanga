#![allow(non_snake_case)]

mod ast;
mod lexer;
mod parser;

use ast::Program;
use lexer::Lexer;
use parser::Parser;
use std::fs;

pub fn createAst(source: &str) -> Result<Program, String> {
    let tokens = Lexer::new().tokenize(source);
    let parser = Parser::new(tokens);
    parser.parseProgram()
}

pub fn printAst(program: &Program) {
    println!("-- AST --");
    println!("{:#?}", program);
}

fn main() -> std::io::Result<()> {
    let source = fs::read_to_string("sampleCode.c")?;

    match createAst(&source) {
        Ok(ast) => printAst(&ast),
        Err(err) => eprintln!("Compilation error: {}", err),
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn testAst() {
        let source = fs::read_to_string("sampleCode.c").expect("Unable to read sampleCode.c");

        let result = createAst(&source);
        assert!(result.is_ok(), "AST generation failed: {:?}", result.err());

        let ast = result.unwrap();
        printAst(&ast);
    }
}
