//! IsoFlow-rs command-line interface.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use colored::Colorize;
use isoflow_core::{BasicValidator, FinancialMessage, IsoFlowError, Validator};

#[derive(Parser)]
#[command(
    name = "isoflow",
    author = "Roberto de Souza <rabbittrix@hotmail.com>",
    version,
    about = "Privacy-first, local financial message validator for ISO 20022, MX, and SWIFT MT",
    long_about = "Validate and classify financial messages entirely on your machine. \
                  IsoFlow-rs performs no network I/O during validation—ideal for regulated \
                  environments and CI/CD pipelines."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Validate a message file (ISO 20022 XML, MX, or SWIFT MT).
    Validate {
        /// Path to the message file to validate.
        file_path: PathBuf,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            print_failure(&error);
            ExitCode::from(1)
        }
    }
}

fn run(cli: Cli) -> Result<(), RunError> {
    match cli.command {
        Commands::Validate { file_path } => validate_file(&file_path),
    }
}

fn validate_file(path: &Path) -> Result<(), RunError> {
    let payload = fs::read_to_string(path).map_err(|source| RunError::Io {
        path: path.to_path_buf(),
        source,
    })?;

    let message =
        FinancialMessage::detect_format(&payload).map_err(|source| RunError::Validation {
            path: path.to_path_buf(),
            source,
        })?;
    BasicValidator
        .validate(&message)
        .map_err(|source| RunError::Validation {
            path: path.to_path_buf(),
            source,
        })?;

    print_success(path, &message);
    Ok(())
}

fn print_success(path: &Path, message: &FinancialMessage) {
    let file_label = path.display();
    println!(
        "{} {}",
        "PASS".green().bold(),
        format!("{file_label} is valid.").green()
    );
    println!(
        "{} {}",
        "Format".bright_black(),
        format_label(message).cyan().bold()
    );
    println!(
        "{} {}",
        "Privacy".bright_black(),
        "validated locally (no network calls)".bright_black()
    );
}

fn print_failure(error: &RunError) {
    let (headline, detail, hint) = error.report();
    eprintln!("{} {}", "FAIL".red().bold(), headline.red().bold());
    eprintln!("{} {}", "Reason".bright_black(), detail.red());
    if let Some(hint) = hint {
        eprintln!("{} {}", "Hint".bright_black(), hint.yellow());
    }
}

#[derive(Debug)]
enum RunError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Validation {
        path: PathBuf,
        source: IsoFlowError,
    },
}

impl RunError {
    fn report(&self) -> (String, String, Option<String>) {
        match self {
            Self::Io { path, source } => {
                let headline = format!("could not read {}", path.display());
                let detail = source.to_string();
                let hint = (source.kind() == ErrorKind::NotFound).then(|| {
                    "file does not exist — try: cargo run -p isoflow-cli -- validate \
                     examples/messages/pacs008-mx.xml"
                        .to_owned()
                });
                (headline, detail, hint)
            }
            Self::Validation { path, source } => (
                format!("validation failed for {}", path.display()),
                source.to_string(),
                None,
            ),
        }
    }
}

fn format_label(message: &FinancialMessage) -> &'static str {
    match message {
        FinancialMessage::Iso20022(_) => "ISO 20022 XML",
        FinancialMessage::MxMessage(_) => "ISO 20022 MX",
        FinancialMessage::MtMessage(_) => "SWIFT MT",
    }
}