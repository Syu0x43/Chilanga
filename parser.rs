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
}
