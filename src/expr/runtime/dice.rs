use crate::expr::{
    dice::ast::{Dice, DiceSide},
    runtime::{
        compute::{ComputeStep, RuntimeError, compute},
        env::Env,
        value::Value,
    },
};

pub fn roll_dice(env: &mut Env, dice: &Dice) -> Result<ComputeStep, RuntimeError> {
    let count = match &*dice.count {
        None => 1,
        Some(side) => match compute(env, &side)?.val {
            Value::Int(i) => i,
            _ => unreachable!(),
        },
    };
    let side = match &dice.side {
        DiceSide::Percent => 100,
        DiceSide::Expr { expr } => match compute(env, &*expr)?.val {
            Value::Int(i) => i,
            _ => unreachable!(),
        },
    };
    Ok(ComputeStep { val: Value::None, pprint: "todo".to_string() })
}
