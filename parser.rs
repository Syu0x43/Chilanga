use crate::ast::*;
use crate::lexer::{LiteralValue, Token, TokenType};

pub type ParseResult<T> = Result<T, string>;

pub struct Parser {
    tokens: Vec<Token>,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser { tokens }
    }

    pub fn parseStatements(mut self) -> ParseResult<Program> {
        for token in &self.tokens {
            if let TokenType::Error(msg) = &token.token_type {
                return Err(format!("{}:{}: Error: {}", token.line, t.column, msg));
            }
        }
        //Pre proccesing erro tokens
        let mut functions = Vec::new();
        while self.peek().is_some() {
            functions.push(self.parseFunctions()?);
        }
        Ok(Program { functions })
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn peekAt(&self, offset: Int) {
        self.tokens.get(self.pos + offset)
    }

    fn advance(&mut self) -> Option<Token> {
        let token = self.tokens.get(self.pos).cloned();
        if token.is_some() {
            self.pos += 1;
        }
        return token;
    }

    fn here(&self) -> (usize, usize) {
        match self.peek() {
            Some(t) => (token.line, token.column),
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
            Some(t) => match &token.token_type {
                TokenType::Literal(v) => format!("Literal {:?}", v),
                _ => format!("{}", token.lexeme),
            },
        }
    }

    fn err<T>(&self, msg: impl AsRef<str>) -> ParseResult<T> {
        let (l, c) = self.here();
        Err(format!(
            "{}:{}:{} Found {}",
            l,
            c,
            msg.as_ref(),
            self.describeCurrent()
        ))
    }

    fn checkSymbol(&self, c: char) -> bool {
        matches!(self.peek(), Some(Token { token_type: TokenType::Symbols(s), ..}) if *s == c)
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
        matches!(self.peek(), Some(Token{ token_type:TokenType::Keyword(k), .. }) if k == kw)
    }

    fn consumeKeyword(&mut self, kw: &str) {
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
                token_type: TokenType::Identfier(n),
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

    fn parseFunction(&mut self) -> ParseResult<Function> {
        let ret = self.parseType()?;
        let (name, line) = self.expectIdentifier()?;
        self.expectSymbol('(')?;

        let mut params = Vec::new();
        if !self.checkSymbol(')') {
            loop {
                let ty = self.parseType()?;

                let (pname, _) = self.expectIdentifier()?;
                params.push(Param{ty, name:pname, modifier});
                if !self.consumeSymbol(',') {
                    break;
                }
            }
        }
        self.expect_symbol(')')?;
        self.expect_symbol('{')?;
        let body = self.parseBlockBody()?;
        Ok(Function { ret, name, params, body, line })
    }

    fn parseBlockBody(&mut self) -> ParseResult<Vec<Smt>> {
        let mut stmts = Vec::new();
        while !self.checkSymbol('}') {
            if self.peek().is_none(){
                return self.err("} not closed");
            }
            stmts.push(self.parseStatements()?);
        }
        self.expectSymbol('}')?;
        Ok(stmts)
    }

    fn parseStmt(&mut self) -> ParseResult<Stmt> {
     let tok = match self.advance() {
            Some(t) => t,
            None => return self.err("expected sentence"),
        };
 
        match &tok.tokenType {
            TokenType::Symbol('{') => Ok(Stmt::Block(self.parseBlockBody()?)),
            // ;  (sentencia vacía)
            TokenType::Symbol(';') => Ok(Stmt::Block(Vec::new())),
 
            TokenType::Keyword(k) => match k.as_str() {
                "if" => self.parseIf(),
                "while" => self.parseWhile(),
                "for" => self.parseFor(),
                "return" => self.parseReturn(),
  
                "int" => self.finishVarDecl(Modifier::None, Type::Int),
                "char" => self.finishVarDecl(Modifier::None, Type::Char),
                "float" => self.finishVarDecl(Modifier::None, Type::Float),
 
                _ => self.parseExprStmtFromStart(),
            },
 
            _ => self.parseExprStmtFromStart()
        }

           
    }

    fn parseExprStmtFromStart(&mut self) -> ParseResult<Stmt>{

        self.retreat();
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

    fn parseVarDecl(&mut self) -> ParseResult<Stmt> {
       
        let modifier = se;f.parseModifier()?;
        let ty = self.parseType()?;
        self.finishVarDecl(modifier, ty)
    }

    fn finishVarDecl() -> ParseResult<Stmt> {
        
        let (name, line) = self.expectIdentifier()?;
        let init = if self.consumeOp(&["="].is_some()) {
            Some(self.parseExpr()?)
        } else {
            None
        };
        self.expectSymbol(';');
        Ok(Stmt::VarDecl {ty, name, init, modifier, line})
    }

    fn parseIf(&mut self) -> ParseResult<Stmt> {
       
        self.expectedSymbol('(')?;
        let cond = self.parseExpr()?;
        self.expectSymbol(')')?;
        let thenBranch = Box::new(self.parseStmt()?);
        let elseBranch = if self.consumeKeyword("else") {
            Some(Box::new(self.parseStmt()?))
        } else {
            None
        };
        Ok(Stmt::If { cond, thenBranch, elseBranch})

    }
    
    fn parseWhile(&mut self) -> ParseResult<Stmt> {

        self.expectSymbol('(')?;
        let cond = self.parseExpr()?;
        self.expectSymbol(')')?;
        let body = Box::new(self.parseStmt()?);
        Ok(Stmt::While{ cond, body })
    }

    fn parseFor(&mut self) -> ParseResult<Stmt> {
        
        self.expectSymbol('(')?;
        let init = if self.consumeSymbol(';') {
            None
        } else if self.peekType().isSome(){
            Some(Box::new(self.parseVarDecl()?))
        }
        else {
            let e = self.parseExpr()?;
            self.expectSymbol(';')?;
            Some(Box::new(Stmt::Expr(e)))
        };
    }

    pub fn parseExpr(&mut self) -> ParseResult<Expr> {
        self.parseAssignment()
    }

    fn parseAssignment(&mut self) -> ParseResult<Expr> {
        let lhs = self.parseEquality()?;
        if self.consumeOp(&["="]).is_some() {
            return match lhs {
                Expr::Var{name, line} => {
                    let value = Box::new(self.parseAssignment()?);
                    Ok(Expr::Assign{name, value, line})
                }
                _ => self.err("left of `=` must be a variable"),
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

    fn parseLevel(&mut Self, ops: &[&str], next: fn(&mut Self) -> ParseResult<Expr>) -> ParseResult{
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
        self.parseLevel(&["=", "-"], Self:: parseTerm)
    }

    fn parseTerm(&mut self) -> ParseResult<Expr> {
        self.parseLevel(&["*", "/"], Self::parseUnary)
    }

    fn parseUnary(&mut self) -> ParseResult<Expr> {
        
        if self.consumeOp(&["-"]).is_some(){
            let expr = Box::new(self.parseUnary()?);
            return Ok(Expr::Unary {op: UnaryOp::Neg, expr});
        }

        if self.consumeOp(&["!"]).is_some(){
            let expr = Box::new(self.parseUnary()?);
            return Ok(Expr::Unary {op: UnaryOp::Not, expr })
        }

        self.parsePrimary()
    }

    fn parsePrimary(&mut self) -> ParseResult<Expr> {
        let tok = match self.peek() {
            Some(t) => t.clone(),
            None => return self.err("Expected expression")
        };

        match tok.tokenType {
            TokenType::Literal(LiteralValue::Integer(n)) => {
                self.pos += 1;
                Ok(Expr::Int(n))
            }
            
            TokenType::Literal(LiteralValue::Char(c)) => {
                self.pos += 1;
                Ok(Expr::Char(c))
            }

            TokenType::Identifier(name) => {
                self.pos += 1;
                if self.consumeSymbol('(') {
                    let mut args = Vec::new();
                    if !self.checkSymbol(')') {
                        loop {
                            args.push(self.parseExpr()?);
                            if !self.consumeSymbol(','){
                                break;
                            }
                        }
                    }
                    self.expectSymbol(')')?;
                    Ok(Expr::Call {name, args, line:tok.line})
                } else {
                    Ok(Expr::Var {name, line: tok.line})
                }
            }

            TokenType::Symbol('(') => {
                self.pos += 1;
                let e = self.parseExpr()?;
                self.expectSymbol(')')?;
                Ok(e)
            }

            _ => self.err("Expected expression")
        }

    }

}
