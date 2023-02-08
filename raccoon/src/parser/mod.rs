#[macro_use]
pub mod node;

pub mod error;
pub mod tokenizer;

use error::SyntaxError;
pub use node::*;

pub use tokenizer::Tokenizer;

use core::result::Result as StdResult;

pub(crate) type Result<T> = StdResult<T, SyntaxError>;

#[derive(Debug, Clone, Copy)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct Span {
    pub start: Position,
    pub end: Position,
}

pub trait Parse: Sized {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self>;
}

pub fn parse(tokenizer: &mut Tokenizer) -> Result<Vec<Node>> {
    let mut nodes = vec![];
    while let Some(_) = tokenizer.clone().next()? {
        nodes.push(tokenizer.parse()?);
    }

    Ok(nodes)
}

#[cfg(test)]
mod test {
    use super::{node::Node, Result, Tokenizer};

    fn parse(code: &str) -> Result<Vec<Node>> {
        let mut tokenizer = Tokenizer::new(code);

        super::parse(&mut tokenizer)
    }

    #[test]
    fn test_one() -> Result<()> {
        let code = stringify!(
            A::B::C().1.b() += 6;
        );
        println!("{:#?}", parse(code)?);

        Ok(())
    }
}
