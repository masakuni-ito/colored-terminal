use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("failed to read input/output: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to parse config JSON: {0}")]
    ConfigParse(String),
    #[error("invalid config value: {0}")]
    InvalidConfig(String),
    #[error("invalid regex pattern `{pattern}`: {detail}")]
    InvalidRegex { pattern: String, detail: String },
}
