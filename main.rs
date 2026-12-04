#![allow(non_snake_case)]

mod CodeGen;
mod ast;
mod lexer;
mod parser;

use ast::Program;
use lexer::Lexer;
use parser::Parser;
use std::fs;
use std::process::{self, Command};

pub fn createAst(source: &str) -> Result<Program, String> {
    let tokens = Lexer::new().tokenize(source);
    let parser = Parser::new(tokens);
    parser.parseProgram()
}

pub fn printAst(program: &Program) {
    println!("-- AST --");
    println!("{:#?}", program);
}

fn compileAndLink(asmPath: &str, outputPath: &str) -> Result<(), String> {
    let status = Command::new("gcc")
        .args([asmPath, "-o", outputPath])
        .status()
        .map_err(|e| format!("No se pudo ejecutar gcc: {}", e))?;

    if !status.success() {
        return Err(format!(
            "El enlazador falló con código de salida: {:?}",
            status.code()
        ));
    }

    Ok(())
}

fn main() {
    let inputPath = "sampleCode.c";
    let asmPath = "output.s";
    let binPath = "output";

    let source = match fs::read_to_string(inputPath) {
        Ok(src) => src,
        Err(err) => {
            eprintln!("Error while reading `{}`: {}", inputPath, err);
            process::exit(1);
        }
    };

    // Lexing & parsing
    let ast = match createAst(&source) {
        Ok(program) => {
            printAst(&program);
            program
        }
        Err(err) => {
            eprintln!("Compiler Error(Parser): {}", err);
            process::exit(1);
        }
    };

    // asm code generation
    if let Err(err) = CodeGen::writeToFile(&ast, asmPath) {
        eprintln!("Compiler error (Asm generation): {}", err);
        process::exit(1);
    }
    println!("Asm succesfuly generated as `{}`", asmPath);

    //calling linker
    if let Err(err) = compileAndLink(asmPath, binPath) {
        eprintln!("Error while linking : {}", err);
        process::exit(1);
    }
    println!("Binary compiled at `./{}`", binPath);
}
