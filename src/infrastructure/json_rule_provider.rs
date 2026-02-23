use std::fs;
use std::path::Path;
use std::str::FromStr;

use serde::Deserialize;

use crate::application::ports::RuleProvider;
use crate::domain::entities::{Color, ColorRule};
use crate::domain::errors::AppError;

#[derive(Debug, Deserialize)]
struct RawRule {
    target: String,
    color: String,
    flags: Option<Vec<String>>,
}

pub struct JsonRuleProvider;

impl RuleProvider for JsonRuleProvider {
    fn load_rules(
        &self,
        inline_config: Option<&str>,
        config_file: Option<&Path>,
    ) -> Result<Vec<ColorRule>, AppError> {
        let mut rules = Vec::new();

        if let Some(config_str) = inline_config {
            rules.extend(parse_raw_rules(config_str)?);
        }

        if let Some(path) = config_file {
            let file_content = fs::read_to_string(path)?;
            rules.extend(parse_raw_rules(&file_content)?);
        }

        Ok(rules)
    }
}

fn parse_raw_rules(config: &str) -> Result<Vec<ColorRule>, AppError> {
    let raw_rules: Vec<RawRule> =
        serde_json::from_str(config).map_err(|e| AppError::ConfigParse(e.to_string()))?;

    raw_rules
        .into_iter()
        .map(|raw| {
            if raw.target.is_empty() {
                return Err(AppError::InvalidConfig(
                    "`target` must not be empty".to_string(),
                ));
            }
            let color = Color::from_str(&raw.color)
                .map_err(|e| AppError::InvalidConfig(format!("{} ({})", e, raw.color)))?;
            let flags = parse_flags(raw.flags.as_deref())?;

            Ok(ColorRule {
                target: raw.target,
                color,
                flags,
            })
        })
        .collect()
}

fn parse_flags(flags: Option<&[String]>) -> Result<Vec<char>, AppError> {
    let Some(raw_flags) = flags else {
        return Ok(Vec::new());
    };

    raw_flags.iter().map(|raw| parse_one_flag(raw)).collect()
}

fn parse_one_flag(raw: &str) -> Result<char, AppError> {
    match raw {
        "i" => Ok('i'),
        "m" => Ok('m'),
        "s" => Ok('s'),
        "R" => Ok('R'),
        "U" => Ok('U'),
        "u" => Ok('u'),
        "x" => Ok('x'),
        "CASE_INSENSITIVE" => Ok('i'),
        "MULTILINE" | "MULTI_LINE" => Ok('m'),
        "DOTALL" | "DOT_MATCHES_NEW_LINE" => Ok('s'),
        "CRLF" => Ok('R'),
        "UNGREEDY" | "SWAP_GREED" => Ok('U'),
        "UNICODE" => Ok('u'),
        "IGNORE_WHITESPACE" => Ok('x'),
        _ => Err(AppError::InvalidConfig(format!(
            "unsupported `flags` entry: {raw}. supported values are single-char flags (i, m, s, R, U, u, x) or uppercase names (CASE_INSENSITIVE, MULTILINE, DOTALL, CRLF, UNGREEDY, UNICODE, IGNORE_WHITESPACE)"
        ))),
    }
}
