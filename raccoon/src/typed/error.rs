use crate::parser::{BinOp, Span};

use crate::Type;

#[derive(Debug)]
pub enum TypeError {
    BadUnary(BadUnaryError),
    InvalidOp(InvalidOpError),
    NameSpace(NamespaceError),
    NotDefined(NotDefinedError),
}

impl From<NotDefinedError> for TypeError {
    fn from(e: NotDefinedError) -> Self {
        Self::NotDefined(e)
    }
}

impl From<NamespaceError> for TypeError {
    fn from(e: NamespaceError) -> Self {
        Self::NameSpace(e)
    }
}

impl From<BadUnaryError> for TypeError {
    fn from(e: BadUnaryError) -> Self {
        Self::BadUnary(e)
    }
}

impl From<InvalidOpError> for TypeError {
    fn from(e: InvalidOpError) -> Self {
        Self::InvalidOp(e)
    }
}

#[derive(Debug)]
pub struct InvalidOpError {
    pub lhs: Type,
    pub op: BinOp,
    pub rhs: Type,
    pub span: Span,
}

#[derive(Debug)]
pub struct BadUnaryError {
    pub ty: Type,
    pub span: Span,
}

#[derive(Debug)]
pub struct NamespaceError {
    pub name: String,
    pub ty: Type,
    pub span: Span,
    pub span2: Span,
}

#[derive(Debug)]
pub struct NotDefinedError {
    pub name: String,
    pub span: Span,
}
