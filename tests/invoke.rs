#[test]
fn main() {
    //#![forbid(unused_unsafe)]

    unused_unsafe::empty_unsafe_block_is_not_linted! {}
    
    //unused_unsafe::pass_expression_is_linted! { unsafe {} }
    unused_unsafe::pass_expression_is_linted! { #[warn(unused_unsafe)] (unsafe {}) }
    
    // Fails as of v1.96.0-nightly:
    //unused_unsafe::pass_expression_is_linted! { ({#![warn(unused_unsafe)] unsafe {} }) }
}