use super::Span;

#[derive(Debug)]
pub enum SyntaxError {
    Lexer(LexerError),
    Parser(ParserError),
}

impl From<LexerError> for SyntaxError {
    fn from(value: LexerError) -> Self {
        Self::Lexer(value)
    }
}

impl From<ParserError> for SyntaxError {
    fn from(value: ParserError) -> Self {
        Self::Parser(value)
    }
}

#[derive(Debug)]
pub enum LexerError {
    Unexpected(UnexpectedError),
}

impl From<UnexpectedError> for LexerError {
    fn from(value: UnexpectedError) -> Self {
        Self::Unexpected(value)
    }
}

#[derive(Debug)]
pub enum ParserError {
    Expected(ExpectedError),
    InvalidLeftSide(InvalidLeftSideError),
}

impl From<InvalidLeftSideError> for ParserError {
    fn from(value: InvalidLeftSideError) -> Self {
        Self::InvalidLeftSide(value)
    }
}

impl From<ExpectedError> for ParserError {
    fn from(value: ExpectedError) -> Self {
        Self::Expected(value)
    }
}

#[derive(Debug)]
pub struct InvalidLeftSideError {
    pub span: Span,
}

#[derive(Debug)]
pub struct ExpectedError {
    pub expected: String,
    pub found: Option<String>,
    pub span: Span,
}

#[derive(Debug)]
pub struct UnexpectedError {
    pub token: Option<String>,
    pub span: Span,
}
