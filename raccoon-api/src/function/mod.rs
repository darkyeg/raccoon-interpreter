use std::collections::HashMap;

use proc_macro2::{Ident, Span};
use syn::{
    parenthesized,
    parse::{Parse, ParseStream, Parser},
};

pub type Args = HashMap<String, String>;

pub fn parse_parameters(
    fun: &syn::ItemFn,
    args: &mut Args,
    ctx: bool,
) -> syn::Result<Vec<Parameter>> {
    let sig = &fun.sig;
    let params = match args.get("parameters") {
        Some(str) => {
            let input = str.parse()?;
            fn parse(input: ParseStream) -> syn::Result<Vec<Parameter>> {
                let content;
                parenthesized!(content in input);
                let params = content.parse_terminated::<_, syn::token::Comma>(Parameter::parse)?;
                Ok(params.into_iter().collect())
            }

            Parser::parse2(parse, input)?
        }
        _ => vec![],
    };

    if sig.inputs.len() < 1 && ctx {
        return Err(syn::Error::new(
            Span::call_site(),
            "The first parameter of the function must be of type `CallContext`.\n\
            If you don't want to include it, you can remove the attribute `ctx` to `#[rapi(...)]`",
        ));
    }

    let actual_params = if ctx {
        sig.inputs.len() - 1
    } else {
        sig.inputs.len()
    };

    let expected_params = params.len();

    if expected_params > actual_params {
        let missing_params: Vec<String> = params[actual_params..]
            .iter()
            .map(|p| p.to_string())
            .collect();

        return Err(syn::Error::new(
            Span::call_site(),
            if !ctx || (expected_params - actual_params) > 1 {
                format!(
                    "Please add the missing parameter(s) ({}) to the function call.",
                    missing_params.join(", ")
                )
            } else {
                format!(
                    "There missing parameter in the function call.\n\
                    Maybe you forgot to write the parameter `ctx: CallContext` in the function call. If you don't want to include it, you can remove the attribute `ctx` from `#[rapi(...)]`.",

                )
            },
        ));
    }

    if expected_params < actual_params {
        return Err(syn::Error::new(
            Span::call_site(),
            if args.get("parameters").is_some() {
                format!(
                    "Too many parameters passed to the function. Expected {}, but received {}.",
                    expected_params, actual_params
                )
            } else {
                format!(
                "It appears that the `parameters` attribute is missing.\n\
                 Please specify the expected parameters using the `parameters` attribute in `#[rapi(...)]`."
                )
            },
        ));
    }

    Ok(params)
}
#[derive(PartialEq, Eq)]
pub enum TypeApi {
    Path(Ident),
    // Option(Box<TypeApi>),
    Unit,
}
impl Parse for TypeApi {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        input
            .parse()
            .map_err(|_| syn::Error::new(Span::call_site(), "Invalid parameter type"))
            .map(Self::Path)
    }
}

impl ToString for TypeApi {
    fn to_string(&self) -> String {
        match self {
            TypeApi::Path(ident) => ident.to_string(),
            TypeApi::Unit => "()".to_string(),
        }
    }
}

pub struct Parameter {
    pub ident: Ident,
    pub ty: TypeApi,
}

impl ToString for Parameter {
    fn to_string(&self) -> String {
        format!("{}: {}", self.ident.to_string(), self.ty.to_string())
    }
}
impl Parse for Parameter {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        let ident: Ident = input
            .parse()
            .map_err(|_| syn::Error::new(Span::call_site(), "Invalid parameter name"))?;
        input.parse::<syn::Token![:]>()?;
        Ok(Self {
            ident,
            ty: input.parse()?,
        })
    }
}
