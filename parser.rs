use crate::ast::*;
use crate::lexer::{LiteralValue, Token, TokenType};

pub type ParseResult<T> = Result<T, String>;

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens, pos: 0 }
    }

    pub fn parseProgram(mut self) -> ParseResult<Program> {
        for token in &self.tokens {
            if let TokenType::Error(msg) = &token.token_type {
                return Err(format!("{}:{}: Error: {}", token.line, token.column, msg));
            }
        }
        let mut functions = Vec::new();
        while self.peek().is_some() {
            functions.push(self.parseFunction()?);
        }
        Ok(Program { functions })
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn peekAt(&self, offset: usize) -> Option<&Token> {
        self.tokens.get(self.pos + offset)
    }

    #[allow(dead_code)]
    fn advance(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos).cloned();
        if token.is_some() {
            self.pos += 1;
        }
        token
    }

    fn here(&self) -> (usize, usize) {
        match self.peek() {
            Some(t) => (t.line, t.column),
            None => self
                .tokens
                .last()
                .map(|token| (token.line, token.column))
                .unwrap_or((1, 1)),
        }
    }

    fn describeCurrent(&self) -> String {
        match self.peek() {
            None => "EOF".to_string(),
            Some(t) => match &t.token_type {
                TokenType::Literal(v) => format!("Literal {:?}", v),
                _ => t.lexeme.to_string(),
            },
        }
    }

    fn err<T>(&self, msg: impl AsRef<str>) -> ParseResult<T> {
        let (l, c) = self.here();
        Err(format!(
            "{}:{}: {}. Found {}",
            l,
            c,
            msg.as_ref(),
            self.describeCurrent()
        ))
    }

    fn checkSymbol(&self, c: char) -> bool {
        matches!(self.peek(), Some(Token { token_type: TokenType::Symbol(s), .. }) if *s == c)
    }

    fn consumeSymbol(&mut self, c: char) -> bool {
        if self.checkSymbol(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expectSymbol(&mut self, c: char) -> ParseResult<()> {
        if self.consumeSymbol(c) {
            Ok(())
        } else {
            self.err(format!("Expected {}", c))
        }
    }

    fn checkKeyword(&self, kw: &str) -> bool {
        matches!(self.peek(), Some(Token { token_type: TokenType::Keyword(k), .. }) if k.as_str() == kw)
    }

    fn consumeKeyword(&mut self, kw: &str) -> bool {
        if self.checkKeyword(kw) {
            self.pos += 1;
            true
        } else {
            false
        }
    }

    fn expectIdentifier(&mut self) -> ParseResult<(String, usize)> {
        match self.peek() {
            Some(Token {
                token_type: TokenType::Identifier(n),
                line,
                ..
            }) => {
                let out = (n.clone(), *line);
                self.pos += 1;
                Ok(out)
            }
            _ => self.err("Expected identifier"),
        }
    }

    fn opAt(&self) -> Option<(String, usize)> {
        let first = match self.peek() {
            Some(Token {
                token_type: TokenType::Operator(a),
                ..
            }) => a.clone(),
            _ => return None,
        };

        let cur = self.peek().unwrap();
        if let Some(next) = self.peekAt(1) {
            if let TokenType::Operator(b) = &next.token_type {
                let adjacent = next.line == cur.line && next.column == cur.column + 1;
                let pair = format!("{}{}", first, b);
                if adjacent && matches!(pair.as_str(), "==" | "!=" | "<=" | ">=") {
                    return Some((pair, 2));
                }
            }
        }
        Some((first, 1))
    }

    fn consumeOp(&mut self, wanted: &[&str]) -> Option<String> {
        if let Some((op, n)) = self.opAt() {
            if wanted.contains(&op.as_str()) {
                self.pos += n;
                return Some(op);
            }
        }
        None
    }

    fn peekType(&self) -> Option<Type> {
        match self.peek() {
            Some(Token {
                token_type: TokenType::Keyword(k),
                ..
            }) => match k.as_str() {
                "int" => Some(Type::Int),
                "char" => Some(Type::Char),
                "float" => Some(Type::Float),
                _ => None,
            },
            _ => None,
        }
    }

    fn parseType(&mut self) -> ParseResult<Type> {
        match self.peekType() {
            Some(t) => {
                self.pos += 1;
                Ok(t)
            }
            None => self.err("Expected type"),
        }
    }

    fn parseModifier(&mut self) -> ParseResult<Modifier> {
        Ok(Modifier::None)
    }

    fn parseFunction(&mut self) -> ParseResult<Function> {
        let ret = self.parseType()?;
        let (name, line) = self.expectIdentifier()?;
        self.expectSymbol('(')?;

        let mut params = Vec::new();
        if !self.checkSymbol(')') {
            loop {
                let modifier = self.parseModifier()?;
                let ty = self.parseType()?;
                let (pname, _) = self.expectIdentifier()?;
                params.push(Param {
                    ty,
                    name: pname,
                    modifier,
                });
                if !self.consumeSymbol(',') {
                    break;
                }
            }
        }
        self.expectSymbol(')')?;
        self.expectSymbol('{')?;
        let body = self.parseBlockBody()?;
        Ok(Function {
            ret,
            name,
            params,
            body,
            line,
        })
    }

    // Se llama cuando ya se consumió '{'
    fn parseBlockBody(&mut self) -> ParseResult<Vec<Stmt>> {
        let mut stmts = Vec::new();
        while !self.checkSymbol('}') {
            if self.peek().is_none() {
                return self.err("Unclosed block, expected }");
            }
            stmts.push(self.parseStmt()?);
        }
        self.expectSymbol('}')?;
        Ok(stmts)
    }

    fn parseStmt(&mut self) -> ParseResult<Stmt> {
        let tok = match self.peek() {
            Some(t) => t.clone(),
            None => return self.err("Expected statement"),
        };

        match &tok.token_type {
            TokenType::Symbol('{') => {
                self.pos += 1;
                Ok(Stmt::Block(self.parseBlockBody()?))
            }
            // ';' (sentencia vacía)
            TokenType::Symbol(';') => {
                self.pos += 1;
                Ok(Stmt::Block(Vec::new()))
            }
            TokenType::Keyword(k) => match k.as_str() {
                "if" => {
                    self.pos += 1;
                    self.parseIf()
                }
                "while" => {
                    self.pos += 1;
                    self.parseWhile()
                }
                "for" => {
                    self.pos += 1;
                    self.parseFor()
                }
                "return" => {
                    self.pos += 1;
                    self.parseReturn()
                }
                "int" | "char" | "float" => self.parseVarDecl(),
                _ => self.parseExprStmt(),
            },
            _ => self.parseExprStmt(),
        }
    }

    fn parseExprStmt(&mut self) -> ParseResult<Stmt> {
        let e = self.parseExpr()?;
        self.expectSymbol(';')?;
        Ok(Stmt::Expr(e))
    }

    fn parseReturn(&mut self) -> ParseResult<Stmt> {
        let value = if self.checkSymbol(';') {
            None
        } else {
            Some(self.parseExpr()?)
        };
        self.expectSymbol(';')?;
        Ok(Stmt::Return(value))
    }

    // Declaración completa, incluyendo el ';' final
    fn parseVarDecl(&mut self) -> ParseResult<Stmt> {
        let modifier = self.parseModifier()?;
        let ty = self.parseType()?;
        let (name, line) = self.expectIdentifier()?;
        let init = if self.consumeOp(&["="]).is_some() {
            Some(self.parseExpr()?)
        } else {
            None
        };
        self.expectSymbol(';')?;
        Ok(Stmt::VarDecl {
            ty,
            name,
            init,
            modifier,
            line,
        })
    }

    fn parseIf(&mut self) -> ParseResult<Stmt> {
        self.expectSymbol('(')?;
        let cond = self.parseExpr()?;
        self.expectSymbol(')')?;
        let thenBranch = Box::new(self.parseStmt()?);
        let elseBranch = if self.consumeKeyword("else") {
            Some(Box::new(self.parseStmt()?))
        } else {
            None
        };
        Ok(Stmt::If {
            cond,
            thenBranch,
            elseBranch,
        })
    }

    fn parseWhile(&mut self) -> ParseResult<Stmt> {
        self.expectSymbol('(')?;
        let cond = self.parseExpr()?;
        self.expectSymbol(')')?;
        let body = Box::new(self.parseStmt()?);
        Ok(Stmt::While { cond, body })
    }

    fn parseFor(&mut self) -> ParseResult<Stmt> {
        self.expectSymbol('(')?;

        // init
        let init = if self.consumeSymbol(';') {
            None
        } else if self.peekType().is_some() {
            Some(Box::new(self.parseVarDecl()?)) // ya consume ';'
        } else {
            let e = self.parseExpr()?;
            self.expectSymbol(';')?;
            Some(Box::new(Stmt::Expr(e)))
        };

        // cond
        let cond = if self.checkSymbol(';') {
            None
        } else {
            Some(self.parseExpr()?)
        };
        self.expectSymbol(';')?;

        // step
        let step = if self.checkSymbol(')') {
            None
        } else {
            Some(self.parseExpr()?)
        };
        self.expectSymbol(')')?;

        let body = Box::new(self.parseStmt()?);
        Ok(Stmt::For {
            init,
            cond,
            step,
            body,
        })
    }

    pub fn parseExpr(&mut self) -> ParseResult<Expr> {
        self.parseAssignment()
    }

    fn parseAssignment(&mut self) -> ParseResult<Expr> {
        let lhs = self.parseEquality()?;
        if self.consumeOp(&["="]).is_some() {
            return match lhs {
                Expr::Var { name, line } => {
                    let value = Box::new(self.parseAssignment()?);
                    Ok(Expr::Assign { name, value, line })
                }
                _ => self.err("Left side of `=` must be a variable"),
            };
        }
        Ok(lhs)
    }

    fn binary(&self, op: &str) -> BinaryOp {
        match op {
            "+" => BinaryOp::Add,
            "-" => BinaryOp::Sub,
            "*" => BinaryOp::Mul,
            "/" => BinaryOp::Div,
            "==" => BinaryOp::Eq,
            "!=" => BinaryOp::Ne,
            "<" => BinaryOp::Lt,
            "<=" => BinaryOp::Le,
            ">" => BinaryOp::Gt,
            ">=" => BinaryOp::Ge,
            _ => unreachable!("operador binario desconocido: {op}"),
        }
    }

    fn parseLevel(
        &mut self,
        ops: &[&str],
        next: fn(&mut Self) -> ParseResult<Expr>,
    ) -> ParseResult<Expr> {
        let mut lhs = next(self)?;
        while let Some(op) = self.consumeOp(ops) {
            let rhs = next(self)?;
            lhs = Expr::Binary {
                op: self.binary(&op),
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
        }
        Ok(lhs)
    }

    fn parseEquality(&mut self) -> ParseResult<Expr> {
        self.parseLevel(&["==", "!="], Self::parseRelational)
    }

    fn parseRelational(&mut self) -> ParseResult<Expr> {
        self.parseLevel(&["<", "<=", ">", ">="], Self::parseAdditive)
    }

    fn parseAdditive(&mut self) -> ParseResult<Expr> {
        self.parseLevel(&["+", "-"], Self::parseTerm)
    }

    fn parseTerm(&mut self) -> ParseResult<Expr> {
        self.parseLevel(&["*", "/"], Self::parseUnary)
    }

    fn parseUnary(&mut self) -> ParseResult<Expr> {
        if self.consumeOp(&["-"]).is_some() {
            let expr = Box::new(self.parseUnary()?);
            return Ok(Expr::Unary {
                op: UnaryOp::Neg,
                expr,
            });
        }

        if self.consumeOp(&["!"]).is_some() {
            let expr = Box::new(self.parseUnary()?);
            return Ok(Expr::Unary {
                op: UnaryOp::Not,
                expr,
            });
        }

        self.parsePrimary()
    }

    fn parsePrimary(&mut self) -> ParseResult<Expr> {
        let tok = match self.peek() {
            Some(t) => t.clone(),
            None => return self.err("Expected expression"),
        };

        match &tok.token_type {
            TokenType::Literal(LiteralValue::Integer(n)) => {
                self.pos += 1;
                Ok(Expr::Int(*n))
            }

            TokenType::Literal(LiteralValue::Char(c)) => {
                self.pos += 1;
                Ok(Expr::Char(*c))
            }

            TokenType::Identifier(name) => {
                self.pos += 1;
                if self.consumeSymbol('(') {
                    let mut args = Vec::new();
                    if !self.checkSymbol(')') {
                        loop {
                            args.push(self.parseExpr()?);
                            if !self.consumeSymbol(',') {
                                break;
                            }
                        }
                    }
                    self.expectSymbol(')')?;
                    Ok(Expr::Call {
                        name: name.clone(),
                        args,
                        line: tok.line,
                    })
                } else {
                    Ok(Expr::Var {
                        name: name.clone(),
                        line: tok.line,
                    })
                }
            }

            TokenType::Symbol('(') => {
                self.pos += 1;
                let e = self.parseExpr()?;
                self.expectSymbol(')')?;
                Ok(e)
            }

            _ => self.err("Expected expression"),
        }
    }
}
