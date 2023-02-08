use std::fmt::Debug;

use super::{Parse, Result, Span, Tokenizer};

use super::{Identifier, TypeIdentifier};

#[derive(Debug)]
pub struct Path {
    pub segments: Vec<PathSegment>,
    pub span: Span,
}

impl Path {
    pub(crate) fn parse_helper(tokenizer: &mut Tokenizer, expr_style: bool) -> Result<Self> {
        let start = tokenizer.get_position();
        let mut segments = vec![];
        segments.push(PathSegment::parse_helper(tokenizer, expr_style)?);

        while peek!(tokenizer, DoubleColon) {
            tokenizer.skip()?;
            segments.push(PathSegment::parse_helper(tokenizer, expr_style)?);
        }
        Ok(Self {
            segments,
            span: tokenizer.current_span(start),
        })
    }
}

impl Parse for Path {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        Path::parse_helper(tokenizer, true)
    }
}

#[derive(Debug)]
pub struct PathSegment {
    pub ident: Identifier,
    pub arguments: Option<Vec<TypeIdentifier>>,
    pub span: Span,
}

impl PathSegment {
    fn from(ident: Identifier) -> Self {
        Self {
            span: ident.span,
            ident,
            arguments: None,
        }
    }
    fn parse_helper(tokenizer: &mut Tokenizer, _expr_style: bool) -> Result<Self> {
        tokenizer.parse().map(PathSegment::from)
    }
}

impl Parse for PathSegment {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        PathSegment::parse_helper(tokenizer, true)
    }
}
