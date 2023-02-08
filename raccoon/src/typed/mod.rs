mod error;
mod ty;
mod typed_node;

use crate::parser::{Node, Span};

pub use error::*;
pub use ty::*;
pub use typed_node::*;

pub(crate) type Result<T> = core::result::Result<T, TypeError>;

pub trait TypeCheck<T: Sized>: Sized {
    fn check(node: &T, checker: &mut TypeChecker) -> Result<Self>;
}

pub(crate) trait VecNode {
    fn check(&self, checker: &mut TypeChecker) -> Result<Vec<TypedNode>>;
}

impl VecNode for Vec<Node> {
    fn check(&self, checker: &mut TypeChecker) -> Result<Vec<TypedNode>> {
        let mut nodes = vec![];

        for node in self.iter() {
            nodes.push(checker.check(node)?)
        }

        Ok(nodes)
    }
}
pub struct Binding {
    pub name: String,
    pub ty: Type,
    pub span: Span,
    pub is_const: bool,
    pub is_fn: bool,
}

pub(crate) struct Scope {
    pub bindings: Vec<Binding>,
}

impl Scope {
    pub fn new() -> Self {
        Scope { bindings: vec![] }
    }

    pub fn find_fn(&self, name: &String) -> Option<&Binding> {
        for binding in self.bindings.iter() {
            if binding.is_fn && &binding.name == name {
                return Some(binding);
            }
        }
        None
    }
}

pub struct TypeChecker<'a> {
    pub(crate) nodes: &'a Vec<Node>,
    pub(crate) scopes: Vec<Scope>,
}

impl<'a> TypeChecker<'a> {
    pub fn new(nodes: &'a Vec<Node>) -> Self {
        Self {
            nodes,
            scopes: vec![],
        }
    }

    #[inline]
    pub(crate) fn scope(&self) -> &Scope {
        self.scopes.last().expect("unexpected empty scope vec")
    }

    pub fn start(&mut self) -> Result<Vec<TypedNode>> {
        self.scopes.push(Scope::new());

        self.nodes.check(self)
    }

    pub fn check<N: Sized, T: TypeCheck<N>>(&mut self, node: &N) -> Result<T> {
        T::check(node, self)
    }
}
