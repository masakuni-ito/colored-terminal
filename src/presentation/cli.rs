use std::path::PathBuf;

use clap::Parser;

#[derive(Debug, Parser)]
#[command(name = "ct")]
#[command(about = "Color matched regex tokens from stdin", long_about = None)]
pub struct Cli {
    #[arg(long, value_name = "JSON")]
    pub config: Option<String>,
    #[arg(long = "config-file", value_name = "PATH")]
    pub config_file: Option<PathBuf>,
}

impl Cli {
    pub fn parse_args() -> Self {
        Self::parse()
    }
}
