use regex::regex;

pub enum PreprocessError {
    NoRegexAvailable,
    NonAsciiFound
}

impl PreprocessError {
    pub fn message(&self) -> String {
        match &self {
            PreprocessError::NoRegexAvailable => "no regex library available".to_string(),
            PreprocessError::NonAsciiFound => "only ASCII characters are allowed".to_string()
        }
    }
}

pub fn preprocess(content: String) -> Result<String, PreprocessError> {
    if content.chars().any(|c| !c.is_ascii()) {
        return Err(PreprocessError::NonAsciiFound);
    }
    Ok(regex!(r"#.*(\n|$)").replace_all(content.as_str(), "").to_string())
}

