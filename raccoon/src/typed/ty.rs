use std::ops::Deref;

#[derive(Debug, Clone, Eq)]
pub enum Type {
    Int,
    Float,
    Bool,
    String,
    Nada,
    Option(Box<Type>),
    Fn(FnType),
}

impl Type {
    pub fn is_primitive(&self) -> bool {
        use Type::*;

        matches!(self, Int | Float | Bool | String | Nada)
    }
}

impl PartialEq for Type {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Type::Int, Type::Int) => true,
            (Type::Float, Type::Float) => true,
            (Type::Bool, Type::Bool) => true,
            (Type::String, Type::String) => true,
            (Type::Nada, Type::Nada) => true,
            (Type::Fn(fun1), Type::Fn(fun2)) => fun1.eq(fun2),
            (Type::Option(ref ty), any) => any.eq(ty.deref()),
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FnType {
    args: Vec<Type>,
    return_type: Box<Type>,
}
