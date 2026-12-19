use std::fmt::Debug;

use crate::lex::{Token, TokenType, TokenContent};

#[derive(Debug, Clone)]
pub enum ProgramComponent {
    Byte { value: usize },
    Alignment { av: usize, width: Option<usize> },
    RootExpression { width: usize, offset_id: Option<String>, expression: Expression },
    Label { id: String },
    Constant { id: String, expression: Box<ProgramComponent> },
}

#[derive(Debug, Clone)]
pub enum Expression {
    Binary { operator: BinaryOperator, lhs: Box<Expression>, rhs: Box<Expression> },
    Immediate { value: usize },
    Identifier { id: String },
}

#[derive(Debug, Clone)]
pub enum BinaryOperator {
    Add,
    Subtract,
    Multiply,
    Divide
}

#[derive(Debug, Clone)]
pub struct Program {
    pub components: Vec<ProgramComponent>
}

struct Parser {
    tokens: Vec<Token>
}

impl Parser {
    fn eof(&self) -> bool {
        self.tokens.len() <= 0
    }

    fn on_integer_literal(&self) -> bool {
        self.tokens
            .get(0)
            .filter(|t| matches!(t.ty, TokenType::IntegerLiteral))
            .is_some()
    }

    fn on_identifier(&self) -> bool {
        self.tokens
            .get(0)
            .filter(|t| matches!(t.ty, TokenType::Identifier))
            .is_some()
    }

    fn near_punctuator(&self, s: &str, i: usize) -> bool {
        self.tokens
            .get(i)
            .filter(|t| match &t.content {
                TokenContent::Punctuator(p) => p == s,
                _ => false
            })
            .is_some()
    }

    fn on_punctuator(&self, s: &str) -> bool {
        self.near_punctuator(s, 0)
    }

    fn take(&mut self) -> Result<Token, ParseError> {
        if self.eof() {
            Err(ParseError::UnexpectedEof)
        } else {
            Ok(self.tokens.remove(0))
        }
    }

    fn peek(&self) -> Result<&Token, ParseError> {
        if self.eof() {
            Err(ParseError::UnexpectedEof)
        } else {
            Ok(&self.tokens[0])
        }
    }

    fn take_integer_literal(&mut self) -> Result<usize, ParseError> {
        let token = self.take()?;
        match token.content {
            TokenContent::IntegerLiteral(value) => Ok(value),
            _ => Err(ParseError::generic(&token, "expected an integer literal".to_string()))
        }
    }

    fn take_identifier(&mut self) -> Result<String, ParseError> {
        let token = self.take()?;
        match token.content {
            TokenContent::Identifier(value) => Ok(value),
            _ => Err(ParseError::generic(&token, "expected an identifier".to_string()))
        }
    }

    fn consume_punctuator(&mut self, s: &str) -> Result<Token, ParseError> {
        let token = self.take()?;
        let TokenContent::Punctuator(p) = &token.content else {
            return Err(ParseError::generic(&token, format!("expected a '{}'", s)));
        };
        if p != s {
            return Err(ParseError::generic(&token, format!("expected a '{}'", s)));
        }
        Ok(token)
    }
}

#[derive(Debug)]
pub enum ParseError {
    UnexpectedEof,
    Generic(usize, usize, String)
}

impl ParseError {
    pub fn generic(token: &Token, message: String) -> ParseError {
        ParseError::Generic(token.line, token.col, message)
    }

    pub fn message(&self) -> String {
        match &self {
            ParseError::UnexpectedEof => "reached the end of source in the middle of parsing".to_string(),
            ParseError::Generic(line, col, message) => format!("[{}:{}] {}", line, col, message)
        }
    }
}

fn can_parse_byte(p: &Parser) -> bool {
    p.on_integer_literal()
}

fn parse_byte(p: &mut Parser) -> Result<ProgramComponent, ParseError> {
    let token = p.take()?;
    match token.content {
        TokenContent::IntegerLiteral(value) => Ok(ProgramComponent::Byte { value }),
        _ => Err(ParseError::generic(&token, "expected a byte".to_string()))
    }
}

fn can_parse_alignment(p: &Parser) -> bool {
    p.on_punctuator("|")
}

fn parse_alignment(p: &mut Parser) -> Result<ProgramComponent, ParseError> {
    _ = p.consume_punctuator("|");
    Ok(ProgramComponent::Alignment { av: p.take_integer_literal()?, width: None })
}

fn can_parse_root_expression(p: &Parser) -> bool {
    p.on_punctuator("@") || p.on_punctuator("(") || p.on_punctuator("$")
}

fn parse_primary_expression(p: &mut Parser) -> Result<Expression, ParseError> {
    if p.on_integer_literal() {
        Ok(Expression::Immediate { value: p.take_integer_literal()? })
    } else if p.on_identifier() {
        Ok(Expression::Identifier { id: p.take_identifier()? })
    } else if p.on_punctuator("(") {
        _ = p.take()?;
        let expression = parse_expression(p)?;
        _ = p.consume_punctuator(")")?;
        Ok(expression)
    } else {
        Err(ParseError::generic(p.peek()?, "expected integer or label".to_string()))
    }
}

fn parse_multiplicative_expression(p: &mut Parser) -> Result<Expression, ParseError> {
    let mut lhs = parse_primary_expression(p)?;
    while p.on_punctuator("*") || p.on_punctuator("/") {
        let operator = if p.on_punctuator("*") {
            BinaryOperator::Multiply
        } else {
            BinaryOperator::Divide
        };
        _ = p.take()?;
        let rhs = parse_primary_expression(p)?;
        lhs = Expression::Binary { operator, lhs: Box::new(lhs), rhs: Box::new(rhs) };
    }
    Ok(lhs)
}

fn parse_additive_expression(p: &mut Parser) -> Result<Expression, ParseError> {
    let mut lhs = parse_multiplicative_expression(p)?;
    while p.on_punctuator("+") || p.on_punctuator("-") {
        let operator = if p.on_punctuator("+") {
            BinaryOperator::Add
        } else {
            BinaryOperator::Subtract
        };
        _ = p.take()?;
        let rhs = parse_multiplicative_expression(p)?;
        lhs = Expression::Binary { operator, lhs: Box::new(lhs), rhs: Box::new(rhs) };
    }
    Ok(lhs)
}

fn parse_expression(p: &mut Parser) -> Result<Expression, ParseError> {
    Ok(parse_additive_expression(p)?)
}

fn parse_root_expression(p: &mut Parser) -> Result<ProgramComponent, ParseError> {
    let width = if p.on_punctuator("@") {
        _ = p.take()?;
        p.take_integer_literal()?
    } else {
        8_usize
    };
    let offset_id = if p.on_punctuator("$") {
        _ = p.take()?;
        Some(p.take_identifier()?)
    } else {
        None
    };
    _ = p.consume_punctuator("(");
    let expression = parse_expression(p)?;
    _ = p.consume_punctuator(")");
    Ok(ProgramComponent::RootExpression { width, offset_id, expression })
}

fn can_parse_label(p: &Parser) -> bool {
    p.on_identifier() && p.near_punctuator(":", 1)
}


fn parse_label(p: &mut Parser) -> Result<ProgramComponent, ParseError> {
    let id = p.take_identifier()?;
    _ = p.consume_punctuator(":")?;
    Ok(ProgramComponent::Label { id })
}

fn can_parse_constant(p: &Parser) -> bool {
    p.on_identifier() && p.near_punctuator("=", 1)
}

fn parse_constant(p: &mut Parser) -> Result<ProgramComponent, ParseError> {
    let id = p.take_identifier()?;
    _ = p.consume_punctuator("=")?;
    let expression = Box::new(parse_root_expression(p)?);
    Ok(ProgramComponent::Constant { id, expression })
}

fn can_parse_program_component(p: &Parser) -> bool {
    can_parse_byte(p) ||
        can_parse_alignment(p) ||
        can_parse_root_expression(p) ||
        can_parse_label(p) ||
        can_parse_constant(p)
}

fn parse_program_component(p: &mut Parser) -> Result<ProgramComponent, ParseError> {
    if can_parse_byte(p) {
        Ok(parse_byte(p)?)
    } else if can_parse_alignment(p) {
        Ok(parse_alignment(p)?)
    } else if can_parse_root_expression(p) {
        Ok(parse_root_expression(p)?)
    } else if can_parse_label(p) {
        Ok(parse_label(p)?)
    } else if can_parse_constant(p) {
        Ok(parse_constant(p)?)
    } else {
        panic!("unexpected program component encountered")
    }
}

fn parse_program(p: &mut Parser) -> Result<Program, ParseError> {
    let mut components: Vec<ProgramComponent> = vec![];
    while can_parse_program_component(p) {
        components.push(parse_program_component(p)?);
    }
    Ok(Program { components })
}

pub fn parse(tokens: Vec<Token>) -> Result<Program, ParseError> {
    let mut parser = Parser { tokens };
    parse_program(&mut parser)
}
