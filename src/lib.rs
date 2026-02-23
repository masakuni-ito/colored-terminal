pub mod application;
pub mod domain;
pub mod infrastructure;
pub mod presentation;

use std::io::{Read, Write};

use application::usecase::ProcessInputUseCase;
use domain::errors::AppError;
use infrastructure::json_rule_provider::JsonRuleProvider;
use infrastructure::regex_highlighter::RegexHighlighter;
use presentation::cli::Cli;

pub fn run() -> Result<(), AppError> {
    let cli = Cli::parse_args();

    let mut input = String::new();
    std::io::stdin().read_to_string(&mut input)?;

    let usecase = ProcessInputUseCase::new(JsonRuleProvider, RegexHighlighter);
    let output = usecase.execute(cli.config.as_deref(), cli.config_file.as_deref(), &input)?;

    let mut stdout = std::io::stdout();
    stdout.write_all(output.as_bytes())?;
    stdout.flush()?;
    Ok(())
}
