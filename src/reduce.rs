use crate::{analyze::{ProgramAnalysis, SymbolData}, parse::{Expression, Program, ProgramComponent, BinaryOperator}};

pub enum ReduceError {
    Generic(String)
}

impl ReduceError {
    fn generic(s: String) -> ReduceError {
        ReduceError::Generic(s)
    }

    pub fn message(&self) -> String {
        match &self {
            _ => "no error messages yet".to_string()
        }
    }
}

fn evaluate_impl(e: &Expression, analysis: &ProgramAnalysis) -> Result<usize, ReduceError> {
    match e {
        Expression::Binary { operator, lhs, rhs } => {
            let left = evaluate_impl(lhs, analysis)?;
            let right = evaluate_impl(rhs, analysis)?;
            Ok(match operator {
                BinaryOperator::Add => left + right,
                BinaryOperator::Subtract => left - right,
                BinaryOperator::Multiply => left * right,
                BinaryOperator::Divide => left / right
            })
        },
        Expression::Immediate { value } => Ok(*value),
        Expression::Identifier { id } => analysis.symbols.get(id)
            .ok_or(ReduceError::generic(format!("unknown identifier '{}'", id)))
            .and_then(|sy| match sy.data {
                SymbolData::Label(loc) => Ok(loc)
            })
    }
}

fn evaluate(root: &ProgramComponent, analysis: &ProgramAnalysis) -> Result<Vec<u8>, ReduceError> {
    let ProgramComponent::RootExpression { width, expression } = &root else {
        panic!("evaluate got a root program component that is not a root expression")
    };
    Ok(evaluate_impl(expression, analysis)?
        .to_le_bytes()
        .into_iter()
        .take(*width)
        .collect())
}

pub fn reduce(program: Program, analysis: ProgramAnalysis) -> Result<Vec<u8>, ReduceError> {
    program.components.iter()
        .filter(|c| !matches!(c, ProgramComponent::Label { .. }))
        .map(|c| match c {
            ProgramComponent::Byte { value } => Ok(vec![u8::try_from(*value).map_err(|_| ReduceError::generic(format!("failed to narrow value '{}' to a byte", value)))?]),
            ProgramComponent::Alignment { width, .. } => Ok(vec![0u8; width.expect("alignment widths are not being found at analysis-time")]),
            ProgramComponent::RootExpression { .. } => evaluate(c, &analysis),
            _ => panic!("unexpcted program component being converted to bytes")
        })
        .collect::<Result<Vec<Vec<u8>>, _>>()
        .map(|x| x.into_iter().flatten().collect())
}
