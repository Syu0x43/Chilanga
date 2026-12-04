#![allow(non_snake_case)]

use crate::ast::*;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;

const ARG_REGS: [&str; 6] = ["rdi", "rsi", "rdx", "rcx", "r8", "r9"];
const WORD_SIZE: i32 = 8;
const FRAME_ALIGNMENT: i32 = 16;

type GenResult<T> = Result<T, String>;

pub fn writeToFile(program: &Program, path: &str) -> GenResult<()> {
    let asm = generate(program)?;
    fs::write(path, asm).map_err(|e| format!("can not write `{}`: {}", path, e))
}

pub fn generate(program: &Program) -> GenResult<String> {
    CodeGen::new().program(program)
}

struct CodeGen {
    out: String,
    labelCount: usize,
    scopes: Vec<HashMap<String, i32>>,

    currOffset: i32,
    maxOffset: i32,
    depth: i32,
    currentFn: String,

    // function name -> number of parameters
    signatures: HashMap<String, usize>,
}

impl CodeGen {
    fn new() -> Self {
        CodeGen {
            out: String::new(),
            labelCount: 0,
            scopes: Vec::new(),
            currOffset: 0,
            maxOffset: 0,
            depth: 0,
            currentFn: String::new(),
            signatures: HashMap::new(),
        }
    }

    fn emit(&mut self, line: impl AsRef<str>) {
        let _ = writeln!(self.out, "    {}", line.as_ref());
    }

    fn label(&mut self, name: &str) {
        let _ = writeln!(self.out, "{}:", name);
    }

    fn comment(&mut self, text: impl AsRef<str>) {
        let _ = writeln!(self.out, "    # {}", text.as_ref());
    }

    fn newLabel(&mut self, hint: &str) -> String {
        self.labelCount += 1;
        format!(".L{}_{}", hint, self.labelCount)
    }

    fn pushRax(&mut self) {
        self.emit("push rax");
        self.depth += 1;
    }

    fn pop(&mut self, reg: &str) {
        self.emit(format!("pop {}", reg));
        self.depth -= 1;
    }

    fn lookup(&self, name: &str, line: usize) -> GenResult<i32> {
        for scope in self.scopes.iter().rev() {
            if let Some(off) = scope.get(name) {
                return Ok(*off);
            }
        }
        Err(format!("Line {}: var `{}` not defined", line, name))
    }

    fn declare(&mut self, name: &str, line: usize) -> GenResult<i32> {
        if self.scopes.last().expect("Empty stack").contains_key(name) {
            return Err(format!(
                "Line {}: `{}` was already declared in this scope",
                line, name
            ));
        }
        self.currOffset += WORD_SIZE;
        self.maxOffset = self.maxOffset.max(self.currOffset);
        let off = self.currOffset;
        self.scopes.last_mut().unwrap().insert(name.to_string(), off);
        Ok(off)
    }

    fn program(mut self, program: &Program) -> GenResult<String> {
        for function in &program.functions {
            if self
                .signatures
                .insert(function.name.clone(), function.params.len())
                .is_some()
            {
                return Err(format!(
                    "Line {}: function `{}` defined twice",
                    function.line, function.name
                ));
            }
        }

        let _ = writeln!(self.out, ".intel_syntax noprefix");
        let _ = writeln!(self.out, ".text");

        for function in &program.functions {
            self.function(function)?;
        }

        let _ = writeln!(self.out, "\n.section .note.GNU-stack,\"\",@progbits");
        Ok(self.out)
    }

    fn function(&mut self, function: &Function) -> GenResult<()> {
        if function.params.len() > ARG_REGS.len() {
            return Err(format!(
                "line {}: `{}` has more than {} parameters (not supported)",
                function.line,
                function.name,
                ARG_REGS.len()
            ));
        }

        self.currentFn = function.name.clone();
        self.currOffset = 0;
        self.maxOffset = 0;
        self.depth = 0;
        self.scopes.clear();
        self.scopes.push(HashMap::new());

        // Generate the body into a fresh buffer, because the frame size
        // is only known after the whole body has been generated.
        let outer = std::mem::take(&mut self.out);

        for (i, param) in function.params.iter().enumerate() {
            let off = self.declare(&param.name, function.line)?;
            self.emit(format!("mov [rbp-{}], {}", off, ARG_REGS[i]));
        }

        for stmt in &function.body {
            self.stmt(stmt)?;
        }

        self.emit("mov rax, 0");

        let body = std::mem::replace(&mut self.out, outer);
        self.scopes.pop();

        // round up to a multiple of FRAME_ALIGNMENT
        let frame = (self.maxOffset + FRAME_ALIGNMENT - 1) / FRAME_ALIGNMENT * FRAME_ALIGNMENT;

        let _ = writeln!(self.out, "\n.globl {}", function.name);
        self.label(&function.name);
        self.emit("push rbp");
        self.emit("mov rbp, rsp");

        if frame > 0 {
            self.emit(format!("sub rsp, {}", frame));
        }

        self.out.push_str(&body);
        self.label(&format!(".Lret_{}", function.name));
        self.emit("mov rsp, rbp");
        self.emit("pop rbp");
        self.emit("ret");
        Ok(())
    }

    fn stmt(&mut self, s: &Stmt) -> GenResult<()> {
        match s {
            Stmt::VarDecl { ty, name, init, line, .. } => {
                let off = self.declare(name, *line)?;
                self.comment(format!("{:?} {}", ty, name).to_lowercase());
                match init {
                    Some(e) => {
                        self.expr(e)?;
                        self.emit(format!("mov [rbp-{}], rax", off));
                    }
                    None => self.emit(format!("mov QWORD PTR [rbp-{}], 0", off)),
                }
            }

            Stmt::Expr(e) => self.expr(e)?,

            Stmt::Return(value) => {
                match value {
                    Some(e) => self.expr(e)?,
                    None => self.emit("mov rax, 0"),
                }
                let target = format!(".Lret_{}", self.currentFn);
                self.emit(format!("jmp {}", target));
            }

            Stmt::If { cond, thenBranch, elseBranch } => {
                let lElse = self.newLabel("else");
                let lEnd = self.newLabel("endif");
                self.expr(cond)?;
                self.emit("cmp rax, 0");
                self.emit(format!("je {}", lElse));
                self.stmt(thenBranch)?;
                self.emit(format!("jmp {}", lEnd));
                self.label(&lElse);

                if let Some(e) = elseBranch {
                    self.stmt(e)?;
                }

                self.label(&lEnd);
            }

            Stmt::While { cond, body } => {
                let lBegin = self.newLabel("while");
                let lEnd = self.newLabel("endwhile");

                self.label(&lBegin);
                self.expr(cond)?;
                self.emit("cmp rax, 0");
                self.emit(format!("je {}", lEnd));
                self.stmt(body)?;
                self.emit(format!("jmp {}", lBegin));
                self.label(&lEnd);
            }

            Stmt::For { init, cond, step, body } => {
                self.scopes.push(HashMap::new());
                let saved = self.currOffset;

                let lBegin = self.newLabel("for");
                let lEnd = self.newLabel("endfor");

                if let Some(i) = init {
                    self.stmt(i)?;
                }

                self.label(&lBegin);
                if let Some(c) = cond {
                    self.expr(c)?;
                    self.emit("cmp rax, 0");
                    self.emit(format!("je {}", lEnd));
                }

                self.stmt(body)?;
                if let Some(st) = step {
                    self.expr(st)?;
                }

                self.emit(format!("jmp {}", lBegin));
                self.label(&lEnd);

                self.scopes.pop();
                self.currOffset = saved;
            }

            Stmt::Block(stmts) => {
                self.scopes.push(HashMap::new());
                let saved = self.currOffset;
                for st in stmts {
                    self.stmt(st)?;
                }

                self.scopes.pop();
                self.currOffset = saved;
            }
        }

        Ok(())
    }

    fn expr(&mut self, e: &Expr) -> GenResult<()> {
        match e {
            Expr::Int(n) => self.emit(format!("mov rax, {}", n)),
            Expr::Char(c) => self.emit(format!("mov rax, {}", *c as u32)),
            Expr::Var { name, line } => {
                let off = self.lookup(name, *line)?;
                self.emit(format!("mov rax, [rbp-{}]", off));
            }
            Expr::Unary { op, expr } => {
                self.expr(expr)?;
                match op {
                    UnaryOp::Neg => self.emit("neg rax"),
                    UnaryOp::Not => {
                        self.emit("cmp rax, 0");
                        self.emit("sete al");
                        self.emit("movzx rax, al");
                    }
                }
            }
            Expr::Binary { op, lhs, rhs } => {
                self.expr(lhs)?;
                self.pushRax();
                self.expr(rhs)?;
                self.emit("mov rcx, rax");
                self.pop("rax");
                match op {
                    BinaryOp::Add => self.emit("add rax, rcx"),
                    BinaryOp::Sub => self.emit("sub rax, rcx"),
                    BinaryOp::Mul => self.emit("imul rax, rcx"),
                    BinaryOp::Div => {
                        self.emit("cqo");
                        self.emit("idiv rcx");
                    }
                    BinaryOp::Mod => {
                        self.emit("cqo");
                        self.emit("idiv rcx");
                        self.emit("mov rax, rdx");
                    }
                    BinaryOp::Eq
                    | BinaryOp::Ne
                    | BinaryOp::Lt
                    | BinaryOp::Le
                    | BinaryOp::Gt
                    | BinaryOp::Ge => {
                        let set = match op {
                            BinaryOp::Eq => "sete",
                            BinaryOp::Ne => "setne",
                            BinaryOp::Lt => "setl",
                            BinaryOp::Le => "setle",
                            BinaryOp::Gt => "setg",
                            _ => "setge",
                        };
                        self.emit("cmp rax, rcx");
                        self.emit(format!("{} al", set));
                        self.emit("movzx rax, al");
                    }
                }
            }
            Expr::Assign { name, value, line } => {
                let off = self.lookup(name, *line)?;
                self.expr(value)?;
                self.emit(format!("mov [rbp-{}], rax", off));
            }
            Expr::Call { name, args, line } => self.call(name, args, *line)?,
        }
        Ok(())
    }

    fn call(&mut self, name: &str, args: &[Expr], line: usize) -> GenResult<()> {
        if args.len() > ARG_REGS.len() {
            return Err(format!(
                "Line {}: more arguments than supported ({})",
                line,
                ARG_REGS.len()
            ));
        }

        let defined = self.signatures.get(name).copied();
        if let Some(nparams) = defined {
            if nparams != args.len() {
                return Err(format!(
                    "Line {}: `{}` expects {} arguments but received {}",
                    line,
                    name,
                    nparams,
                    args.len()
                ));
            }
        }

        // Keep rsp 16-byte aligned at the call instruction
        let paddingNeeded = self.depth % 2 == 1;
        if paddingNeeded {
            self.emit("sub rsp, 8");
            self.depth += 1;
        }

        for argument in args {
            self.expr(argument)?;
            self.pushRax();
        }

        for i in (0..args.len()).rev() {
            self.pop(ARG_REGS[i]);
        }

        if defined.is_some() {
            self.emit(format!("call {}", name));
        } else {
            // External function (glibc, libc, etc.)
            self.emit("mov eax, 0");
            self.emit(format!("call {}@PLT", name));
            self.emit("movsxd rax, eax");
        }

        if paddingNeeded {
            self.emit("add rsp, 8");
            self.depth -= 1;
        }

        Ok(())
    }
}
