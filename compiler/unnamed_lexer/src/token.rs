use std::fmt::{self, Display};

use unnamed_common::Span;

#[derive(Debug, Clone)]
pub struct Token<'s> {
    pub span: Span,
    pub slice: &'s str,
    pub kind: TokenKind,
    pub data: Option<TokenData>,
}

#[derive(Debug, Clone)]
pub enum TokenData {
    Number(u64),
    String(String),
}

impl<'s> Token<'s> {
    pub fn new(span: Span, slice: &'s str, kind: TokenKind) -> Self {
        Self {
            span,
            slice,
            kind,
            data: None,
        }
    }

    pub fn with_data(mut self, data: TokenData) -> Self {
        self.data = Some(data);
        self
    }

    pub fn number(self) -> u64 {
        match self.data {
            Some(TokenData::Number(value)) => value,
            _ => unreachable!(),
        }
    }

    pub fn string(self) -> String {
        match self.data {
            Some(TokenData::String(value)) => value,
            _ => unreachable!(),
        }
    }

    pub fn get_number(&self) -> u64 {
        match self.data {
            Some(TokenData::Number(value)) => value,
            _ => unreachable!(),
        }
    }

    pub fn get_string(&self) -> &String {
        match &self.data {
            Some(TokenData::String(ref value)) => value,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Base {
    Decimal,
    Hexadecimal,
    Octal,
    Binary,
}

impl Base {
    pub fn is_valid_digit(self, char: char) -> bool {
        char.is_digit(self.radix())
    }

    pub fn radix(self) -> u32 {
        match self {
            Base::Decimal => 10,
            Base::Hexadecimal => 16,
            Base::Octal => 8,
            Base::Binary => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Int,
    Str,
    Ident,

    Add,
    Sub,
    Mul,
    Div,

    Asgmt,
    Eq,
    Neq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    And,
    Or,

    BitOr,
    BitAnd,
    BitXor,
    BitShl,
    BitShr,

    LeftBrace,
    RightBrace,
    LeftParen,
    RightParen,
    LeftSquare,
    RightSquare,

    Comma,
    Dot,
    Colon,
    Semicolon,

    FnKw,
    StructKw,
    WhileKw,
    VarKw,
    IfKw,
    ElseKw,
    ReturnKw,
}

impl Display for TokenKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenKind::Int => write!(f, "{{int}}"),
            TokenKind::Str => write!(f, "{{string}}"),
            TokenKind::Ident => write!(f, "{{ident}}"),
            TokenKind::Add => write!(f, "'+'"),
            TokenKind::Sub => write!(f, "'-'"),
            TokenKind::Mul => write!(f, "'*'"),
            TokenKind::Div => write!(f, "'/'"),
            TokenKind::Asgmt => write!(f, "'='"),
            TokenKind::Eq => write!(f, "'=='"),
            TokenKind::Neq => write!(f, "'!='"),
            TokenKind::Lt => write!(f, "'<'"),
            TokenKind::LtEq => write!(f, "'<='"),
            TokenKind::Gt => write!(f, "'>'"),
            TokenKind::GtEq => write!(f, "'>='"),
            TokenKind::And => write!(f, "'&&'"),
            TokenKind::Or => write!(f, "'||'"),
            TokenKind::BitOr => write!(f, "'|'"),
            TokenKind::BitAnd => write!(f, "'&'"),
            TokenKind::BitXor => write!(f, "'^'"),
            TokenKind::BitShl => write!(f, "'>>'"),
            TokenKind::BitShr => write!(f, "'<<'"),
            TokenKind::LeftBrace => write!(f, "'{{'"),
            TokenKind::RightBrace => write!(f, "'}}'"),
            TokenKind::LeftParen => write!(f, "'('"),
            TokenKind::RightParen => write!(f, "')'"),
            TokenKind::LeftSquare => write!(f, "'['"),
            TokenKind::RightSquare => write!(f, "']'"),
            TokenKind::Comma => write!(f, "','"),
            TokenKind::Dot => write!(f, "'.'"),
            TokenKind::Colon => write!(f, "':'"),
            TokenKind::Semicolon => write!(f, "';'"),
            TokenKind::FnKw => write!(f, "'fn'"),
            TokenKind::StructKw => write!(f, "'struct'"),
            TokenKind::WhileKw => write!(f, "'while'"),
            TokenKind::VarKw => write!(f, "'var'"),
            TokenKind::IfKw => write!(f, "'if'"),
            TokenKind::ElseKw => write!(f, "'else'"),
            TokenKind::ReturnKw => write!(f, "'return'"),
        }
    }
}
