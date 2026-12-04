use crate::expr::{
    ast::{BinOp, CompOp, Expr, ExprKind, UnOp},
    runtime::{dice::roll_dice, env::Env, value::Value},
    span::Span,
    ty::symbol::SymbolID,
};

#[derive(Debug, PartialEq, Eq)]
pub enum RuntimeErrorKind {
    Arithmetic,
    Index,
    Attribute,
}

#[derive(Debug)]
pub struct RuntimeError {
    pub span: Span,
    pub kind: RuntimeErrorKind,
    pub message: String,
}

#[derive(Debug)]
pub struct ComputeStep {
    pub val: Value,
    pub pprint: String,
}

fn compute_arith<
    CaseInt: Fn(i64, i64) -> Result<Value, RuntimeError>,
    CaseFloat: Fn(f64, f64) -> Result<Value, RuntimeError>,
>(
    left: ComputeStep,
    symbol: &'static str,
    right: ComputeStep,
    case_int: CaseInt,
    case_float: CaseFloat,
) -> Result<ComputeStep, RuntimeError> {
    Ok(ComputeStep {
        pprint: format!("{} {} {}", left.pprint, symbol, right.pprint),
        val: if let Value::Int(i) = left.val
            && let Value::Int(j) = right.val
        {
            case_int(i, j)?
        } else if let Value::Float(f) = left.val
            && let Value::Float(g) = right.val
        {
            case_float(f, g)?
        } else if let Value::Float(f) = left.val
            && let Value::Int(j) = right.val
        {
            case_float(f, j as f64)?
        } else if let Value::Int(i) = left.val
            && let Value::Float(g) = right.val
        {
            case_float(i as f64, g)?
        } else {
            panic!(
                "Internal error: Tried to execute {} {} {}.",
                left.val, symbol, right.val
            )
        },
    })
}

fn compute_binop(
    env: &mut Env,
    left: &Expr,
    operator: BinOp,
    right: &Expr,
) -> Result<ComputeStep, RuntimeError> {
    match operator {
        BinOp::Add => {
            let left = compute(env, left)?;
            let right = compute(env, right)?;
            if let Value::String(s) = &left.val
                && let Value::String(t) = &right.val
            {
                Ok(ComputeStep {
                    pprint: format!("{} + {}", left.pprint, right.pprint),
                    val: Value::String(s.clone() + t),
                })
            } else {
                compute_arith(
                    left,
                    "+",
                    right,
                    |a, b| Ok(Value::Int(a + b)),
                    |a, b| Ok(Value::Float(a + b)),
                )
            }
        }
        BinOp::Subtract => compute_arith(
            compute(env, left)?,
            "-",
            compute(env, right)?,
            |a, b| Ok(Value::Int(a - b)),
            |a, b| Ok(Value::Float(a - b)),
        ),
        BinOp::Times => {
            let left = compute(env, left)?;
            let right = compute(env, right)?;
            if let Value::String(s) = &left.val
                && let Value::Int(j) = right.val
            {
                Ok(ComputeStep {
                    pprint: format!("{} * {}", left.pprint, right.pprint),
                    val: Value::String(s.repeat(if j > 0 { j as usize } else { 0 })),
                })
            } else {
                compute_arith(
                    left,
                    "*",
                    right,
                    |a, b| Ok(Value::Int(a * b)),
                    |a, b| Ok(Value::Float(a * b)),
                )
            }
        }
        BinOp::Divide => compute_arith(
            compute(env, left)?,
            "/",
            compute(env, right)?,
            |a, b| {
                if b == 0 {
                    Err(RuntimeError {
                        span: right.span,
                        kind: RuntimeErrorKind::Arithmetic,
                        message: "Cannot divide by zero".to_string(),
                    })
                } else {
                    Ok(Value::Float(a as f64 / b as f64))
                }
            },
            |a, b| {
                if b == 0. {
                    Err(RuntimeError {
                        span: right.span,
                        kind: RuntimeErrorKind::Arithmetic,
                        message: "Cannot divide by zero".to_string(),
                    })
                } else {
                    Ok(Value::Float(a / b))
                }
            },
        ),
        BinOp::Modulus => compute_arith(
            compute(env, left)?,
            "%",
            compute(env, right)?,
            |a, b| {
                if b == 0 {
                    Err(RuntimeError {
                        span: right.span,
                        kind: RuntimeErrorKind::Arithmetic,
                        message: "Cannot divide by zero".to_string(),
                    })
                } else {
                    Ok(Value::Int(a % b))
                }
            },
            |a, b| {
                if b == 0. {
                    Err(RuntimeError {
                        span: right.span,
                        kind: RuntimeErrorKind::Arithmetic,
                        message: "Cannot divide by zero".to_string(),
                    })
                } else {
                    Ok(Value::Float(a % b))
                }
            },
        ),
        BinOp::And => {
            let left = compute(env, left)?;
            if left.val.as_bool() {
                let right = compute(env, right)?;
                Ok(ComputeStep {
                    val: Value::Bool(right.val.as_bool()),
                    pprint: format!("{} && {}", left.pprint, right.pprint),
                })
            } else {
                Ok(ComputeStep {
                    val: Value::Bool(false),
                    pprint: format!("{} && (skipped)", left.pprint),
                })
            }
        }
        BinOp::Or => {
            let left = compute(env, left)?;
            if left.val.as_bool() {
                Ok(ComputeStep {
                    val: Value::Bool(true),
                    pprint: format!("{} || (skipped)", left.pprint),
                })
            } else {
                let right = compute(env, right)?;
                Ok(ComputeStep {
                    val: Value::Bool(right.val.as_bool()),
                    pprint: format!("{} || {}", left.pprint, right.pprint),
                })
            }
        }
        BinOp::BinaryAnd | BinOp::BinaryOr | BinOp::BinaryXor => {
            let left = compute(env, left)?;
            let right = compute(env, right)?;
            let left_n = left.val.as_int();
            let right_n = right.val.as_int();
            let (symbol, value) = match operator {
                BinOp::BinaryAnd => ("&", left_n & right_n),
                BinOp::BinaryOr => ("|", left_n | right_n),
                BinOp::BinaryXor => ("^", left_n ^ right_n),
                _ => unreachable!(),
            };
            Ok(ComputeStep {
                val: Value::Int(value),
                pprint: format!("{} {} {}", left.pprint, symbol, right.pprint),
            })
        }
    }
}

fn compute_comp(
    left: &ComputeStep,
    op: CompOp,
    right: &ComputeStep,
) -> Result<bool, RuntimeError> {
    match op {
        CompOp::Equals => Ok(left.val == right.val),
        CompOp::NotEquals => Ok(left.val != right.val),
        CompOp::Less | CompOp::LessEquals | CompOp::Greater | CompOp::GreaterEquals => {
            if let Value::String(s) = &left.val
                && let Value::String(t) = &right.val
            {
                Ok(match op {
                    CompOp::Less => s < t,
                    CompOp::LessEquals => s <= t,
                    CompOp::Greater => s > t,
                    CompOp::GreaterEquals => s >= t,
                    _ => unreachable!(),
                })
            } else if let Value::Int(_) | Value::Float(_) = &left.val
                && let Value::Int(_) | Value::Float(_) = &right.val
            {
                let f = left.val.as_float();
                let g = right.val.as_float();
                Ok(match op {
                    CompOp::Less => f < g,
                    CompOp::LessEquals => f <= g,
                    CompOp::Greater => f > g,
                    CompOp::GreaterEquals => f >= g,
                    _ => unreachable!(),
                })
            } else {
                panic!(
                    "Internal error: Tried to compare {} {} {}",
                    left.val, op, right.val
                )
            }
        }
        CompOp::In => Ok(
            if let Value::String(s) = &left.val
                && let Value::String(t) = &right.val
            {
                t.contains(s)
            } else if let Value::List(vecs) = &right.val {
                vecs.iter().any(|v| v == &left.val)
            } else {
                panic!(
                    "Internal error: Tried to check for {} in {}",
                    left.val, right.val
                )
            },
        ),
    }
}

pub fn compute(env: &mut Env, expr: &Expr) -> Result<ComputeStep, RuntimeError> {
    match &expr.data {
        ExprKind::IntLiteral(i) => {
            let val = Value::Int(*i);
            Ok(ComputeStep {
                pprint: format!("{}", val),
                val: val,
            })
        }
        ExprKind::FloatLiteral(f) => {
            let val = Value::Float(*f);
            Ok(ComputeStep {
                pprint: format!("{}", val),
                val: val,
            })
        }
        ExprKind::StringLiteral(s) => {
            let val = Value::String(s.to_string());
            Ok(ComputeStep {
                pprint: format!("{}", val),
                val: val,
            })
        }
        ExprKind::BoolLiteral(b) => {
            let val = Value::Bool(*b);
            Ok(ComputeStep {
                pprint: format!("{}", val),
                val: val,
            })
        }
        ExprKind::Variable(v) => {
            let val = env.symbols.get_var(SymbolID(v.clone())).unwrap().clone();
            Ok(ComputeStep {
                pprint: format!("[{} = {}]", v, val),
                val,
            })
        }
        ExprKind::None => {
            let val = Value::None;
            Ok(ComputeStep {
                pprint: format!("{}", val),
                val: val,
            })
        }
        ExprKind::BinOp {
            left,
            operator,
            right,
        } => compute_binop(env, left, *operator, right),
        ExprKind::Compare { operators, values } => {
            let mut computed: Vec<ComputeStep> = Vec::with_capacity(values.len());
            for value in values {
                computed.push(compute(env, value)?);
            }
            let computed = computed;
            let mut all: bool = true;
            let mut pprint = computed[0].pprint.clone();
            for (i, op) in operators.iter().enumerate() {
                let (left, right) = (&computed[i], &computed[i + 1]);
                let res = compute_comp(&left, *op, &right)?;
                pprint += &format!(" {} {}", op, right.pprint);
                if !res {
                    if i != operators.len() - 1 {
                        let next = operators[i + 1];
                        pprint += &format!(" {} (skipped)", next);
                    }
                    all = false;
                    break;
                }
            }
            Ok(ComputeStep {
                val: Value::Bool(all),
                pprint,
            })
        }
        ExprKind::UnOp { operator, value } => {
            let value = compute(env, &*value)?;
            Ok(ComputeStep {
                pprint: format!("{}{}", operator, value.pprint),
                val: match operator {
                    UnOp::BinaryNot => Value::Int(!value.val.as_int()),
                    UnOp::Not => Value::Bool(!value.val.as_bool()),
                    UnOp::Negative => {
                        if let Value::Int(i) = value.val {
                            Value::Int(-i)
                        } else if let Value::Float(f) = value.val {
                            Value::Float(-f)
                        } else {
                            panic!("Internal error: Cannot negate {}", value.val);
                        }
                    }
                    UnOp::Positive => {
                        if let Value::Int(i) = value.val {
                            Value::Int(i.abs())
                        } else if let Value::Float(f) = value.val {
                            Value::Float(f.abs())
                        } else {
                            panic!("Internal error: Cannot absolute value {}", value.val);
                        }
                    }
                },
            })
        }
        ExprKind::Attribute { value, attribute } => todo!(),
        ExprKind::Index { value, index } => todo!(),
        ExprKind::NameCall { name, arguments } => todo!(),
        ExprKind::Call { value, arguments } => todo!(),
        ExprKind::MethodCall {
            this,
            method_name,
            arguments,
        } => todo!(),
        ExprKind::If {
            condition,
            branch_true,
            branch_false,
        } => todo!(),
        ExprKind::Arrow { predicate, then } => todo!(),
        ExprKind::Walrus { variable, value } => todo!(),
        ExprKind::Dice(dice) => roll_dice(env, dice),
        ExprKind::Grouping(expr) => {
            let inner = compute(env, &*expr)?;
            Ok(ComputeStep {
                val: inner.val,
                pprint: format!("({})", inner.pprint),
            })
        }
    }
}
