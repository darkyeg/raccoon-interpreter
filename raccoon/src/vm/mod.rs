pub mod value;

pub use value::*;

pub struct CallContext<'a> {
    pub vm: &'a mut VirtualMachine,
    pub rcv: Option<Value>,
    pub args: Vec<Value>,
}

pub struct VirtualMachine {}
