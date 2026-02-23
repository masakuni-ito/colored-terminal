use std::io::Write;
use std::str::FromStr;

use ct::application::ports::{Highlighter, RuleProvider};
use ct::application::usecase::ProcessInputUseCase;
use ct::domain::entities::{Color, ColorRule};
use ct::infrastructure::json_rule_provider::JsonRuleProvider;
use ct::infrastructure::regex_highlighter::RegexHighlighter;
use tempfile::NamedTempFile;

fn make_rule(target: &str, flags: Vec<char>) -> ColorRule {
    ColorRule {
        target: target.to_string(),
        color: Color { r: 255, g: 0, b: 0 },
        flags,
    }
}

#[test]
fn parses_valid_hex_color() {
    let color = Color::from_str("#12ABef").expect("hex color should parse");
    assert_eq!(color.r, 0x12);
    assert_eq!(color.g, 0xAB);
    assert_eq!(color.b, 0xEF);
}

#[test]
fn rejects_invalid_hex_color() {
    let err = Color::from_str("#XYZXYZ").expect_err("invalid hex color should fail");
    assert!(err.contains("invalid red component"));
}

#[test]
fn applies_priority_by_rule_order_on_overlaps() {
    let highlighter = RegexHighlighter;
    let rules = vec![
        ColorRule {
            target: "foo".to_string(),
            color: Color { r: 255, g: 0, b: 0 },
            flags: Vec::new(),
        },
        ColorRule {
            target: "foobar".to_string(),
            color: Color { r: 0, g: 255, b: 0 },
            flags: Vec::new(),
        },
    ];
    let output = highlighter
        .colorize("foobar", &rules)
        .expect("highlight should succeed");
    assert_eq!(
        output,
        "\u{1b}[38;2;255;0;0mfoo\u{1b}[0m\u{1b}[38;2;0;255;0mbar\u{1b}[0m"
    );
}

#[test]
fn loads_rules_from_inline_and_file() {
    let provider = JsonRuleProvider;
    let mut file = NamedTempFile::new().expect("tempfile should be created");
    write!(file, r##"[{{"target":"bb","color":"#020202"}}]"##).expect("write config file");

    let rules = provider
        .load_rules(
            Some(r##"[{"target":"aa","color":"#010101"}]"##),
            Some(file.path()),
        )
        .expect("provider should parse both configs");

    assert_eq!(rules.len(), 2);
    assert_eq!(rules[0].target, "aa");
    assert_eq!(rules[1].target, "bb");
}

#[test]
fn returns_plain_input_when_no_rules_configured() {
    let usecase = ProcessInputUseCase::new(JsonRuleProvider, RegexHighlighter);
    let output = usecase
        .execute(None, None, "unchanged")
        .expect("no-rule processing should succeed");
    assert_eq!(output, "unchanged");
}

#[test]
fn fails_on_invalid_regex() {
    let highlighter = RegexHighlighter;
    let rules = vec![ColorRule {
        target: "(".to_string(),
        color: Color { r: 0, g: 0, b: 0 },
        flags: Vec::new(),
    }];
    let err = highlighter
        .colorize("abc", &rules)
        .expect_err("invalid regex");
    assert!(err.to_string().contains("invalid regex pattern"));
}

#[test]
fn applies_case_insensitive_flag() {
    let highlighter = RegexHighlighter;
    let rules = vec![ColorRule {
        target: "error".to_string(),
        color: Color { r: 255, g: 0, b: 0 },
        flags: vec!['i'],
    }];
    let output = highlighter
        .colorize("ERROR", &rules)
        .expect("case-insensitive highlight should succeed");
    assert_eq!(output, "\u{1b}[38;2;255;0;0mERROR\u{1b}[0m");
}

#[test]
fn accepts_uppercase_named_flags_in_config() {
    let provider = JsonRuleProvider;
    let rules = provider
        .load_rules(
            Some(
                r##"[{"target":"a.*b","color":"#010101","flags":["CASE_INSENSITIVE","DOTALL"]}]"##,
            ),
            None,
        )
        .expect("uppercase named flags should parse");
    assert_eq!(rules[0].flags, vec!['i', 's']);
}

#[test]
fn rejects_unsupported_flags_entry_in_config() {
    let provider = JsonRuleProvider;
    let err = provider
        .load_rules(
            Some(r##"[{"target":"a","color":"#010101","flags":["z"]}]"##),
            None,
        )
        .expect_err("unsupported flag should fail");
    assert!(err.to_string().contains("unsupported `flags` entry"));
}

#[test]
fn accepts_each_single_char_flag_in_config() {
    let provider = JsonRuleProvider;
    let rules = provider
        .load_rules(
            Some(
                r##"[
                {"target":"a","color":"#010101","flags":["i"]},
                {"target":"a","color":"#010101","flags":["m"]},
                {"target":"a","color":"#010101","flags":["s"]},
                {"target":"a","color":"#010101","flags":["R"]},
                {"target":"a","color":"#010101","flags":["U"]},
                {"target":"a","color":"#010101","flags":["u"]},
                {"target":"a","color":"#010101","flags":["x"]}
            ]"##,
            ),
            None,
        )
        .expect("all single-char flags should parse");

    assert_eq!(rules.len(), 7);
    assert_eq!(rules[0].flags, vec!['i']);
    assert_eq!(rules[1].flags, vec!['m']);
    assert_eq!(rules[2].flags, vec!['s']);
    assert_eq!(rules[3].flags, vec!['R']);
    assert_eq!(rules[4].flags, vec!['U']);
    assert_eq!(rules[5].flags, vec!['u']);
    assert_eq!(rules[6].flags, vec!['x']);
}

#[test]
fn accepts_each_uppercase_named_flag_in_config() {
    let provider = JsonRuleProvider;
    let rules = provider
        .load_rules(
            Some(
                r##"[
                {"target":"a","color":"#010101","flags":["CASE_INSENSITIVE"]},
                {"target":"a","color":"#010101","flags":["MULTILINE"]},
                {"target":"a","color":"#010101","flags":["DOTALL"]},
                {"target":"a","color":"#010101","flags":["CRLF"]},
                {"target":"a","color":"#010101","flags":["UNGREEDY"]},
                {"target":"a","color":"#010101","flags":["UNICODE"]},
                {"target":"a","color":"#010101","flags":["IGNORE_WHITESPACE"]}
            ]"##,
            ),
            None,
        )
        .expect("all uppercase named flags should parse");

    assert_eq!(rules.len(), 7);
    assert_eq!(rules[0].flags, vec!['i']);
    assert_eq!(rules[1].flags, vec!['m']);
    assert_eq!(rules[2].flags, vec!['s']);
    assert_eq!(rules[3].flags, vec!['R']);
    assert_eq!(rules[4].flags, vec!['U']);
    assert_eq!(rules[5].flags, vec!['u']);
    assert_eq!(rules[6].flags, vec!['x']);
}

#[test]
fn applies_multiline_flag() {
    let highlighter = RegexHighlighter;
    let rules = vec![make_rule("^error$", vec!['m'])];
    let output = highlighter
        .colorize("ok\nerror\nng", &rules)
        .expect("multiline should match line boundaries");
    assert_eq!(output, "ok\n\u{1b}[38;2;255;0;0merror\u{1b}[0m\nng");
}

#[test]
fn applies_dotall_flag() {
    let highlighter = RegexHighlighter;
    let rules = vec![make_rule("a.*b", vec!['s'])];
    let output = highlighter
        .colorize("a\nb", &rules)
        .expect("dotall should match newline");
    assert_eq!(output, "\u{1b}[38;2;255;0;0ma\nb\u{1b}[0m");
}

#[test]
fn applies_ungreedy_flag() {
    let highlighter = RegexHighlighter;
    let rules = vec![make_rule("a.*b", vec!['U'])];
    let output = highlighter
        .colorize("a1b2b", &rules)
        .expect("ungreedy should prefer shortest match");
    assert_eq!(output, "\u{1b}[38;2;255;0;0ma1b\u{1b}[0m2b");
}

#[test]
fn applies_ignore_whitespace_flag() {
    let highlighter = RegexHighlighter;
    let rules = vec![make_rule("e r r o r", vec!['x'])];
    let output = highlighter
        .colorize("error", &rules)
        .expect("x flag should ignore spaces in pattern");
    assert_eq!(output, "\u{1b}[38;2;255;0;0merror\u{1b}[0m");
}

#[test]
fn supports_unicode_flag() {
    let highlighter = RegexHighlighter;
    let rules = vec![make_rule("\\w+", vec!['u'])];
    let output = highlighter
        .colorize("こんにちは", &rules)
        .expect("unicode flag should compile and match unicode word chars");
    assert_eq!(output, "\u{1b}[38;2;255;0;0mこんにちは\u{1b}[0m");
}

#[test]
fn applies_combined_i_and_s_flags() {
    let highlighter = RegexHighlighter;
    let rules = vec![make_rule("error.*timeout", vec!['i', 's'])];
    let output = highlighter
        .colorize("ERROR\nTIMEOUT", &rules)
        .expect("i+s flags should be combinable");
    assert_eq!(output, "\u{1b}[38;2;255;0;0mERROR\nTIMEOUT\u{1b}[0m");
}

#[test]
fn applies_combined_m_and_r_flags() {
    let highlighter = RegexHighlighter;
    let rules = vec![make_rule("^error$", vec!['m', 'R'])];
    let output = highlighter
        .colorize("ok\r\nerror\r\nng", &rules)
        .expect("m+R flags should be combinable");
    assert_eq!(output, "ok\r\n\u{1b}[38;2;255;0;0merror\u{1b}[0m\r\nng");
}

#[test]
fn applies_combined_i_and_x_flags() {
    let highlighter = RegexHighlighter;
    let rules = vec![make_rule("E R R O R", vec!['i', 'x'])];
    let output = highlighter
        .colorize("error", &rules)
        .expect("i+x flags should be combinable");
    assert_eq!(output, "\u{1b}[38;2;255;0;0merror\u{1b}[0m");
}
