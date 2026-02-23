use std::path::Path;

use crate::domain::entities::ColorRule;
use crate::domain::errors::AppError;

pub trait RuleProvider {
    fn load_rules(
        &self,
        inline_config: Option<&str>,
        config_file: Option<&Path>,
    ) -> Result<Vec<ColorRule>, AppError>;
}

pub trait Highlighter {
    fn colorize(&self, input: &str, rules: &[ColorRule]) -> Result<String, AppError>;
}
