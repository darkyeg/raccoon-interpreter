macro_rules! type_is {
    ($ty:expr, $(|)? $( $type:ident )|+) => {
        match $ty {
            $($crate::typed::ty::Type::$type)|+ => true,
            _ => false,
        }
    }
}
