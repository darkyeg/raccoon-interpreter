use crate::parser::{path::Path, Identifier, Span};

use super::{NotDefinedError, Result, Type, TypeChecker};

pub struct TypedPath {
    pub segments: Vec<TypedPathSegment>,
    pub ty: Type,
    pub span: Span,
}

impl TypedPath {
    pub fn check_helper(path: &Path, checker: &mut TypeChecker, _expr: bool) -> Result<Self> {
        let first = path.segments.first().expect("first path segment");
        if let Some(binding) = checker.scope().find_fn(&first.ident.string) {
            return Ok(Self {
                segments: vec![TypedPathSegment {
                    ident: first.ident.clone(),
                    ty: binding.ty.clone(),
                    span: first.span,
                }],
                ty: binding.ty.clone(),
                span: path.span,
            });
        }

        return Err(NotDefinedError {
            name: first.ident.string.clone(),
            span: first.span,
        })?;
    }
}
pub struct TypedPathSegment {
    pub ident: Identifier,
    pub ty: Type,
    pub span: Span,
}
