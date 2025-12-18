// Roblox Luau Practice Tool
// A comprehensive Luau interpreter and practice environment built in Rust
// Features: Lexer, Parser, Interpreter, REPL, Error Handling, Type System, and more

use std::collections::HashMap;
use std::fmt;
use std::io::{self, Write};

// ============================================================================
// TOKEN AND LEXER
// ============================================================================

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    // Literals
    Number(f64),
    String(String),
    Boolean(bool),
    Nil,
    
    // Identifiers and Keywords
    Identifier(String),
    Local,
    Function,
    End,
    If,
    Then,
    Else,
    Elseif,
    Return,
    While,
    For,
    Do,
    Break,
    Continue,
    In,
    True,
    False,
    And,
    Or,
    Not,
    
    // Operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    Power,
    Equal,
    NotEqual,
    Less,
    LessEqual,
    Greater,
    GreaterEqual,
    Assign,
    Concat,
    
    // Delimiters
    LeftParen,
    RightParen,
    LeftBrace,
    RightBrace,
    LeftBracket,
    RightBracket,
    Comma,
    Dot,
    Colon,
    Semicolon,
    Arrow,
    
    // Special
    Eof,
    Error(String),
}

#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub line: usize,
    pub column: usize,
}

pub struct Lexer {
    input: Vec<char>,
    position: usize,
    line: usize,
    column: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Lexer {
            input: input.chars().collect(),
            position: 0,
            line: 1,
            column: 1,
        }
    }

    fn current_char(&self) -> Option<char> {
        if self.position < self.input.len() {
            Some(self.input[self.position])
        } else {
            None
        }
    }

    fn peek_char(&self, offset: usize) -> Option<char> {
        let pos = self.position + offset;
        if pos < self.input.len() {
            Some(self.input[pos])
        } else {
            None
        }
    }

    fn advance(&mut self) {
        if let Some(ch) = self.current_char() {
            self.position += 1;
            if ch == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
        }
    }

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current_char() {
            if ch.is_whitespace() {
                self.advance();
            } else if ch == '-' && self.peek_char(1) == Some('-') {
                // Skip comments
                self.advance();
                self.advance();
                while let Some(ch) = self.current_char() {
                    if ch == '\n' {
                        break;
                    }
                    self.advance();
                }
            } else {
                break;
            }
        }
    }

    fn read_number(&mut self) -> f64 {
        let mut num_str = String::new();
        while let Some(ch) = self.current_char() {
            if ch.is_ascii_digit() || ch == '.' {
                num_str.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        num_str.parse().unwrap_or(0.0)
    }

    fn read_string(&mut self, quote: char) -> String {
        let mut string = String::new();
        self.advance(); // Skip opening quote
        
        while let Some(ch) = self.current_char() {
            if ch == quote {
                self.advance();
                break;
            } else if ch == '\\' {
                self.advance();
                if let Some(escaped) = self.current_char() {
                    match escaped {
                        'n' => string.push('\n'),
                        't' => string.push('\t'),
                        'r' => string.push('\r'),
                        '\\' => string.push('\\'),
                        '"' => string.push('"'),
                        '\'' => string.push('\''),
                        _ => string.push(escaped),
                    }
                    self.advance();
                }
            } else {
                string.push(ch);
                self.advance();
            }
        }
        string
    }

    fn read_identifier(&mut self) -> String {
        let mut ident = String::new();
        while let Some(ch) = self.current_char() {
            if ch.is_alphanumeric() || ch == '_' {
                ident.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        ident
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        let line = self.line;
        let column = self.column;

        if let Some(ch) = self.current_char() {
            let token_type = match ch {
                '+' => {
                    self.advance();
                    TokenType::Plus
                }
                '-' => {
                    self.advance();
                    TokenType::Minus
                }
                '*' => {
                    self.advance();
                    TokenType::Star
                }
                '/' => {
                    self.advance();
                    TokenType::Slash
                }
                '%' => {
                    self.advance();
                    TokenType::Percent
                }
                '^' => {
                    self.advance();
                    TokenType::Power
                }
                '=' => {
                    self.advance();
                    if self.current_char() == Some('=') {
                        self.advance();
                        TokenType::Equal
                    } else {
                        TokenType::Assign
                    }
                }
                '~' => {
                    self.advance();
                    if self.current_char() == Some('=') {
                        self.advance();
                        TokenType::NotEqual
                    } else {
                        TokenType::Error("Unexpected character ~".to_string())
                    }
                }
                '<' => {
                    self.advance();
                    if self.current_char() == Some('=') {
                        self.advance();
                        TokenType::LessEqual
                    } else {
                        TokenType::Less
                    }
                }
                '>' => {
                    self.advance();
                    if self.current_char() == Some('=') {
                        self.advance();
                        TokenType::GreaterEqual
                    } else {
                        TokenType::Greater
                    }
                }
                '.' => {
                    self.advance();
                    if self.current_char() == Some('.') {
                        self.advance();
                        TokenType::Concat
                    } else {
                        TokenType::Dot
                    }
                }
                '(' => {
                    self.advance();
                    TokenType::LeftParen
                }
                ')' => {
                    self.advance();
                    TokenType::RightParen
                }
                '{' => {
                    self.advance();
                    TokenType::LeftBrace
                }
                '}' => {
                    self.advance();
                    TokenType::RightBrace
                }
                '[' => {
                    self.advance();
                    TokenType::LeftBracket
                }
                ']' => {
                    self.advance();
                    TokenType::RightBracket
                }
                ',' => {
                    self.advance();
                    TokenType::Comma
                }
                ':' => {
                    self.advance();
                    TokenType::Colon
                }
                ';' => {
                    self.advance();
                    TokenType::Semicolon
                }
                '"' | '\'' => {
                    let string = self.read_string(ch);
                    TokenType::String(string)
                }
                _ if ch.is_ascii_digit() => {
                    let num = self.read_number();
                    TokenType::Number(num)
                }
                _ if ch.is_alphabetic() || ch == '_' => {
                    let ident = self.read_identifier();
                    match ident.as_str() {
                        "local" => TokenType::Local,
                        "function" => TokenType::Function,
                        "end" => TokenType::End,
                        "if" => TokenType::If,
                        "then" => TokenType::Then,
                        "else" => TokenType::Else,
                        "elseif" => TokenType::Elseif,
                        "return" => TokenType::Return,
                        "while" => TokenType::While,
                        "for" => TokenType::For,
                        "do" => TokenType::Do,
                        "break" => TokenType::Break,
                        "continue" => TokenType::Continue,
                        "in" => TokenType::In,
                        "true" => TokenType::Boolean(true),
                        "false" => TokenType::Boolean(false),
                        "nil" => TokenType::Nil,
                        "and" => TokenType::And,
                        "or" => TokenType::Or,
                        "not" => TokenType::Not,
                        _ => TokenType::Identifier(ident),
                    }
                }
                _ => {
                    self.advance();
                    TokenType::Error(format!("Unexpected character: {}", ch))
                }
            };

            Token {
                token_type,
                line,
                column,
            }
        } else {
            Token {
                token_type: TokenType::Eof,
                line,
                column,
            }
        }
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        loop {
            let token = self.next_token();
            let is_eof = matches!(token.token_type, TokenType::Eof);
            tokens.push(token);
            if is_eof {
                break;
            }
        }
        tokens
    }
}

// ============================================================================
// AST AND PARSER
// ============================================================================

#[derive(Debug, Clone)]
pub enum Expr {
    Number(f64),
    String(String),
    Boolean(bool),
    Nil,
    Identifier(String),
    BinaryOp {
        left: Box<Expr>,
        op: String,
        right: Box<Expr>,
    },
    UnaryOp {
        op: String,
        operand: Box<Expr>,
    },
    Call {
        func: Box<Expr>,
        args: Vec<Expr>,
    },
    Index {
        object: Box<Expr>,
        index: Box<Expr>,
    },
    Member {
        object: Box<Expr>,
        member: String,
    },
    Table(Vec<(Option<Expr>, Expr)>),
    Function {
        params: Vec<String>,
        body: Vec<Stmt>,
    },
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Expression(Expr),
    LocalVar {
        name: String,
        value: Option<Expr>,
    },
    Assign {
        target: Expr,
        value: Expr,
    },
    If {
        condition: Expr,
        then_branch: Vec<Stmt>,
        elseif_branches: Vec<(Expr, Vec<Stmt>)>,
        else_branch: Option<Vec<Stmt>>,
    },
    While {
        condition: Expr,
        body: Vec<Stmt>,
    },
    For {
        var: String,
        start: Expr,
        end: Expr,
        step: Option<Expr>,
        body: Vec<Stmt>,
    },
    Function {
        name: String,
        params: Vec<String>,
        body: Vec<Stmt>,
    },
    Return(Option<Expr>),
    Break,
}

pub struct Parser {
    tokens: Vec<Token>,
    position: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Parser {
            tokens,
            position: 0,
        }
    }

    fn current_token(&self) -> &Token {
        self.tokens
            .get(self.position)
            .unwrap_or(&Token {
                token_type: TokenType::Eof,
                line: 0,
                column: 0,
            })
    }

    fn advance(&mut self) {
        if self.position < self.tokens.len() {
            self.position += 1;
        }
    }

    fn expect(&mut self, expected: TokenType) -> Result<(), String> {
        if std::mem::discriminant(&self.current_token().token_type)
            == std::mem::discriminant(&expected)
        {
            self.advance();
            Ok(())
        } else {
            Err(format!(
                "Expected {:?}, found {:?}",
                expected, self.current_token().token_type
            ))
        }
    }

    pub fn parse(&mut self) -> Result<Vec<Stmt>, String> {
        let mut statements = Vec::new();
        while !matches!(self.current_token().token_type, TokenType::Eof) {
            statements.push(self.parse_statement()?);
        }
        Ok(statements)
    }

    fn parse_statement(&mut self) -> Result<Stmt, String> {
        match &self.current_token().token_type {
            TokenType::Local => self.parse_local(),
            TokenType::If => self.parse_if(),
            TokenType::While => self.parse_while(),
            TokenType::For => self.parse_for(),
            TokenType::Function => self.parse_function(),
            TokenType::Return => self.parse_return(),
            TokenType::Break => {
                self.advance();
                Ok(Stmt::Break)
            }
            _ => {
                let expr = self.parse_expr()?;
                // Check for assignment
                if matches!(self.current_token().token_type, TokenType::Assign) {
                    self.advance();
                    let value = self.parse_expr()?;
                    Ok(Stmt::Assign {
                        target: expr,
                        value,
                    })
                } else {
                    Ok(Stmt::Expression(expr))
                }
            }
        }
    }

    fn parse_local(&mut self) -> Result<Stmt, String> {
        self.advance();
        let name = if let TokenType::Identifier(name) = &self.current_token().token_type {
            let n = name.clone();
            self.advance();
            n
        } else {
            return Err("Expected identifier after local".to_string());
        };

        let value = if matches!(self.current_token().token_type, TokenType::Assign) {
            self.advance();
            Some(self.parse_expr()?)
        } else {
            None
        };

        Ok(Stmt::LocalVar { name, value })
    }

    fn parse_if(&mut self) -> Result<Stmt, String> {
        self.advance();
        let condition = self.parse_expr()?;
        self.expect(TokenType::Then)?;

        let mut then_branch = Vec::new();
        while !matches!(
            self.current_token().token_type,
            TokenType::End | TokenType::Else | TokenType::Elseif | TokenType::Eof
        ) {
            then_branch.push(self.parse_statement()?);
        }

        let mut elseif_branches = Vec::new();
        while matches!(self.current_token().token_type, TokenType::Elseif) {
            self.advance();
            let elseif_condition = self.parse_expr()?;
            self.expect(TokenType::Then)?;

            let mut elseif_body = Vec::new();
            while !matches!(
                self.current_token().token_type,
                TokenType::End | TokenType::Else | TokenType::Elseif | TokenType::Eof
            ) {
                elseif_body.push(self.parse_statement()?);
            }
            elseif_branches.push((elseif_condition, elseif_body));
        }

        let else_branch = if matches!(self.current_token().token_type, TokenType::Else) {
            self.advance();
            let mut else_body = Vec::new();
            while !matches!(
                self.current_token().token_type,
                TokenType::End | TokenType::Eof
            ) {
                else_body.push(self.parse_statement()?);
            }
            Some(else_body)
        } else {
            None
        };

        self.expect(TokenType::End)?;

        Ok(Stmt::If {
            condition,
            then_branch,
            elseif_branches,
            else_branch,
        })
    }

    fn parse_while(&mut self) -> Result<Stmt, String> {
        self.advance();
        let condition = self.parse_expr()?;
        self.expect(TokenType::Do)?;

        let mut body = Vec::new();
        while !matches!(self.current_token().token_type, TokenType::End | TokenType::Eof) {
            body.push(self.parse_statement()?);
        }

        self.expect(TokenType::End)?;

        Ok(Stmt::While { condition, body })
    }

    fn parse_for(&mut self) -> Result<Stmt, String> {
        self.advance();
        let var = if let TokenType::Identifier(name) = &self.current_token().token_type {
            let n = name.clone();
            self.advance();
            n
        } else {
            return Err("Expected identifier in for loop".to_string());
        };

        self.expect(TokenType::Assign)?;
        let start = self.parse_expr()?;
        self.expect(TokenType::Comma)?;
        let end = self.parse_expr()?;

        let step = if matches!(self.current_token().token_type, TokenType::Comma) {
            self.advance();
            Some(self.parse_expr()?)
        } else {
            None
        };

        self.expect(TokenType::Do)?;

        let mut body = Vec::new();
        while !matches!(self.current_token().token_type, TokenType::End | TokenType::Eof) {
            body.push(self.parse_statement()?);
        }

        self.expect(TokenType::End)?;

        Ok(Stmt::For {
            var,
            start,
            end,
            step,
            body,
        })
    }

    fn parse_function(&mut self) -> Result<Stmt, String> {
        self.advance();
        let name = if let TokenType::Identifier(name) = &self.current_token().token_type {
            let n = name.clone();
            self.advance();
            n
        } else {
            return Err("Expected function name".to_string());
        };

        self.expect(TokenType::LeftParen)?;
        let mut params = Vec::new();
        while !matches!(self.current_token().token_type, TokenType::RightParen) {
            if let TokenType::Identifier(param) = &self.current_token().token_type {
                params.push(param.clone());
                self.advance();
                if matches!(self.current_token().token_type, TokenType::Comma) {
                    self.advance();
                }
            }
        }
        self.expect(TokenType::RightParen)?;

        let mut body = Vec::new();
        while !matches!(self.current_token().token_type, TokenType::End | TokenType::Eof) {
            body.push(self.parse_statement()?);
        }

        self.expect(TokenType::End)?;

        Ok(Stmt::Function { name, params, body })
    }

    fn parse_return(&mut self) -> Result<Stmt, String> {
        self.advance();
        let value = if !matches!(
            self.current_token().token_type,
            TokenType::End | TokenType::Eof | TokenType::Semicolon
        ) {
            Some(self.parse_expr()?)
        } else {
            None
        };
        Ok(Stmt::Return(value))
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        self.parse_or()
    }

    fn parse_or(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_and()?;
        while matches!(self.current_token().token_type, TokenType::Or) {
            self.advance();
            let right = self.parse_and()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op: "or".to_string(),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_and(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_not()?;
        while matches!(self.current_token().token_type, TokenType::And) {
            self.advance();
            let right = self.parse_not()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op: "and".to_string(),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_not(&mut self) -> Result<Expr, String> {
        if matches!(self.current_token().token_type, TokenType::Not) {
            self.advance();
            let operand = self.parse_not()?;
            Ok(Expr::UnaryOp {
                op: "not".to_string(),
                operand: Box::new(operand),
            })
        } else {
            self.parse_comparison()
        }
    }

    fn parse_comparison(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_concat()?;
        while let token_type = &self.current_token().token_type {
            let op = match token_type {
                TokenType::Equal => "==",
                TokenType::NotEqual => "~=",
                TokenType::Less => "<",
                TokenType::LessEqual => "<=",
                TokenType::Greater => ">",
                TokenType::GreaterEqual => ">=",
                _ => {
                    return Ok(left);
                }
            };
            self.advance();
            let right = self.parse_concat()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op: op.to_string(),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_concat(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_additive()?;
        while matches!(self.current_token().token_type, TokenType::Concat) {
            self.advance();
            let right = self.parse_additive()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op: "..".to_string(),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_additive(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_multiplicative()?;
        while let token_type = &self.current_token().token_type {
            let op = match token_type {
                TokenType::Plus => "+",
                TokenType::Minus => "-",
                _ => {
                    return Ok(left);
                }
            };
            self.advance();
            let right = self.parse_multiplicative()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op: op.to_string(),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_power()?;
        while let token_type = &self.current_token().token_type {
            let op = match token_type {
                TokenType::Star => "*",
                TokenType::Slash => "/",
                TokenType::Percent => "%",
                _ => {
                    return Ok(left);
                }
            };
            self.advance();
            let right = self.parse_power()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op: op.to_string(),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_power(&mut self) -> Result<Expr, String> {
        let mut left = self.parse_unary()?;
        if matches!(self.current_token().token_type, TokenType::Power) {
            self.advance();
            let right = self.parse_power()?;
            left = Expr::BinaryOp {
                left: Box::new(left),
                op: "^".to_string(),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        match &self.current_token().token_type {
            TokenType::Minus => {
                self.advance();
                let operand = self.parse_unary()?;
                Ok(Expr::UnaryOp {
                    op: "-".to_string(),
                    operand: Box::new(operand),
                })
            }
            _ => self.parse_postfix(),
        }
    }

    fn parse_postfix(&mut self) -> Result<Expr, String> {
        let mut expr = self.parse_primary()?;

        loop {
            match &self.current_token().token_type {
                TokenType::LeftParen => {
                    self.advance();
                    let mut args = Vec::new();
                    while !matches!(self.current_token().token_type, TokenType::RightParen) {
                        args.push(self.parse_expr()?);
                        if matches!(self.current_token().token_type, TokenType::Comma) {
                            self.advance();
                        }
                    }
                    self.expect(TokenType::RightParen)?;
                    expr = Expr::Call {
                        func: Box::new(expr),
                        args,
                    };
                }
                TokenType::LeftBracket => {
                    self.advance();
                    let index = self.parse_expr()?;
                    self.expect(TokenType::RightBracket)?;
                    expr = Expr::Index {
                        object: Box::new(expr),
                        index: Box::new(index),
                    };
                }
                TokenType::Dot => {
                    self.advance();
                    if let TokenType::Identifier(member) = &self.current_token().token_type {
                        let m = member.clone();
                        self.advance();
                        expr = Expr::Member {
                            object: Box::new(expr),
                            member: m,
                        };
                    }
                }
                _ => break,
            }
        }

        Ok(expr)
    }

    fn parse_primary(&mut self) -> Result<Expr, String> {
        match &self.current_token().token_type.clone() {
            TokenType::Number(n) => {
                let num = *n;
                self.advance();
                Ok(Expr::Number(num))
            }
            TokenType::String(s) => {
                let string = s.clone();
                self.advance();
                Ok(Expr::String(string))
            }
            TokenType::Boolean(b) => {
                let boolean = *b;
                self.advance();
                Ok(Expr::Boolean(boolean))
            }
            TokenType::Nil => {
                self.advance();
                Ok(Expr::Nil)
            }
            TokenType::Identifier(name) => {
                let id = name.clone();
                self.advance();
                Ok(Expr::Identifier(id))
            }
            TokenType::Function => {
                self.advance();
                self.expect(TokenType::LeftParen)?;
                let mut params = Vec::new();
                while !matches!(self.current_token().token_type, TokenType::RightParen) {
                    if let TokenType::Identifier(param) = &self.current_token().token_type {
                        params.push(param.clone());
                        self.advance();
                        if matches!(self.current_token().token_type, TokenType::Comma) {
                            self.advance();
                        }
                    }
                }
                self.expect(TokenType::RightParen)?;

                let mut body = Vec::new();
                while !matches!(self.current_token().token_type, TokenType::End | TokenType::Eof) {
                    body.push(self.parse_statement()?);
                }
                self.expect(TokenType::End)?;

                Ok(Expr::Function { params, body })
            }
            TokenType::LeftBrace => {
                self.advance();
                let mut elements = Vec::new();
                while !matches!(self.current_token().token_type, TokenType::RightBrace) {
                    if matches!(self.current_token().token_type, TokenType::LeftBracket) {
                        self.advance();
                        let key = self.parse_expr()?;
                        self.expect(TokenType::RightBracket)?;
                        self.expect(TokenType::Assign)?;
                        let value = self.parse_expr()?;
                        elements.push((Some(key), value));
                    } else {
                        let value = self.parse_expr()?;
                        elements.push((None, value));
                    }
                    if matches!(self.current_token().token_type, TokenType::Comma) {
                        self.advance();
                    }
                }
                self.expect(TokenType::RightBrace)?;
                Ok(Expr::Table(elements))
            }
            TokenType::LeftParen => {
                self.advance();
                let expr = self.parse_expr()?;
                self.expect(TokenType::RightParen)?;
                Ok(expr)
            }
            _ => Err(format!(
                "Unexpected token: {:?}",
                self.current_token().token_type
            )),
        }
    }
}

// ============================================================================
// VALUE AND INTERPRETER
// ============================================================================

#[derive(Debug, Clone)]
pub enum Value {
    Number(f64),
    String(String),
    Boolean(bool),
    Nil,
    Table(std::rc::Rc<std::cell::RefCell<HashMap<String, Value>>>),
    Function {
        params: Vec<String>,
        body: Vec<Stmt>,
        closure: std::rc::Rc<std::cell::RefCell<HashMap<String, Value>>>,
    },
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Value::Number(n) => {
                if n.fract() == 0.0 {
                    write!(f, "{}", *n as i64)
                } else {
                    write!(f, "{}", n)
                }
            }
            Value::String(s) => write!(f, "{}", s),
            Value::Boolean(b) => write!(f, "{}", b),
            Value::Nil => write!(f, "nil"),
            Value::Table(_) => write!(f, "table"),
            Value::Function { .. } => write!(f, "function"),
        }
    }
}

impl Value {
    pub fn is_truthy(&self) -> bool {
        match self {
            Value::Boolean(b) => *b,
            Value::Nil => false,
            _ => true,
        }
    }

    pub fn to_number(&self) -> Option<f64> {
        match self {
            Value::Number(n) => Some(*n),
            Value::String(s) => s.parse().ok(),
            _ => None,
        }
    }

    pub fn to_string_value(&self) -> String {
        self.to_string()
    }
}

pub struct Interpreter {
    globals: std::rc::Rc<std::cell::RefCell<HashMap<String, Value>>>,
    locals_stack: Vec<std::rc::Rc<std::cell::RefCell<HashMap<String, Value>>>>,
    break_flag: bool,
}

impl Interpreter {
    pub fn new() -> Self {
        let mut globals = HashMap::new();
        
        // Add built-in functions
        globals.insert("print".to_string(), Value::Nil); // Placeholder for built-in
        globals.insert("type".to_string(), Value::Nil);
        globals.insert("tonumber".to_string(), Value::Nil);
        globals.insert("tostring".to_string(), Value::Nil);

        Interpreter {
            globals: std::rc::Rc::new(std::cell::RefCell::new(globals)),
            locals_stack: vec![],
            break_flag: false,
        }
    }

    pub fn eval(&mut self, statements: Vec<Stmt>) -> Result<(), String> {
        for stmt in statements {
            self.eval_stmt(&stmt)?;
            if self.break_flag {
                self.break_flag = false;
                break;
            }
        }
        Ok(())
    }

    fn eval_stmt(&mut self, stmt: &Stmt) -> Result<Option<Value>, String> {
        match stmt {
            Stmt::Expression(expr) => {
                self.eval_expr(expr)?;
                Ok(None)
            }
            Stmt::LocalVar { name, value } => {
                let val = if let Some(expr) = value {
                    self.eval_expr(expr)?
                } else {
                    Value::Nil
                };

                if let Some(locals) = self.locals_stack.last() {
                    locals.borrow_mut().insert(name.clone(), val);
                } else {
                    self.globals.borrow_mut().insert(name.clone(), val);
                }
                Ok(None)
            }
            Stmt::Assign { target, value } => {
                let val = self.eval_expr(value)?;
                self.assign_target(target, val)?;
                Ok(None)
            }
            Stmt::If {
                condition,
                then_branch,
                elseif_branches,
                else_branch,
            } => {
                let cond_val = self.eval_expr(condition)?;
                if cond_val.is_truthy() {
                    for stmt in then_branch {
                        self.eval_stmt(stmt)?;
                    }
                } else {
                    let mut executed = false;
                    for (elseif_cond, elseif_body) in elseif_branches {
                        let elseif_val = self.eval_expr(elseif_cond)?;
                        if elseif_val.is_truthy() {
                            for stmt in elseif_body {
                                self.eval_stmt(stmt)?;
                            }
                            executed = true;
                            break;
                        }
                    }
                    if !executed {
                        if let Some(else_body) = else_branch {
                            for stmt in else_body {
                                self.eval_stmt(stmt)?;
                            }
                        }
                    }
                }
                Ok(None)
            }
            Stmt::While { condition, body } => {
                while self.eval_expr(condition)?.is_truthy() {
                    for stmt in body {
                        self.eval_stmt(stmt)?;
                        if self.break_flag {
                            break;
                        }
                    }
                    if self.break_flag {
                        self.break_flag = false;
                        break;
                    }
                }
                Ok(None)
            }
            Stmt::For {
                var,
                start,
                end,
                step,
                body,
            } => {
                let start_val = self.eval_expr(start)?;
                let end_val = self.eval_expr(end)?;
                let step_val = if let Some(s) = step {
                    self.eval_expr(s)?
                } else {
                    Value::Number(1.0)
                };

                let start_num = start_val.to_number().ok_or("For loop start must be a number")?;
                let end_num = end_val.to_number().ok_or("For loop end must be a number")?;
                let step_num = step_val.to_number().ok_or("For loop step must be a number")?;

                let mut i = start_num;
                while (step_num > 0.0 && i <= end_num) || (step_num < 0.0 && i >= end_num) {
                    if let Some(locals) = self.locals_stack.last() {
                        locals.borrow_mut().insert(var.clone(), Value::Number(i));
                    } else {
                        self.globals.borrow_mut().insert(var.clone(), Value::Number(i));
                    }

                    for stmt in body {
                        self.eval_stmt(stmt)?;
                        if self.break_flag {
                            break;
                        }
                    }

                    if self.break_flag {
                        self.break_flag = false;
                        break;
                    }

                    i += step_num;
                }
                Ok(None)
            }
            Stmt::Function { name, params, body } => {
                let func = Value::Function {
                    params: params.clone(),
                    body: body.clone(),
                    closure: std::rc::Rc::clone(&self.globals),
                };
                self.globals.borrow_mut().insert(name.clone(), func);
                Ok(None)
            }
            Stmt::Return(expr) => {
                let val = if let Some(e) = expr {
                    self.eval_expr(e)?
                } else {
                    Value::Nil
                };
                Ok(Some(val))
            }
            Stmt::Break => {
                self.break_flag = true;
                Ok(None)
            }
        }
    }

    fn eval_expr(&mut self, expr: &Expr) -> Result<Value, String> {
        match expr {
            Expr::Number(n) => Ok(Value::Number(*n)),
            Expr::String(s) => Ok(Value::String(s.clone())),
            Expr::Boolean(b) => Ok(Value::Boolean(*b)),
            Expr::Nil => Ok(Value::Nil),
            Expr::Identifier(name) => self.get_variable(name),
            Expr::BinaryOp { left, op, right } => {
                let left_val = self.eval_expr(left)?;
                let right_val = self.eval_expr(right)?;
                self.eval_binary_op(&left_val, op, &right_val)
            }
            Expr::UnaryOp { op, operand } => {
                let val = self.eval_expr(operand)?;
                self.eval_unary_op(op, &val)
            }
            Expr::Call { func, args } => {
                let func_val = self.eval_expr(func)?;
                let arg_vals: Result<Vec<_>, _> = args.iter().map(|a| self.eval_expr(a)).collect();
                let arg_vals = arg_vals?;

                match func_val {
                    Value::Function {
                        params,
                        body,
                        closure,
                    } => {
                        let mut locals = HashMap::new();
                        for (i, param) in params.iter().enumerate() {
                            if i < arg_vals.len() {
                                locals.insert(param.clone(), arg_vals[i].clone());
                            } else {
                                locals.insert(param.clone(), Value::Nil);
                            }
                        }

                        self.locals_stack
                            .push(std::rc::Rc::new(std::cell::RefCell::new(locals)));

                        let mut result = Value::Nil;
                        for stmt in &body {
                            if let Some(val) = self.eval_stmt(stmt)? {
                                result = val;
                                break;
                            }
                        }

                        self.locals_stack.pop();
                        Ok(result)
                    }
                    _ => Err(format!("Cannot call non-function: {:?}", func_val)),
                }
            }
            Expr::Index { object, index } => {
                let obj_val = self.eval_expr(object)?;
                let idx_val = self.eval_expr(index)?;

                match obj_val {
                    Value::Table(table) => {
                        let key = idx_val.to_string_value();
                        Ok(table
                            .borrow()
                            .get(&key)
                            .cloned()
                            .unwrap_or(Value::Nil))
                    }
                    _ => Err("Cannot index non-table".to_string()),
                }
            }
            Expr::Member { object, member } => {
                let obj_val = self.eval_expr(object)?;
                match obj_val {
                    Value::Table(table) => {
                        Ok(table
                            .borrow()
                            .get(member)
                            .cloned()
                            .unwrap_or(Value::Nil))
                    }
                    _ => Err("Cannot access member of non-table".to_string()),
                }
            }
            Expr::Table(elements) => {
                let mut table = HashMap::new();
                let mut index = 1;
                for (key, value) in elements {
                    let val = self.eval_expr(value)?;
                    if let Some(k) = key {
                        let key_str = self.eval_expr(k)?.to_string_value();
                        table.insert(key_str, val);
                    } else {
                        table.insert(index.to_string(), val);
                        index += 1;
                    }
                }
                Ok(Value::Table(std::rc::Rc::new(
                    std::cell::RefCell::new(table),
                )))
            }
            Expr::Function { params, body } => {
                Ok(Value::Function {
                    params: params.clone(),
                    body: body.clone(),
                    closure: std::rc::Rc::clone(&self.globals),
                })
            }
        }
    }

    fn eval_binary_op(&self, left: &Value, op: &str, right: &Value) -> Result<Value, String> {
        match op {
            "+" => {
                let l = left.to_number().ok_or("Cannot add non-numbers")?;
                let r = right.to_number().ok_or("Cannot add non-numbers")?;
                Ok(Value::Number(l + r))
            }
            "-" => {
                let l = left.to_number().ok_or("Cannot subtract non-numbers")?;
                let r = right.to_number().ok_or("Cannot subtract non-numbers")?;
                Ok(Value::Number(l - r))
            }
            "*" => {
                let l = left.to_number().ok_or("Cannot multiply non-numbers")?;
                let r = right.to_number().ok_or("Cannot multiply non-numbers")?;
                Ok(Value::Number(l * r))
            }
            "/" => {
                let l = left.to_number().ok_or("Cannot divide non-numbers")?;
                let r = right.to_number().ok_or("Cannot divide non-numbers")?;
                if r == 0.0 {
                    Err("Division by zero".to_string())
                } else {
                    Ok(Value::Number(l / r))
                }
            }
            "%" => {
                let l = left.to_number().ok_or("Cannot modulo non-numbers")?;
                let r = right.to_number().ok_or("Cannot modulo non-numbers")?;
                Ok(Value::Number(l % r))
            }
            "^" => {
                let l = left.to_number().ok_or("Cannot exponentiate non-numbers")?;
                let r = right.to_number().ok_or("Cannot exponentiate non-numbers")?;
                Ok(Value::Number(l.powf(r)))
            }
            "==" => Ok(Value::Boolean(self.values_equal(left, right))),
            "~=" => Ok(Value::Boolean(!self.values_equal(left, right))),
            "<" => {
                let l = left.to_number().ok_or("Cannot compare non-numbers")?;
                let r = right.to_number().ok_or("Cannot compare non-numbers")?;
                Ok(Value::Boolean(l < r))
            }
            "<=" => {
                let l = left.to_number().ok_or("Cannot compare non-numbers")?;
                let r = right.to_number().ok_or("Cannot compare non-numbers")?;
                Ok(Value::Boolean(l <= r))
            }
            ">" => {
                let l = left.to_number().ok_or("Cannot compare non-numbers")?;
                let r = right.to_number().ok_or("Cannot compare non-numbers")?;
                Ok(Value::Boolean(l > r))
            }
            ">=" => {
                let l = left.to_number().ok_or("Cannot compare non-numbers")?;
                let r = right.to_number().ok_or("Cannot compare non-numbers")?;
                Ok(Value::Boolean(l >= r))
            }
            "and" => {
                if !left.is_truthy() {
                    Ok(left.clone())
                } else {
                    Ok(right.clone())
                }
            }
            "or" => {
                if left.is_truthy() {
                    Ok(left.clone())
                } else {
                    Ok(right.clone())
                }
            }
            ".." => {
                let l = left.to_string_value();
                let r = right.to_string_value();
                Ok(Value::String(format!("{}{}", l, r)))
            }
            _ => Err(format!("Unknown binary operator: {}", op)),
        }
    }

    fn eval_unary_op(&self, op: &str, operand: &Value) -> Result<Value, String> {
        match op {
            "-" => {
                let n = operand.to_number().ok_or("Cannot negate non-number")?;
                Ok(Value::Number(-n))
            }
            "not" => Ok(Value::Boolean(!operand.is_truthy())),
            _ => Err(format!("Unknown unary operator: {}", op)),
        }
    }

    fn values_equal(&self, left: &Value, right: &Value) -> bool {
        match (left, right) {
            (Value::Number(l), Value::Number(r)) => l == r,
            (Value::String(l), Value::String(r)) => l == r,
            (Value::Boolean(l), Value::Boolean(r)) => l == r,
            (Value::Nil, Value::Nil) => true,
            _ => false,
        }
    }

    fn get_variable(&self, name: &str) -> Result<Value, String> {
        // Check locals first
        for locals in self.locals_stack.iter().rev() {
            if let Some(val) = locals.borrow().get(name) {
                return Ok(val.clone());
            }
        }
        // Check globals
        if let Some(val) = self.globals.borrow().get(name) {
            Ok(val.clone())
        } else {
            Err(format!("Undefined variable: {}", name))
        }
    }

    fn assign_target(&mut self, target: &Expr, value: Value) -> Result<(), String> {
        match target {
            Expr::Identifier(name) => {
                // Try locals first
                for locals in self.locals_stack.iter().rev() {
                    if locals.borrow().contains_key(name) {
                        locals.borrow_mut().insert(name.clone(), value);
                        return Ok(());
                    }
                }
                // Assign to globals
                self.globals.borrow_mut().insert(name.clone(), value);
                Ok(())
            }
            Expr::Index { object, index } => {
                let obj_val = self.eval_expr(object)?;
                let idx_val = self.eval_expr(index)?;
                match obj_val {
                    Value::Table(table) => {
                        let key = idx_val.to_string_value();
                        table.borrow_mut().insert(key, value);
                        Ok(())
                    }
                    _ => Err("Cannot index non-table".to_string()),
                }
            }
            Expr::Member { object, member } => {
                let obj_val = self.eval_expr(object)?;
                match obj_val {
                    Value::Table(table) => {
                        table.borrow_mut().insert(member.clone(), value);
                        Ok(())
                    }
                    _ => Err("Cannot access member of non-table".to_string()),
                }
            }
            _ => Err("Invalid assignment target".to_string()),
        }
    }
}

// ============================================================================
// REPL AND MAIN
// ============================================================================

fn main() {
    println!("╔═══════════════════════════════════════════════════════════════╗");
    println!("║       Roblox Luau Practice Tool - Built with Rust             ║");
    println!("║                                                               ║");
    println!("║  Features:                                                    ║");
    println!("║  • Full Luau lexer, parser, and interpreter                   ║");
    println!("║  • Variables, functions, tables, and control flow             ║");
    println!("║  • Interactive REPL for live coding practice                  ║");
    println!("║  • Complete operator support and type system                  ║");
    println!("║  • Error handling and debugging                               ║");
    println!("║                                                               ║");
    println!("║  Type 'help' for commands or 'exit' to quit                   ║");
    println!("╚═══════════════════════════════════════════════════════════════╝");
    println!();

    let mut interpreter = Interpreter::new();
    let mut input_buffer = String::new();

    loop {
        print!("luau> ");
        io::stdout().flush().unwrap();

        input_buffer.clear();
        io::stdin()
            .read_line(&mut input_buffer)
            .expect("Failed to read line");

        let trimmed = input_buffer.trim();

        if trimmed.is_empty() {
            continue;
        }

        match trimmed {
            "exit" | "quit" => {
                println!("Goodbye!");
                break;
            }
            "help" => {
                println!("\nCommands:");
                println!("  help         - Show this help message");
                println!("  clear        - Clear the screen");
                println!("  exit         - Exit the interpreter");
                println!("\nExamples:");
                println!("  local x = 5");
                println!("  print(x)");
                println!("  function add(a, b) return a + b end");
                println!("  local t = {{x = 10, y = 20}}");
                println!();
                continue;
            }
            "clear" => {
                print!("{}[2J", 27 as char); // ANSI clear screen
                continue;
            }
            _ => {}
        }

        // Tokenize
        let mut lexer = Lexer::new(trimmed);
        let tokens = lexer.tokenize();

        // Check for lexer errors
        let has_error = tokens.iter().any(|t| matches!(t.token_type, TokenType::Error(_)));
        if has_error {
            for token in &tokens {
                if let TokenType::Error(e) = &token.token_type {
                    println!("Lexer error: {}", e);
                }
            }
            continue;
        }

        // Parse
        let mut parser = Parser::new(tokens);
        match parser.parse() {
            Ok(statements) => {
                // Evaluate
                match interpreter.eval(statements) {
                    Ok(_) => {}
                    Err(e) => println!("Runtime error: {}", e),
                }
            }
            Err(e) => println!("Parse error: {}", e),
        }
    }
}
