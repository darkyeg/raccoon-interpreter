#[macro_use]
mod common;

mod function;

use std::collections::HashMap;

use function::{parse_parameters, Args, TypeApi};
use proc_macro::TokenStream as RawStream;
use proc_macro2::Span;
use quote::{format_ident, quote};
use syn::{
    parse::{Parse, Parser},
    parse_macro_input, AttributeArgs, Item, ItemFn, ReturnType,
};

#[proc_macro_attribute]
pub fn rapi(attr: RawStream, input: RawStream) -> RawStream {
    let args = parse_attr(parse_macro_input!(attr as AttributeArgs));

    let item = match syn::parse2(input.into()) {
        Ok(item) => item,
        Err(e) => return e.into_compile_error().into(),
    };

    match item {
        Item::Fn(fun) => function(fun, args).map_or_else(|e| e.into_compile_error().into(), |f| f),
        _ => unimplemented!(),
    }
}

fn function(fun: ItemFn, mut args: Args) -> syn::Result<RawStream> {
    let ctx = matches!(args.get("ctx"), Some(c) if c != "false");

    let params = parse_parameters(&fun, &mut args, ctx)?;
    let return_type = match args.get("return") {
        Some(t) => {
            let input = t.parse()?;
            Parser::parse2(TypeApi::parse, input)?
        }

        _ => TypeApi::Unit,
    };

    if return_type == TypeApi::Unit && fun.sig.output != ReturnType::Default {
        return Err(syn::Error::new(
            Span::call_site(),
            "The function most be has no return type.\n\
            If you want to add return type, you can add the attribute `return` to `#[rapi(...)]`
            ",
        ));
    }

    let mut fun_args = quote!();
    for (i, param) in params.iter().enumerate() {
        let as_ = match param.ty.to_string().as_str() {
            "int" => quote!(as_int),
            "float" => quote!(as_float),
            _ => quote!(clone),
        };

        fun_args = if i == 0 {
            quote! {
                ctx.args[#i].#as_()
            }
        } else {
            quote! {
                #fun_args, ctx.args[#i].#as_()
            }
        }
    }
    if ctx {
        fun_args = quote! {
            ctx, #fun_args
        }
    }
    let name = &fun.sig.ident;
    let call = if return_type == TypeApi::Unit {
        quote! {
            #name(#fun_args);
            crate::vm::Value::Nada
        }
    } else {
        quote! {
            #name(#fun_args)
        }
    };
    let name = name.to_string();
    let params = format!(
        "({})",
        params
            .iter()
            .map(|p| p.to_string())
            .collect::<Vec<_>>()
            .join(", ")
    );
    let builtin_fun = quote! {
        crate::vm::BuiltinFn {
            name: #name.to_string(),
            fun: |ctx| { #call },
            params: #params.to_string()
        }
    };
    let name = format_ident!("{name}__generated");

    Ok(quote! {
        #fun
        fn #name() -> crate::vm::BuiltinFn {
            #builtin_fun
        }
    }
    .into())
}

fn parse_attr(attr: AttributeArgs) -> HashMap<String, String> {
    let mut args = Args::new();

    for nest in attr {
        match nest {
            syn::NestedMeta::Meta(syn::Meta::Path(path)) => {
                let name = path.segments[0].ident.to_string();

                args.insert(name, "true".into());
            }

            syn::NestedMeta::Meta(syn::Meta::NameValue(nv)) => {
                let name = nv.path.segments[0].ident.to_string();
                let value = match nv.lit {
                    syn::Lit::Str(s) => s.value(),
                    syn::Lit::Bool(b) => b.value.to_string(),
                    _ => unreachable!("unsupported attr type."),
                };
                args.insert(name, value);
            }

            _ => (),
        };
    }

    args
}
