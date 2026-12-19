use crate::parse::{Program, ProgramComponent};

use std::collections::HashMap;

#[derive(Debug)]
pub enum SymbolType {
    Label,
    Constant
}

#[derive(Debug)]
pub enum SymbolData {
    Label(usize),
    Constant(ProgramComponent)
}

#[derive(Debug)]
pub struct Symbol {
    pub ty: SymbolType,
    pub name: String,
    pub data: SymbolData,
}

#[derive(Debug)]
pub struct ProgramAnalysis {
    pub symbols: HashMap<String, Symbol>,
}

#[derive(Debug)]
pub enum AnalysisError {
    
}

impl AnalysisError {
    pub fn message(&self) -> String {
        unimplemented!()
    }
}

fn identify_symbols_and_alignments(p: &mut Program) -> HashMap<String, Symbol> {
    let mut symbols = HashMap::new();
    let mut pos = 0_usize;
    for component in &mut p.components {
        match component {
            ProgramComponent::Label { id } => {
                symbols.insert(id.clone(), Symbol {
                    ty: SymbolType::Label,
                    name: id.clone(),
                    data: SymbolData::Label(pos)
                });
            },
            ProgramComponent::RootExpression { width, .. } => pos += *width,
            ProgramComponent::Byte { .. } => pos += 1,
            ProgramComponent::Alignment { av, width } => {
                let w = (*av - pos).rem_euclid(*av);
                *width = Some(w);
                pos += w;
            },
            ProgramComponent::Constant { id, expression } => {
                symbols.insert(id.clone(), Symbol {
                    ty: SymbolType::Constant,
                    name: id.clone(),
                    data: SymbolData::Constant(*expression.clone())
                });
            },
        }
    }
    symbols
}

pub fn analyze(p: &mut Program) -> Result<ProgramAnalysis, AnalysisError> {
    let symbols = identify_symbols_and_alignments(p);
    Ok(ProgramAnalysis { symbols })
}
