use CalculatorInput::*;
#[derive(Debug)]
pub enum CalculatorInput {
    Add,
    Subtract,
    Multiply,
    Divide,
    Value(i32),
}

pub fn evaluate(inputs: &[CalculatorInput]) -> Option<i32> {
    let mut calc_stack: Vec<i32> = Vec::new();
    for input in inputs {
        match input {
            Add => {
                let b = calc_stack.pop()?;
                let a = calc_stack.pop()?;
                calc_stack.push(a + b);
            }
            Subtract => {
                let b = calc_stack.pop()?;
                let a = calc_stack.pop()?;
                calc_stack.push(a - b);
            }
            Multiply => {
                let b = calc_stack.pop()?;
                let a = calc_stack.pop()?;
                calc_stack.push(a * b);
            }
            Divide => {
                let b = calc_stack.pop()?;
                let a = calc_stack.pop()?;
                calc_stack.push(a / b);
            }
            Value(v) => calc_stack.push(v.to_owned()),
        }
    }
    match calc_stack[..] {
        [x] => Some(x),
        _ => None,
    }
}
