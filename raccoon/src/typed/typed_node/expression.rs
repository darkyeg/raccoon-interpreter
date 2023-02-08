use std::ops::Deref;

use crate::parser::{
    BinOp, BinaryExpression, CompareOp, Expression, LitValue, LiteralExpression, PathExpression,
    Span, UnOp, UnaryExpression,
};

use crate::typed::{BadUnaryError, InvalidOpError, Result, Type, TypeCheck, TypeChecker};

use super::path::TypedPath;

pub enum TypedExpression {
    Binary(TypedBinary),
    Unary(TypedUnary),
    Path(TypedPathExpression),
    Literal(TypedLiteral),
}

impl TypedExpression {
    pub fn ty(&self) -> &Type {
        match self {
            TypedExpression::Literal(e) => &e.ty,
            TypedExpression::Unary(e) => &e.ty,
            TypedExpression::Path(e) => &e.ty,
            TypedExpression::Binary(e) => &e.ty,
        }
    }
}

impl TypeCheck<Expression> for TypedExpression {
    fn check(node: &Expression, checker: &mut crate::TypeChecker) -> Result<Self> {
        match node {
            Expression::Literal(e) => checker.check(e).map(Self::Literal),
            Expression::Unary(e) => checker.check(e).map(Self::Unary),
            Expression::Binary(e) => checker.check(e).map(Self::Binary),
            Expression::Call(_) => todo!(),
            Expression::GetProperty(_) => todo!(),
            Expression::MethodCall(_) => todo!(),
            Expression::Path(e) => checker.check(e).map(Self::Path),
            Expression::Paren(_) => todo!(),
            Expression::Assign(_) => todo!(),
            Expression::SetProperty(_) => todo!(),
        }
    }
}
pub struct TypedPathExpression {
    pub path: TypedPath,
    pub ty: Type,
    pub span: Span,
}

impl TypeCheck<PathExpression> for TypedPathExpression {
    fn check(node: &PathExpression, checker: &mut TypeChecker) -> Result<Self> {
        let path = TypedPath::check_helper(&node.path, checker, true)?;

        Ok(Self {
            ty: path.ty.clone(),
            path,
            span: node.span,
        })
    }
}

pub struct TypedBinary {
    pub lhs: Box<TypedExpression>,
    pub op: BinOp,
    pub rhs: Box<TypedExpression>,
    pub ty: Type,
    pub span: Span,
}

impl TypeCheck<BinaryExpression> for TypedBinary {
    fn check(node: &BinaryExpression, checker: &mut TypeChecker) -> Result<Self> {
        let lhs: TypedExpression = checker.check(node.lhs.deref())?;
        let rhs: TypedExpression = checker.check(node.rhs.deref())?;
        let lhs_type = lhs.ty();
        let rhs_type = rhs.ty();

        macro_rules! invalid {
            () => {
                return Err(InvalidOpError {
                    lhs: lhs_type.clone(),
                    op: node.op,
                    rhs: rhs_type.clone(),
                    span: node.span,
                })?
            };
        }
        let ty = match node.op {
            BinOp::Add(_) => match (lhs_type, rhs_type) {
                (Type::Int, Type::Int) => Type::Int,
                (Type::Float, Type::Float)
                | (Type::Float, Type::Int)
                | (Type::Int, Type::Float) => Type::Float,
                (Type::String, Type::String) => Type::String,
                _ => invalid!(),
            },

            BinOp::Sub(_) | BinOp::Mul(_) => match (lhs_type, rhs_type) {
                (Type::Int, Type::Int) => Type::Int,
                (Type::Float, Type::Float)
                | (Type::Float, Type::Int)
                | (Type::Int, Type::Float) => Type::Float,
                _ => invalid!(),
            },

            BinOp::Div(_) | BinOp::Rem(_) => match (lhs_type, rhs_type) {
                (Type::Int, Type::Int)
                | (Type::Float, Type::Float)
                | (Type::Float, Type::Int)
                | (Type::Int, Type::Float) => Type::Float,
                _ => invalid!(),
            },

            BinOp::And(_) | BinOp::Or(_) => Type::Bool,

            BinOp::Compare(ref op) => match op {
                CompareOp::Neq(_) | CompareOp::Eq(_) => Type::Bool,
                _ => match (lhs_type, rhs_type) {
                    (Type::Int, Type::Int)
                    | (Type::Float, Type::Float)
                    | (Type::Float, Type::Int)
                    | (Type::Int, Type::Float)
                    | (Type::String, Type::String) => Type::Bool,
                    _ => invalid!(),
                },
            },

            BinOp::Assign(_) => {
                unreachable!("Assign in AssignExpression and SetPropertyExpression")
            }
        };

        Ok(Self {
            lhs: Box::new(lhs),
            op: node.op,
            rhs: Box::new(rhs),
            span: node.span,
            ty,
        })
    }
}

pub struct TypedUnary {
    pub op: UnOp,
    pub expression: Box<TypedExpression>,
    pub ty: Type,
    pub span: Span,
}

impl TypeCheck<UnaryExpression> for TypedUnary {
    fn check(node: &UnaryExpression, checker: &mut crate::TypeChecker) -> Result<Self> {
        let expression: TypedExpression = checker.check(node.expression.as_ref())?;
        let ty = match node.op {
            UnOp::Not(_) => Type::Bool,
            UnOp::Negate(_) => {
                let ty = expression.ty();
                if !type_is!(ty, Int | Float) {
                    return Err(BadUnaryError {
                        ty: ty.clone(),
                        span: node.span,
                    })?;
                }
                ty.clone()
            }
        };

        Ok(Self {
            op: node.op,
            expression: Box::new(expression),
            ty,
            span: node.span,
        })
    }
}

pub struct TypedLiteral {
    pub ty: Type,
    pub val: LitValue,
    pub span: Span,
}

impl TypeCheck<LiteralExpression> for TypedLiteral {
    fn check(node: &LiteralExpression, _: &mut TypeChecker) -> Result<Self> {
        let ty = match node.value {
            LitValue::Int(_) => Type::Int,
            LitValue::Float(_) => Type::Float,
            LitValue::Bool(_) => Type::Bool,
            LitValue::String(_) => Type::String,
            LitValue::Nada => Type::Nada,
        };

        Ok(Self {
            ty,
            val: node.value.clone(),
            span: node.span,
        })
    }
}
