use regex::Regex;

use crate::application::ports::Highlighter;
use crate::domain::entities::{Color, ColorRule};
use crate::domain::errors::AppError;

const RESET: &str = "\x1b[0m";

pub struct RegexHighlighter;

impl Highlighter for RegexHighlighter {
    fn colorize(&self, input: &str, rules: &[ColorRule]) -> Result<String, AppError> {
        if input.is_empty() || rules.is_empty() {
            return Ok(input.to_string());
        }

        let compiled = compile_rules(rules)?;
        let mut owners: Vec<Option<usize>> = vec![None; input.len()];

        for (rule_index, (regex, _)) in compiled.iter().enumerate() {
            for mat in regex.find_iter(input) {
                for i in mat.start()..mat.end() {
                    if owners[i].is_none() {
                        owners[i] = Some(rule_index);
                    }
                }
            }
        }

        Ok(render(input, &owners, &compiled))
    }
}

fn compile_rules(rules: &[ColorRule]) -> Result<Vec<(Regex, Color)>, AppError> {
    rules
        .iter()
        .map(|rule| {
            let pattern = if rule.flags.is_empty() {
                rule.target.clone()
            } else {
                let flags: String = rule.flags.iter().collect();
                format!("(?{flags}){}", rule.target)
            };
            let regex = Regex::new(&pattern).map_err(|e| AppError::InvalidRegex {
                pattern: rule.target.clone(),
                detail: e.to_string(),
            })?;
            Ok((regex, rule.color.clone()))
        })
        .collect()
}

fn render(input: &str, owners: &[Option<usize>], compiled: &[(Regex, Color)]) -> String {
    let mut output = String::with_capacity(input.len() + 32);
    let mut i = 0usize;

    while i < input.len() {
        let owner = owners[i];
        let mut j = i + 1;
        while j < input.len() && owners[j] == owner {
            j += 1;
        }

        let slice = &input[i..j];
        match owner {
            Some(rule_index) => {
                output.push_str(&compiled[rule_index].1.ansi_prefix());
                output.push_str(slice);
                output.push_str(RESET);
            }
            None => output.push_str(slice),
        }

        i = j;
    }

    output
}
