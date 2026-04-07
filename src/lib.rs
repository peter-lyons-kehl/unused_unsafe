#[macro_export]
macro_rules! empty_unsafe_block_is_not_linted {
    () => {
        #[forbid(unused_unsafe)]
        unsafe {}
    };
}

#[macro_export]
macro_rules! pass_expression_is_linted {
    ($e:expr) => {
        $e
    };
}