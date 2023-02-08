#[macro_use]
mod macros;
mod path;

mod expression;

pub use super::*;
pub use expression::*;

use crate::parser::{Identifier, Node, Span, Variable};

pub enum TypedNode {
    Variable(TypedVariable),
    Expression(TypedExpression),
}

impl TypeCheck<Node> for TypedNode {
    fn check(node: &Node, checker: &mut TypeChecker) -> Result<Self> {
        match node {
            Node::Expression(expr) => checker.check(expr).map(Self::Expression),
            Node::Variable(var) => checker.check(var).map(Self::Variable),
            Node::Block(_) => todo!(),
            Node::IfStatement(_) => todo!(),
        }
    }
}

pub struct TypedVariable {
    pub ident: Identifier,
    pub expression: Box<TypedExpression>,
    pub ty: Type,
    pub span: Span,
}

impl TypeCheck<Variable> for TypedVariable {
    fn check(node: &Variable, checker: &mut TypeChecker) -> Result<Self> {
        let ident = node.ident.clone();

        if let Some(binding) = checker.scope().find_fn(&ident.string) {
            return Err(NamespaceError {
                name: ident.string,
                span: node.span,
                span2: binding.span,
                ty: binding.ty.clone(),
            })?;
        }

        let expression: TypedExpression = checker.check(&node.value)?;

        Ok(Self {
            ident,
            ty: expression.ty().clone(),
            expression: Box::new(expression),
            span: node.span,
        })
    }
}
