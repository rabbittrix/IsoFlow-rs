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
    println!("{}", "✓ Validation Successful".green().bold());
    println!(
        "  {} {}",
        "Format detected:".bright_black(),
        format_detected(message).cyan()
    );
    println!(
        "  {} {}",
        "File path:".bright_black(),
        file_label.to_string().white()
    );
    println!(
        "  {} {}",
        "Status:".bright_black(),
        "Well-formed and structurally valid".green()
    );
}

fn print_failure(error: &RunError) {
    let (file_path, detail, hint) = error.report();
    eprintln!("{}", "✗ Validation Failed".red().bold());
    eprintln!(
        "  {} {}",
        "Error details:".bright_black(),
        detail.red()
    );
    eprintln!(
        "  {} {}",
        "File path:".bright_black(),
        file_path.red()
    );
    if let Some(hint) = hint {
        eprintln!(
            "  {} {}",
            "Hint:".bright_black(),
            hint.yellow()
        );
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
                let file_path = path.display().to_string();
                let detail = source.to_string();
                let hint = (source.kind() == ErrorKind::NotFound).then(|| {
                    "try examples/messages/pacs008-mx.xml".to_owned()
                });
                (file_path, detail, hint)
            }
            Self::Validation { path, source } => (
                path.display().to_string(),
                format_validation_error(source),
                None,
            ),
        }
    }
}

fn format_detected(message: &FinancialMessage) -> String {
    let (variant, message_type) = match message {
        FinancialMessage::Iso20022(_) => ("Iso20022", "ISO 20022"),
        FinancialMessage::MxMessage(_) => ("MxMessage", "ISO 20022 MX"),
        FinancialMessage::MtMessage(_) => ("MtMessage", "SWIFT MT"),
    };
    format!("{variant} {{ message_type: \"{message_type}\" }}")
}

fn format_validation_error(error: &IsoFlowError) -> String {
    match error {
        IsoFlowError::ValidationFailed(message)
            if message.contains("missing text block `{4:`")
                || message.contains("missing basic header block `{1:`") =>
        {
            "Invalid SWIFT MT structure: missing mandatory blocks {1} or {4}".to_owned()
        }
        other => other.to_string(),
    }
}