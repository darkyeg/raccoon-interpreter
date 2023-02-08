#[macro_use]
pub mod macros;

mod expression;
pub mod path;
mod type_ident;

use std::fmt::Debug;

pub use super::error;
pub use expression::*;
pub use type_ident::*;

use super::{tokenizer::Token, Parse, Result, Span, Tokenizer};

#[derive(Debug)]
pub enum Node {
    Variable(Variable),
    Block(Block),
    IfStatement(IfStatement),
    Expression(Expression),
}

impl Parse for Node {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        use Node::*;
        match tokenizer.clone().next()? {
            Some(Token::If(_)) => tokenizer.parse().map(IfStatement),
            Some(Token::Let(_)) => tokenizer.parse().map(Variable),
            Some(Token::RBrace(_)) => tokenizer.parse().map(Block),
            _ => {
                let expr = tokenizer.parse().map(Expression)?;
                expect!(tokenizer, Semicolon, "';'");
                Ok(expr)
            }
        }
    }
}

#[derive(Debug)]
pub struct Block {
    pub nodes: Vec<Box<Node>>,
    pub span: Span,
}

impl Parse for Block {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        let start = expect!(tokenizer, LBrace, "'{'").start;
        let mut nodes = vec![];
        while let Some(token) = tokenizer.clone().next()? {
            if let Token::RBrace(_) = token {
                break;
            }

            nodes.push(tokenizer.parse()?);
        }

        expect!(tokenizer, RBrace, "end of block '{'");

        Ok(Self {
            nodes,
            span: tokenizer.current_span(start),
        })
    }
}

#[derive(Debug)]
pub struct IfStatement {
    pub condition: Expression,
    pub then_branch: Block,

    pub else_branch: Option<ElseBranch>,
    pub span: Span,
}

impl Parse for IfStatement {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        let start = expect!(tokenizer, If, "'if'").start;

        let condition = tokenizer.parse()?;
        let then_branch = tokenizer.parse()?;

        let mut else_branch = None;

        if peek!(tokenizer, Else) {
            else_branch = tokenizer.parse().map(Some)?;
        }

        Ok(Self {
            condition,
            then_branch,
            else_branch,
            span: tokenizer.current_span(start),
        })
    }
}

#[derive(Debug)]
pub struct Variable {
    pub ident: Identifier,
    // pub value: Option<Expression>,
    pub value: Expression,
    pub span: Span,
}

impl Parse for Variable {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        let start = expect!(tokenizer, Let, "'let'").start;

        let ident = tokenizer.parse()?;
        // let mut value = None;

        // if peek!(tokenizer, Assign) {
        //     tokenizer.skip()?;
        //     value = tokenizer.parse().map(Some)?;
        // }

        expect!(tokenizer, Eq, "'='");

        let value = tokenizer.parse()?;

        expect!(tokenizer, Semicolon, "';'");

        Ok(Self {
            ident,
            value,
            span: tokenizer.current_span(start),
        })
    }
}

impl<T: Parse> Parse for Box<T> {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        T::parse(tokenizer).map(Box::new)
    }
}

#[derive(Debug)]
pub enum ElseBranch<T: Parse = IfStatement> {
    If(Box<T>),
    Block(Block),
}

impl<T: Parse> Parse for ElseBranch<T> {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        match tokenizer.clone().next()? {
            Some(Token::If(_)) => tokenizer.parse().map(Self::If),
            Some(Token::RBrace(_)) => tokenizer.parse().map(Self::Block),
            _ => expected_error!(tokenizer, "else branch"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Identifier {
    pub string: String,
    pub span: Span,
}

impl Parse for Identifier {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        let (span, string) = expect!(tokenizer, Ident, "identifier");

        Ok(Self { string, span })
    }
}
