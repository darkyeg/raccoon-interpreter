use std::{fmt::Display, sync::Arc};

use super::CallContext;

#[derive(Clone)]
pub enum Value {
    Int(i64),
    Float(f64),
    BuiltinFn(Arc<BuiltinFn>),
    Nada,
}

impl Value {
    pub fn as_int(&self) -> i64 {
        match self {
            Value::Int(int) => *int,
            _ => unreachable!(),
        }
    }

    pub fn as_float(&self) -> f64 {
        match self {
            Value::Float(float) => *float,
            _ => unreachable!(),
        }
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Int(int) => write!(f, "{int}"),
            Value::Float(float) => write!(f, "{float}"),
            Value::BuiltinFn(fun) => write!(f, "{fun}"),
            Value::Nada => write!(f, "nada"),
        }
    }
}

pub struct BuiltinFn {
    pub name: String,
    pub fun: fn(ctx: CallContext) -> Value,
    pub params: String,
}

impl Display for BuiltinFn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "fn {}({}) {{ [native code] }}", self.name, self.params)
    }
}
