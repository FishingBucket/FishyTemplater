use std::{collections::HashMap, fmt::Display};

use crate::expr::{
    runtime::compute::{RuntimeError, RuntimeErrorKind},
    span::Span,
};

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    String(String),
    None,
    List(Vec<Value>),
    Object(HashMap<String, Value>),
}

fn repr_string(string: &String) -> String {
    let base = string
        .replace("\\", "\\\\")
        .replace("\n", "\\n")
        .replace("\t", "\\t")
        .replace("\r", "\\r");
    if !string.contains("'") {
        format!("'{base}'")
    } else if !string.contains('"') {
        format!("\"{base}\"")
    } else {
        format!("\"{}\"", base.replace("'", "\\'").replace('"', "\\\""))
    }
}

impl Value {
    fn ice_as(&self, target: &'static str) -> ! {
        panic!(
            "Internal error: Tried to interpret {:?} as {}. Make sure you called the type checker beforehand!",
            self, target
        );
    }

    pub fn as_int(&self) -> i64 {
        match self {
            Value::Int(i) => *i,
            _ => self.ice_as("int"),
        }
    }

    pub fn as_float(&self) -> f64 {
        match self {
            Value::Float(f) => *f,
            Value::Int(i) => *i as f64,
            _ => self.ice_as("float"),
        }
    }

    pub fn as_bool(&self) -> bool {
        match self {
            Value::Bool(b) => *b,
            Value::Int(i) => *i != 0,
            Value::Float(f) => *f != 0.,
            Value::List(list) => list.len() != 0,
            Value::String(s) => s.len() != 0,
            Value::Object(m) => m.len() != 0,
            Value::None => false,
        }
    }

    pub fn as_string(&self) -> String {
        match self {
            Value::String(s) => s.clone(),
            _ => self.ice_as("string"),
        }
    }

    pub fn as_list<T, InnerFn: Fn(&Self) -> T>(&self, inner_fn: InnerFn) -> Vec<T> {
        match self {
            Value::List(values) => {
                let mut vec: Vec<T> = Vec::with_capacity(values.len());
                for value in values {
                    vec.push(inner_fn(value));
                }
                vec
            }
            _ => self.ice_as("list"),
        }
    }

    pub fn get_value<T, InnerFn: Fn(&Self) -> T>(
        &self,
        inner_fn: InnerFn,
        key: &String,
    ) -> Option<T> {
        match self {
            Value::Object(hash_map) => {
                let inner = hash_map.get(key);
                match inner {
                    None => None,
                    Some(v) => Some(inner_fn(v)),
                }
            }
            _ => self.ice_as("object"),
        }
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Int(i) => write!(f, "{i}"),
            Value::Float(fl) => write!(f, "{fl}"),
            Value::Bool(b) => write!(f, "{b}"),
            Value::String(s) => write!(f, "{}", repr_string(s)),
            Value::None => write!(f, "null"),
            Value::List(values) => write!(
                f,
                "[{}]",
                values
                    .iter()
                    .map(|v| format!("{}", v))
                    .collect::<Vec<String>>()
                    .join(", ")
            ),
            Value::Object(hash_map) => write!(
                f,
                "{{{}}}",
                hash_map
                    .iter()
                    .map(|pair| format!("{}: {}", pair.0, pair.1))
                    .collect::<Vec<String>>()
                    .join(", ")
            ),
        }
    }
}

pub trait Function {
    fn call(args: Vec<Value>) -> Result<Value, RuntimeError>;
}
