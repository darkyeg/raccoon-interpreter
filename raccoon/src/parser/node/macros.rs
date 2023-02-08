macro_rules! expect {

    ($tokenizer:ident, $Token:ident, $error:literal) => {
        match $tokenizer.next()? {
            Some($crate::tokenizer::Token::$Token(token)) => token,
            Some(any) => {
                return Err($crate::error::ParserError::Expected($crate::error::ExpectedError {

                    expected: $error.to_string(),
                    found: Some(any.to_string()),
                    span: any.span(),
                })
                )?
            }

            None => {
                return Err($crate::error::ParserError::Expected($crate::error::ExpectedError {

                    expected: $error.to_string(),
                    found: None,
                    span: $tokenizer.end_span(),
                })
                )?
            }
        }
    };

    ($tokenizer:ident, $(|)? $( $Token:ident )|+, $error:literal) => {
        match $tokenizer.next()? {
            $(Some($crate::tokenizer::Token::$Token($crate::tokens::$Token { span })))|+ => span,
            Some(any) => {
                return Err(
                    $crate::error::ParserError::Expected($crate::error::ExpectedError {
                    expected: $error.to_string(),
                    found: Some(any.to_string()),
                    span: any.span(),
                })
                )?
            }

            None => {
                return Err(
                    $crate::error::ParserError::Expected($crate::error::ExpectedError {
                    expected: $error.to_string(),
                    found: None,
                    span: $tokenizer.end_span(),
                })
                )?
            }
        }
    };


}

macro_rules! expected_error {
    ($tokenizer:ident, $error:expr) => {
        match $tokenizer.next()? {
            Some(any) => Err($crate::error::ParserError::Expected(
                $crate::error::ExpectedError {
                    expected: $error.to_string(),
                    found: Some(any.to_string()),
                    span: any.span(),
                },
            ))?,

            None => Err($crate::error::ParserError::Expected(
                $crate::error::ExpectedError {
                    expected: $error.to_string(),
                    found: None,
                    span: $tokenizer.end_span(),
                },
            ))?,
        }
    };
}

macro_rules! peek {
    ($tokenizer:ident, $(|)? $( $Token:ident )|+) => {
        match $tokenizer.clone().next()? {
            $(Some($crate::tokenizer::Token::$Token(_)))|+ => true,
            _ => false,
        }
    };
}
