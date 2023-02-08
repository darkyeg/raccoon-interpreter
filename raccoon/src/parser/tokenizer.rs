use std::str::Chars;

use super::error::{LexerError, UnexpectedError};
use crate::parser::{Parse, Position, Result, Span};

#[derive(Debug)]
pub enum Token {
    LParen(Span),      // (
    RParen(Span),      // )
    LBrace(Span),      // {
    RBrace(Span),      // }
    LBracket(Span),    // [
    RBracket(Span),    // ]
    Add(Span),         // +
    Sub(Span),         // -
    Mul(Span),         // *
    Div(Span),         // /
    Rem(Span),         // %
    BitwiseAnd(Span),  // &
    BitwiseOr(Span),   // |
    And(Span),         // &&
    Or(Span),          // ||
    Xor(Span),         // ^
    Not(Span),         // !
    Shl(Span),         // >>
    Shr(Span),         // <<
    Eq(Span),          // ==
    Neq(Span),         // !=
    Lt(Span),          // <
    Leq(Span),         // <=
    Gt(Span),          // >
    Geq(Span),         // >=
    Assign(Span),      // =
    AddAssign(Span),   // +=
    SubAssign(Span),   // -=
    MulAssign(Span),   // *=
    DivAssign(Span),   // /=
    RemAssign(Span),   // %=
    AndAssign(Span),   // &&=
    OrAssign(Span),    // ||=
    XorAssign(Span),   // ^=
    ShlAssign(Span),   // <<=
    ShrAssign(Span),   // >>=
    Comma(Span),       // ,
    Semicolon(Span),   // ;
    Dot(Span),         // .
    Colon(Span),       // :
    DoubleColon(Span), // ::

    //Literal.
    Ident((Span, String)),
    String((Span, String)),
    Int((Span, i64)),
    Float((Span, f64)),

    // Keywords.
    Let(Span),
    If(Span),
    Else(Span),
    Fn(Span),
    True(Span),
    False(Span),
    Nada(Span),
}

impl Token {
    pub fn span(&self) -> Span {
        match self {
            Token::LParen(span) => *span,
            Token::RParen(span) => *span,
            Token::LBrace(span) => *span,
            Token::RBrace(span) => *span,
            Token::LBracket(span) => *span,
            Token::RBracket(span) => *span,
            Token::Add(span) => *span,
            Token::Sub(span) => *span,
            Token::Mul(span) => *span,
            Token::Div(span) => *span,
            Token::Rem(span) => *span,
            Token::And(span) => *span,
            Token::Or(span) => *span,
            Token::BitwiseAnd(span) => *span,
            Token::BitwiseOr(span) => *span,
            Token::Xor(span) => *span,
            Token::Not(span) => *span,
            Token::Shl(span) => *span,
            Token::Shr(span) => *span,
            Token::Eq(span) => *span,
            Token::Neq(span) => *span,
            Token::Lt(span) => *span,
            Token::Leq(span) => *span,
            Token::Gt(span) => *span,
            Token::Geq(span) => *span,
            Token::Assign(span) => *span,
            Token::AddAssign(span) => *span,
            Token::SubAssign(span) => *span,
            Token::MulAssign(span) => *span,
            Token::DivAssign(span) => *span,
            Token::RemAssign(span) => *span,
            Token::AndAssign(span) => *span,
            Token::OrAssign(span) => *span,
            Token::XorAssign(span) => *span,
            Token::ShlAssign(span) => *span,
            Token::ShrAssign(span) => *span,
            Token::Comma(span) => *span,
            Token::Semicolon(span) => *span,
            Token::Dot(span) => *span,
            Token::Colon(span) => *span,
            Token::DoubleColon(span) => *span,

            // Literal.
            Token::Ident((span, _)) => *span,
            Token::String((span, _)) => *span,
            Token::Int((span, _)) => *span,
            Token::Float((span, _)) => *span,

            // Keywords
            Token::Let(span) => *span,
            Token::Fn(span) => *span,
            Token::If(span) => *span,
            Token::Else(span) => *span,
            Token::True(span) => *span,
            Token::False(span) => *span,
            Token::Nada(span) => *span,
        }
    }
}

impl ToString for Token {
    fn to_string(&self) -> String {
        match self {
            Token::LParen(_) => "(",
            Token::RParen(_) => ")",
            Token::LBrace(_) => "{",
            Token::RBrace(_) => "}",
            Token::LBracket(_) => "[",
            Token::RBracket(_) => "]",
            Token::Add(_) => "+",
            Token::Sub(_) => "-",
            Token::Mul(_) => "*",
            Token::Div(_) => "/",
            Token::Rem(_) => "%",
            Token::And(_) => "&&",
            Token::Or(_) => "||",
            Token::BitwiseAnd(_) => "&",
            Token::BitwiseOr(_) => "|",
            Token::Xor(_) => "^",
            Token::Not(_) => "!",
            Token::Shl(_) => "<<",
            Token::Shr(_) => ">>",
            Token::Eq(_) => "==",
            Token::Neq(_) => "!=",
            Token::Lt(_) => "<",
            Token::Leq(_) => "<=",
            Token::Gt(_) => ">",
            Token::Geq(_) => ">=",
            Token::Assign(_) => "=",
            Token::AddAssign(_) => "+=",
            Token::SubAssign(_) => "-=",
            Token::MulAssign(_) => "*=",
            Token::DivAssign(_) => "/=",
            Token::RemAssign(_) => "%=",
            Token::AndAssign(_) => "&&=",
            Token::OrAssign(_) => "||=",
            Token::XorAssign(_) => "^=",
            Token::ShlAssign(_) => "<<=",
            Token::ShrAssign(_) => ">>=",
            Token::Comma(_) => ",",
            Token::Semicolon(_) => ";",
            Token::Dot(_) => ".",
            Token::Colon(_) => ":",
            Token::DoubleColon(_) => "::",

            // Literal.
            Token::Ident((_, ident)) => return ident.clone(),
            Token::String((_, string)) => return format!("\"{string}\""),
            Token::Int((_, int)) => return int.to_string(),
            Token::Float((_, float)) => return float.to_string(),

            // Keywords.
            Token::Let(_) => "let",
            Token::Fn(_) => "fn",
            Token::If(_) => "if",
            Token::Else(_) => "else",
            Token::True(_) => "true",
            Token::False(_) => "false",
            Token::Nada(_) => "nada",
        }
        .to_string()
    }
}
#[derive(Debug, Clone)]
pub struct Cursor<'a> {
    pub chars: Chars<'a>,
    pub column: usize,
    pub line: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(code: &'a str) -> Self {
        Cursor {
            chars: code.chars(),
            column: 0,
            line: 1,
        }
    }
}

impl<'a> Cursor<'a> {
    pub fn next(&mut self) -> Option<char> {
        let char = self.chars.next();
        self.column += 1;

        match char {
            Some(char) if char == '\n' => {
                self.line += 1;
                self.column = 0;
            }
            _ => (),
        }
        return char;
    }

    pub fn peek(&self, c: char) -> bool {
        matches!(self.clone().next(), Some(n) if n == c)
    }
    pub fn restore(&mut self, backup: Cursor<'a>) {
        *self = backup;
    }

    pub fn skip(&mut self) -> &mut Self {
        self.next();
        self
    }
}

#[derive(Clone)]
pub struct Tokenizer<'a> {
    pub cursor: Cursor<'a>,
}

impl<'a> Tokenizer<'a> {
    pub fn new(code: &'a str) -> Self {
        Self {
            cursor: Cursor::new(code),
        }
    }
}

impl<'a> Tokenizer<'a> {
    #[inline]
    pub fn get_position(&self) -> Position {
        Position {
            line: self.cursor.line,
            column: self.cursor.column,
        }
    }

    #[inline]
    pub fn end_span(&self) -> Span {
        let pos = self.get_position();
        Span {
            start: pos,
            end: pos,
        }
    }

    #[inline]
    pub fn current_span(&self, start: Position) -> Span {
        Span {
            start,
            end: self.get_position(),
        }
    }

    pub fn next(&mut self) -> Result<Option<Token>> {
        let start = self.get_position();
        if let Some(str) = self.cursor.next() {
            macro_rules! token {
                ( $Name:ident) => {
                    Token::$Name(self.current_span(start))
                };
            }

            macro_rules! if_cond {
                ($char:expr,$if:expr, $else:expr) => {
                    if self.cursor.peek($char) {
                        self.cursor.skip();
                        $if
                    } else {
                        $else
                    }
                };
            }

            macro_rules! invalid {
                ($char:expr) => {
                    Err(LexerError::Unexpected(UnexpectedError {
                        token: Some($char.to_string()),
                        span: self.current_span(start),
                    }))?
                };
            }
            return Ok(Some(match str {
                '=' => if_cond!('=', token!(Eq), token!(Assign)),
                '!' => if_cond!('=', token!(Neq), token!(Not)),
                '+' => if_cond!('=', token!(AddAssign), token!(Add)),
                '-' => if_cond!('=', token!(SubAssign), token!(Sub)),
                '*' => if_cond!('=', token!(MulAssign), token!(Mul)),
                '^' => if_cond!('=', token!(XorAssign), token!(Xor)),
                '%' => if_cond!('=', token!(RemAssign), token!(Rem)),
                ':' => if_cond!(':', token!(DoubleColon), token!(Colon)),

                '/' => if_cond!(
                    '/',
                    return self.skip_inline_comment(),
                    if_cond!(
                        '*',
                        return self.skip_block_comment(),
                        if_cond!('=', token!(DivAssign), token!(Div))
                    )
                ),
                '&' => if_cond!(
                    '&',
                    if_cond!('=', token!(AndAssign), token!(And)),
                    token!(BitwiseAnd)
                ),
                '|' => if_cond!(
                    '|',
                    if_cond!('=', token!(OrAssign), token!(Or)),
                    token!(BitwiseOr)
                ),
                ',' => token!(Comma),
                ';' => token!(Semicolon),
                '.' => token!(Dot),
                '(' => token!(LParen),
                ')' => token!(RParen),
                '{' => token!(LBrace),
                '}' => token!(RBrace),
                '[' => token!(LBracket),
                ']' => token!(RBracket),
                '<' => if_cond!(
                    '<',
                    if_cond!('=', token!(ShlAssign), token!(Shl)),
                    token!(Lt)
                ),
                '>' => if_cond!(
                    '>',
                    if_cond!('=', token!(ShrAssign), token!(Shr)),
                    token!(Gt)
                ),

                '"' => self.string_token(start)?,
                char if char.is_whitespace() => return self.next(),
                char if char.is_alphabetic() || char == '_' => self.ident_token(char, start),
                char if char.is_digit(10) => self.number_token(false, Some(start), Some(char)),

                unexpected => {
                    return invalid!(unexpected);
                }
            }));
        }

        return Ok(None);
    }

    fn skip_block_comment(&mut self) -> Result<Option<Token>> {
        while let Some(char) = self.cursor.next() {
            if char == '*' && self.cursor.peek('/') {
                self.cursor.skip();
                break;
            }
        }
        self.next()
    }

    fn skip_inline_comment(&mut self) -> Result<Option<Token>> {
        while let Some(char) = self.cursor.next() {
            if char == '\n' {
                break;
            }
        }
        self.next()
    }

    fn string_token(&mut self, start: Position) -> Result<Token> {
        let mut string = '"'.to_string();
        let mut ended = false;
        while let Some(char) = self.cursor.next() {
            string.push(char);

            if char == '"' {
                ended = true;
                break;
            }
        }

        if !ended {
            return Err(LexerError::Unexpected(UnexpectedError {
                token: None,
                span: self.current_span(start),
            }))?;
        }

        return Ok(Token::String((self.current_span(start), string)));
    }

    fn ident_token(&mut self, first: char, start: Position) -> Token {
        let backup = self.cursor.clone();

        macro_rules! if_cond {
            ($char:expr,$if:expr) => {
                if matches!(self.cursor.next(), Some(c) if c == $char) {
                    $if
                } else {
                    self.cursor.restore(backup);
                }
            };

            ($char:expr,$if:expr, $else:expr) => {
                let backup = self.cursor.clone();
                if matches!(self.cursor.next(), Some(c) if c == $char) {
                    $if
                } else {
                    self.cursor.restore(backup);
                    $else
                }
            };
            (final $char:expr, $if:expr) => {
                if matches!(self.cursor.next(), Some(c) if c == $char)
                &&
                match self.cursor.next() {
                    Some(c) if c.is_whitespace() || (!c.is_digit(10) && !c.is_alphabetic()) => true,
                    None => true,
                    _ => false
                }
                     {
                    $if
                } else {
                    self.cursor.restore(backup);
                }
            };

            (final $char:expr, $if:expr, $else:expr) => {
                if matches!(self.cursor.clone().next(), Some(c) if c == $char)  && match self.cursor.clone().next() {
                    Some(c) if c.is_whitespace() || (!c.is_digit(10) && !c.is_alphabetic()) => true,
                    None => true,
                    _ => false
                }
                    {
                    self.cursor.skip();
                    $if
                } else {
                    $else
                }
            };
        }

        macro_rules! token {
            ( $Name:ident) => {
                Token::$Name(self.current_span(start))
            };
        }

        // Keywords
        match first {
            'i' => if_cond!(final 'f', return token!(If)),
            'e' => if_cond!('l', if_cond!('s', if_cond!(final 'e', return token!(Else)))),
            'l' => if_cond!('e', if_cond!(final 't', return token!(Let))),
            't' => if_cond!('r', if_cond!('u', if_cond!(final 'e', return token!(True)))),
            // fn/false
            'f' => {
                if_cond!(final 'n', return token!(Fn), if_cond!('a', if_cond!('l', if_cond!('s', if_cond!(final 'e', return token!(False))))))
            }
            'n' => if_cond!('a', if_cond!('d', if_cond!(final 'a', return token!(Nada)))),
            _ => (),
        }
        let mut string = first.to_string();
        while let Some(char) = self.cursor.clone().next() {
            if !char.is_alphabetic() && !char.is_digit(10) && char != '_' {
                break;
            }

            self.cursor.skip();
            string.push(char);
        }

        Token::Ident((self.current_span(start), string))
    }

    pub fn number_token(
        &mut self,
        just_int: bool,
        start: Option<Position>,
        first: Option<char>,
    ) -> Token {
        let mut string = first.map_or(String::new(), |c| c.to_string());
        let start = start.map_or(self.get_position(), |f| f);

        let mut is_float = false;
        while let Some(char) = self.cursor.clone().next() {
            if char == '.' {
                if !is_float && !just_int {
                    is_float = true;
                } else {
                    break;
                }
            } else if !char.is_digit(10) {
                break;
            }

            self.cursor.skip();
            string.push(char);
        }

        let span = self.current_span(start);

        if is_float {
            Token::Float((
                span,
                string.parse().expect("expected float, found error :)"),
            ))
        } else {
            Token::Int((span, string.parse().expect("expected int, found error :)")))
        }
    }

    pub fn backup(&self) -> Cursor<'a> {
        self.cursor.clone()
    }

    pub fn skip(&mut self) -> Result<&mut Self> {
        self.next()?;
        Ok(self)
    }
    pub fn restore(&mut self, backup: Cursor<'a>) {
        self.cursor.restore(backup);
    }

    pub fn parse<P: Parse>(&mut self) -> Result<P> {
        P::parse(self)
    }

    pub fn parse_terminated<P: Parse>(
        &mut self,
        start: &str,
        separator: &str,
        end: &str,
    ) -> Result<Vec<P>> {
        if !matches!(self.next()?, Some(t) if t.to_string() == start) {
            return expected_error!(self, start);
        };

        let mut result = vec![];
        let mut ended = false;
        while let Some(token) = self.clone().next()? {
            if token.to_string() == end {
                self.skip()?;
                ended = true;
                break;
            }

            result.push(self.parse()?);

            if matches!(self.clone().next()?, Some(t) if t.to_string() == end) {
                self.skip()?;
                ended = true;
                break;
            }

            if !matches!(self.next()?, Some(t) if t.to_string() == separator) {
                return expected_error!(self, separator);
            }
        }

        if !ended {
            return expected_error!(self, end);
        }

        Ok(result)
    }
}

#[cfg(test)]
mod test {
    use super::Result;

    use super::Tokenizer;

    fn test_code() -> &'static str {
        stringify!(
            let a = "5";
            a += false && true || nada;

            fn a(a: int): int {}
        )
    }

    #[test]
    fn tokens() -> Result<()> {
        let mut tokenizer = Tokenizer::new(test_code());

        while let Some(token) = tokenizer.next()? {
            println!("{:#?}", token);
        }

        Ok(())
    }
}
