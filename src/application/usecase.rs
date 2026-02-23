use std::path::Path;

use crate::application::ports::{Highlighter, RuleProvider};
use crate::domain::errors::AppError;

pub struct ProcessInputUseCase<P, H> {
    rule_provider: P,
    highlighter: H,
}

impl<P, H> ProcessInputUseCase<P, H>
where
    P: RuleProvider,
    H: Highlighter,
{
    pub fn new(rule_provider: P, highlighter: H) -> Self {
        Self {
            rule_provider,
            highlighter,
        }
    }

    pub fn execute(
        &self,
        inline_config: Option<&str>,
        config_file: Option<&Path>,
        input: &str,
    ) -> Result<String, AppError> {
        let rules = self.rule_provider.load_rules(inline_config, config_file)?;
        self.highlighter.colorize(input, &rules)
    }
}
