use assert_struct::assert_struct;

use crate::expr::runtime::{compute::{ComputeStep, RuntimeError, RuntimeErrorKind}, tests::util::{ComputeError, compute}, value::Value};

#[test]
fn literals() {
    assert_struct!(
        compute("1"),
        Ok(ComputeStep {
            val: Value::Int(1),
            pprint: "1"
        })
    );
    assert_struct!(
        compute("true"),
        Ok(ComputeStep {
            val: Value::Bool(true),
            pprint: "true"
        })
    );
    assert_struct!(
        compute("null"),
        Ok(ComputeStep {
            val: Value::None,
            pprint: "null"
        })
    );
    assert_struct!(
        compute("\"hello there\""),
        Ok(ComputeStep {
            val: Value::String("hello there"),
            pprint: "'hello there'"
        })
    );
    assert_struct!(
        compute("\"hello, Bob's builder!\""),
        Ok(ComputeStep {
            val: Value::String("hello, Bob's builder!"),
            pprint: "\"hello, Bob's builder!\""
        })
    )
}

#[test]
fn arith() {
    assert_struct!(
        compute("1 + 1"),
        Ok(ComputeStep {
            val: Value::Int(2),
            pprint: "1 + 1"
        })
    );
    assert_struct!(
        compute("1 + 2 * 4"),
        Ok(ComputeStep {
            val: Value::Int(9),
            pprint: "1 + 2 * 4"
        })
    );
    assert_struct!(
        compute("2*(1+1)"),
        Ok(ComputeStep {
            val: Value::Int(4),
            pprint: "2 * (1 + 1)"
        })
    );
    assert_struct!(
        compute("1+---1"),
        Ok(ComputeStep {
            val: Value::Int(0),
            pprint: "1 + ---1"
        })
    );
    assert_struct!(
        compute("likujo - 10"),
        Ok(ComputeStep {
            val: Value::Int(-3),
            pprint: "[likujo = 7] - 10"
        })
    );
    assert_struct!(
        compute("likujo / 4"),
        Ok(ComputeStep {
            val: Value::Float(1.75),
            pprint: "[likujo = 7] / 4"
        })
    );
    assert_struct!(
        compute("0 / 0"),
        Err(ComputeError::RuntimeError(RuntimeError {
            kind: RuntimeErrorKind::Arithmetic,
            ..
        }))
    )
}

#[test]
fn logic() {
    assert_struct!(
        compute("7 && 0"),
        Ok(ComputeStep {
            val: Value::Bool(false),
            pprint: "7 && 0"
        })
    );
    assert_struct!(
        compute("8 || 0"),
        Ok(ComputeStep {
            val: Value::Bool(true),
            pprint: "8 || (skipped)"
        })
    );
    assert_struct!(
        compute("!!null"),
        Ok(ComputeStep {
            val: Value::Bool(false),
            pprint: "!!null"
        })
    );
    assert_struct!(
        compute("true && (false || false && true)"),
        Ok(ComputeStep {
            val: Value::Bool(false),
            pprint: "true && (false || false && (skipped))"
        })
    )
}

#[test]
fn compare() {
    assert_struct!(
        compute("1 < 3 < 6 < likujo < 1 > 0"),
        Ok(ComputeStep {
            val: Value::Bool(false),
            pprint: "1 < 3 < 6 < [likujo = 7] < 1 > (skipped)"
        })
    );
    assert_struct!(
        compute("1 < 3"),
        Ok(ComputeStep {
            val: Value::Bool(true),
            pprint: "1 < 3"
        })
    );
    assert_struct!(
        compute("2 > 3"),
        Ok(ComputeStep {
            val: Value::Bool(false),
            pprint: "2 > 3"
        })
    );
    assert_struct!(
        compute("'meow' in 'homeowner'"),
        Ok(ComputeStep {
            val: Value::Bool(true),
            pprint: "'meow' in 'homeowner'"
        })
    );
    assert_struct!(
        compute("list1 in list2"),
        Ok(ComputeStep {
            val: Value::Bool(true),
            pprint: "[list1 = [1, 3]] in [list2 = [[1, 3], [2, 5]]]"
        })
    );
    assert_struct!(
        compute("1 in list1 in list2"),
        Ok(ComputeStep {
            val: Value::Bool(true),
            pprint: "1 in [list1 = [1, 3]] in [list2 = [[1, 3], [2, 5]]]"
        })
    );
}