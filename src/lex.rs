use regex::regex;

#[derive(Debug, Clone, Copy)]
pub enum TokenType
{
    IntegerLiteral,
    Identifier,
    Punctuator
}

impl TokenType
{
    fn convert(&self, content: &String) -> Option<TokenContent> {
        match &self {
            Self::IntegerLiteral => Some(TokenContent::IntegerLiteral(usize::from_str_radix(content, 16).ok()?)),
            Self::Identifier => Some(TokenContent::Identifier(content.to_string())),
            Self::Punctuator => Some(TokenContent::Punctuator(content.to_string())),
        }
    }
}

#[derive(Debug)]
pub enum TokenContent
{
    IntegerLiteral(usize),
    Identifier(String),
    Punctuator(String)
}

#[derive(Debug)]
pub struct Token
{
    pub ty: TokenType,
    pub line: usize,
    pub col: usize,
    pub content: TokenContent
}

pub enum LexError {
    UnknownToken(usize, usize, String)
}

impl LexError {
    pub fn message(&self) -> String {
        match &self {
            Self::UnknownToken(line, col, hint) => format!("[{}:{}] unknown token '{}'", line, col, hint)
        }
    }
}

fn preview_token(slice: &str) -> String {
    slice[..slice.floor_char_boundary(50)].to_string()
}

pub fn lex(preprocessed: String) -> Result<Vec<Token>, LexError> {

    let mut pos: usize = 0;
    let mut line: usize = 1;
    let mut col: usize = 1;
    let mut tokens = vec![];
    while pos < preprocessed.len() {
        while let Some(b) = preprocessed.as_bytes().get(pos).take_if(|b| b.is_ascii_whitespace()) {
            if *b == b'\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            pos += 1;
        }
        if pos >= preprocessed.len() {
            break;
        }
        let haystack = &preprocessed[pos..];
        let patterns = [
            (TokenType::Identifier, regex!(r"^[A-Za-z_][0-9A-Za-z_]*")),
            (TokenType::Punctuator, regex!(r"^(:|\(|\)|\+|\-|\*|\/|\@|\||\=|\$)")),
            (TokenType::IntegerLiteral, regex!(r"^[0-9a-fA-F]+")),
        ];
        let Some((ty, m)) = patterns.iter()
            .filter_map(|(ty, re)| re.captures(haystack).map(|m| (ty, m[0].to_string())))
            .max_by_key(|(_, m)| m.len()) else {
            return Err(LexError::UnknownToken(line, col, preview_token(haystack)));
        };
        let content = ty.convert(&m)
            .expect("regular expressions for matching tokens are pulling values that cannot be converted to proper values");
        tokens.push(Token { ty: *ty, line, col, content });
        pos += m.len();
        col += m.len();
    }
    Ok(tokens)
}

