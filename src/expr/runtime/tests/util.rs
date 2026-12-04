use std::collections::HashMap;

use crate::expr::{
    parse::{
        lexer::Lexer,
        parser::{ParseError, Parser},
    },
    runtime::{
        compute::{ComputeStep, RuntimeError, compute as runtime_compute},
        env::{Env, SymbolEnv},
        value::Value,
    },
    ty::{
        infer::{TypeError, infer_expression},
        symbol::{SymbolID, SymbolTable, SymbolType},
        types::{Type, TypeTable},
    },
};

#[derive(Debug)]
pub enum ComputeError {
    ParseError(ParseError),
    TypeError(TypeError),
    RuntimeError(RuntimeError),
}

pub fn compute(input: &'static str) -> Result<ComputeStep, ComputeError> {
    let s = input.to_string();
    let mut lexer = Lexer::new(&s);
    lexer.scan();
    let tokens = lexer.get_tokens();
    let mut parser = Parser::new(tokens);
    let expr = parser.expr().map_err(|e| ComputeError::ParseError(e))?;
    let types = TypeTable {
        objects: HashMap::from([]),
    };
    let mut symbols = SymbolTable::new(HashMap::from([
        (
            SymbolID("likujo".to_string()),
            SymbolType::SingleType(Type::Int),
        ),
        (
            SymbolID("list1".to_string()),
            SymbolType::SingleType(Type::List(Box::new(Type::Int))),
        ),
        (
            SymbolID("list2".to_string()),
            SymbolType::SingleType(Type::List(Box::new(Type::List(Box::new(Type::Int))))),
        ),
    ]));
    let typed =
        infer_expression(expr, &types, &mut symbols).map_err(|e| ComputeError::TypeError(e))?;
    let mut env = Env::new(SymbolEnv::new(HashMap::from([
        (SymbolID("likujo".to_string()), Value::Int(7)),
        (
            SymbolID("list1".to_string()),
            Value::List(vec![Value::Int(1), Value::Int(3)]),
        ),
        (
            SymbolID("list2".to_string()),
            Value::List(vec![
                Value::List(vec![Value::Int(1), Value::Int(3)]),
                Value::List(vec![Value::Int(2), Value::Int(5)]),
            ]),
        ),
    ])));
    let res = runtime_compute(&mut env, &typed).map_err(|e| ComputeError::RuntimeError(e))?;
    Ok(res)
}
