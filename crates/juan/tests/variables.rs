use crate::common::run;

mod common;

#[test]
fn duplicate_variable_is_rejected() {
    let result = run(r#"
        module test

        fn main(): i32 {
            let x: i32 = 10
            let x: i32 = 20
            x
        }
    "#);

    assert!(result.is_err());
}
