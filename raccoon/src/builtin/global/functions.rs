use rapi::rapi;

use crate::vm::{CallContext, Value};

#[rapi(parameters = "(message: int)", return = "nada")]
pub fn print(message: i64) {
    println!("{message}");
}

rapi! {}
