use super::error::{InvalidLeftSideError, ParserError};
use super::Token;
use super::{Parse, Result, Tokenizer};

use super::Span;

use super::path::Path;
use super::{Block, ElseBranch, Identifier};

#[derive(Debug)]
pub enum Expression {
    Unary(UnaryExpression),
    Binary(BinaryExpression),
    Literal(LiteralExpression),
    Call(CallExpression),
    GetProperty(GetPropertyExpression),
    Assign(AssignExpression),
    SetProperty(SetPropertyExpression),
    MethodCall(MethodCallExpression),
    Path(PathExpression),
    Paren(ParenExpression),
}

impl Expression {
    pub fn span(&self) -> Span {
        match self {
            Expression::Unary(expr) => expr.span,
            Expression::Binary(expr) => expr.span,
            Expression::Literal(expr) => expr.span,
            Expression::Assign(expr) => expr.span,
            Expression::Call(expr) => expr.span,
            Expression::GetProperty(expr) => expr.span,
            Expression::SetProperty(expr) => expr.span,
            Expression::MethodCall(expr) => expr.span,
            Expression::Path(expr) => expr.span,
            Expression::Paren(expr) => expr.span,
        }
    }
}

impl Parse for Expression {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        let lhs = prase_unary(tokenizer)?;

        parse_expression(tokenizer, lhs, Precedence::Any)
    }
}

fn parse_expression(
    tokenizer: &mut Tokenizer,
    mut expr: Expression,
    before: Precedence,
) -> Result<Expression> {
    loop {
        if tokenizer
            .clone()
            .parse::<BinOp>()
            .map_or(false, |op| Precedence::from(&op) >= before)
        {
            let start = tokenizer.get_position();

            let op: BinOp = tokenizer.parse()?;
            let p = Precedence::from(&op);
            let mut rhs = prase_unary(tokenizer)?;

            loop {
                let next = tokenizer
                    .clone()
                    .parse()
                    .map_or(Precedence::Any, |op| Precedence::from(&op));

                if next > p || next == p && p == Precedence::Assign {
                    rhs = parse_expression(tokenizer, rhs, next)?;
                } else {
                    break;
                }
            }

            let span = tokenizer.current_span(start);

            if let BinOp::Assign(op) = op {
                expr = match expr {
                    Expression::Path(path) => Expression::Assign(AssignExpression {
                        path,
                        op,
                        value: Box::new(rhs),
                        span,
                    }),
                    Expression::GetProperty(GetPropertyExpression { base, member, .. }) => {
                        Expression::SetProperty(SetPropertyExpression {
                            base,
                            op,
                            member,
                            value: Box::new(rhs),
                            span,
                        })
                    }

                    _ => return Err(ParserError::InvalidLeftSide(InvalidLeftSideError { span }))?,
                };

                continue;
            }
            expr = Expression::Binary(BinaryExpression {
                op,
                lhs: Box::new(expr),
                rhs: Box::new(rhs),
                span,
            })
        } else {
            break;
        }
    }

    Ok(expr)
}

fn prase_unary(tokenizer: &mut Tokenizer) -> Result<Expression> {
    let start = tokenizer.get_position();

    if peek!(tokenizer, Not | Sub) {
        return Ok(Expression::Unary(UnaryExpression {
            op: tokenizer.parse()?,
            expression: prase_unary(tokenizer).map(Box::new)?,
            span: tokenizer.current_span(start),
        }));
    }

    let mut expr = prase_atomic(tokenizer)?;

    loop {
        let start = expr.span().start;
        if peek!(tokenizer, LParen) {
            expr = Expression::Call(CallExpression {
                path: Box::new(expr),
                args: tokenizer.parse_terminated("(", ",", ")")?,
                span: tokenizer.current_span(start),
            })
        } else if peek!(tokenizer, Dot) {
            tokenizer.skip()?;

            let member: Member = tokenizer.parse()?;

            if let Member::Named(ref method) = member {
                expr = Expression::MethodCall(MethodCallExpression {
                    receiver: Box::new(expr),
                    method: method.clone(),
                    args: tokenizer.parse_terminated("(", ",", ")")?,
                    span: tokenizer.current_span(start),
                });
                continue;
            }

            expr = Expression::GetProperty(GetPropertyExpression {
                base: Box::new(expr),
                member,
                span: tokenizer.current_span(start),
            });
        } else {
            break;
        }
    }
    Ok(expr)
}

fn prase_atomic(tokenizer: &mut Tokenizer) -> Result<Expression> {
    if peek!(tokenizer, String | Int | Float | True | False | Nada) {
        tokenizer.parse().map(Expression::Literal)
    } else if peek!(tokenizer, Ident) {
        tokenizer.parse().map(Expression::Path)
    } else if peek!(tokenizer, LParen) {
        let start = expect!(tokenizer, LParen, "'('").start;
        let expression = tokenizer.parse().map(Box::new)?;

        expect!(tokenizer, RParen, "')'");

        Ok(Expression::Paren(ParenExpression {
            expression,
            span: tokenizer.current_span(start),
        }))
    } else {
        expected_error!(tokenizer, "expression")
    }
}

#[derive(Debug)]
pub struct SetPropertyExpression {
    pub base: Box<Expression>,
    pub op: AssignOp,
    pub member: Member,
    pub value: Box<Expression>,
    pub span: Span,
}

#[derive(Debug)]
pub struct GetPropertyExpression {
    pub base: Box<Expression>,
    pub member: Member,
    pub span: Span,
}

#[derive(Debug)]
pub struct CallExpression {
    pub path: Box<Expression>,
    pub args: Vec<Expression>,
    pub span: Span,
}

#[derive(Debug)]
pub struct MethodCallExpression {
    pub receiver: Box<Expression>,
    pub method: Identifier,
    pub args: Vec<Expression>,
    pub span: Span,
}

#[derive(Debug)]
pub struct PathExpression {
    pub path: Path,
    pub span: Span,
}

impl Parse for PathExpression {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        let start = tokenizer.get_position();

        Ok(Self {
            path: Path::parse_helper(tokenizer, true)?,
            span: tokenizer.current_span(start),
        })
    }
}

#[derive(Debug)]
pub struct AssignExpression {
    pub path: PathExpression,
    pub op: AssignOp,
    pub value: Box<Expression>,
    pub span: Span,
}

#[derive(Debug)]
pub struct BinaryExpression {
    pub op: BinOp,
    pub lhs: Box<Expression>,
    pub rhs: Box<Expression>,
    pub span: Span,
}

#[derive(Debug, Clone, Copy)]
pub enum BinOp {
    Add(Span),
    Sub(Span),
    Mul(Span),
    Div(Span),
    Rem(Span),
    And(Span),
    Or(Span),
    Compare(CompareOp),
    Assign(AssignOp),
}

impl Parse for BinOp {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        let op = match tokenizer.clone().next()? {
            Some(Token::Add(span)) => Self::Add(span),
            Some(Token::Sub(span)) => Self::Sub(span),
            Some(Token::Mul(span)) => Self::Mul(span),
            Some(Token::Div(span)) => Self::Div(span),
            Some(Token::Rem(span)) => Self::Rem(span),
            Some(Token::And(span)) => Self::And(span),
            Some(Token::Or(span)) => Self::Or(span),
            Some(ref op) if compare_op(op).is_some() => Self::Compare(compare_op(op).unwrap()),
            Some(ref op) if assign_op(op).is_some() => Self::Assign(assign_op(op).unwrap()),

            _ => return expected_error!(tokenizer, "operation"),
        };
        tokenizer.skip()?;
        Ok(op)
    }
}

#[derive(Debug, Clone, Copy)]
pub enum CompareOp {
    Eq(Span),
    Neq(Span),
    Gt(Span),
    Geq(Span),
    Lt(Span),
    Leq(Span),
}

fn compare_op(op: &Token) -> Option<CompareOp> {
    Some(match op {
        Token::Eq(span) => CompareOp::Eq(*span),
        Token::Neq(span) => CompareOp::Neq(*span),
        Token::Gt(span) => CompareOp::Gt(*span),
        Token::Geq(span) => CompareOp::Geq(*span),
        Token::Lt(span) => CompareOp::Lt(*span),
        Token::Leq(span) => CompareOp::Leq(*span),
        _ => return None,
    })
}

#[derive(Debug, Clone, Copy)]
pub enum AssignOp {
    Assign(Span),
    AddAssign(Span),
    SubAssign(Span),
    MulAssign(Span),
    DivAssign(Span),
    RemAssign(Span),
}
fn assign_op(op: &Token) -> Option<AssignOp> {
    Some(match op {
        Token::Assign(span) => AssignOp::Assign(*span),
        Token::AddAssign(span) => AssignOp::AddAssign(*span),
        Token::SubAssign(span) => AssignOp::SubAssign(*span),
        Token::MulAssign(span) => AssignOp::MulAssign(*span),
        Token::DivAssign(span) => AssignOp::DivAssign(*span),
        Token::RemAssign(span) => AssignOp::RemAssign(*span),
        _ => return None,
    })
}

#[derive(Debug, Clone, Copy)]
pub enum UnOp {
    Not(Span),
    Negate(Span),
}

impl Parse for UnOp {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        match tokenizer.clone().next()? {
            Some(Token::Not(span)) => {
                tokenizer.skip()?;
                Ok(Self::Not(span))
            }
            Some(Token::Sub(span)) => {
                tokenizer.skip()?;
                Ok(Self::Negate(span))
            }

            _ => expected_error!(tokenizer, "'!' or '-'"),
        }
    }
}

#[derive(Debug)]
pub struct UnaryExpression {
    pub op: UnOp,
    pub expression: Box<Expression>,
    pub span: Span,
}

#[derive(Debug)]
pub struct ParenExpression {
    pub expression: Box<Expression>,
    pub span: Span,
}

#[derive(Debug)]
pub struct LiteralExpression {
    pub value: LitValue,
    pub span: Span,
}

impl Parse for LiteralExpression {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        let start = tokenizer.get_position();

        Ok(LiteralExpression {
            value: tokenizer.parse()?,
            span: tokenizer.current_span(start),
        })
    }
}

#[derive(Debug)]
pub struct IfExpression {
    pub condition: Expression,
    pub then_branch: Block,
    pub else_branch: ElseBranch<IfExpression>,
    pub span: Span,
}

impl Parse for IfExpression {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        let start = expect!(tokenizer, If, "'if'").start;

        Ok(Self {
            condition: tokenizer.parse()?,
            then_branch: tokenizer.parse()?,
            else_branch: tokenizer.parse()?,
            span: tokenizer.current_span(start),
        })
    }
}

#[derive(Debug, Clone)]
pub enum LitValue {
    Int(i64),
    Float(f64),
    Bool(bool),
    String(String),
    Nada,
}

impl Parse for LitValue {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        let value = match tokenizer.clone().next()? {
            Some(Token::String((_, string))) => Self::String(string),
            Some(Token::Int((_, int))) => Self::Int(int),
            Some(Token::Float((_, float))) => Self::Float(float),
            Some(Token::True(_)) => Self::Bool(true),
            Some(Token::False(_)) => Self::Bool(false),
            Some(Token::Nada(_)) => Self::Nada,
            _ => return expected_error!(tokenizer, "literal value"),
        };
        tokenizer.skip()?;

        return Ok(value);
    }
}

#[derive(Debug)]
pub struct Index {
    pub index: usize,
    pub span: Span,
}

#[derive(Debug)]
pub enum Member {
    Named(Identifier),
    Unnamed(Index),
}

impl Parse for Member {
    fn parse(tokenizer: &mut Tokenizer) -> Result<Self> {
        if peek!(tokenizer, Ident) {
            tokenizer.parse().map(Member::Named)
        } else if peek!(tokenizer, Int | Float) {
            let int = tokenizer.number_token(true, None, None);
            if let Token::Int((span, int)) = int {
                Ok(Member::Unnamed(Index {
                    index: int as usize,
                    span,
                }))
            } else {
                unreachable!()
            }
        } else {
            expected_error!(tokenizer, "identifier or index")
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Precedence {
    Any,
    Assign,
    Or,
    And,
    Compare,
    Arithmetic,
    Term,
}

impl PartialEq for Precedence {
    fn eq(&self, other: &Self) -> bool {
        *self as u8 == *other as u8
    }
}

impl PartialOrd for Precedence {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        (*self as u8).partial_cmp(&(*other as u8))
    }
}

impl Precedence {
    pub fn from(op: &BinOp) -> Self {
        match op {
            BinOp::Assign(_) => Self::Assign,
            BinOp::Or(_) => Self::Or,
            BinOp::And(_) => Self::And,
            BinOp::Compare(_) => Self::Compare,
            BinOp::Add(_) | BinOp::Sub(_) => Self::Arithmetic,
            BinOp::Mul(_) | BinOp::Div(_) | BinOp::Rem(_) => Self::Term,
        }
    }
}
