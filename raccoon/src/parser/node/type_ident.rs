use crate::Span;

use super::path::Path;

#[derive(Debug)]
pub enum TypeIdentifier {
    Path(TypePath),
}

#[derive(Debug)]
pub struct TypePath {
    pub path: Path,
    pub span: Span,
}
