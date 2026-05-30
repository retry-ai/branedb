mod error;
mod license;

use crate::license::{LicenseManager, LicenseResponse};
use clap::{Parser, Subcommand};
use console::style;
use inquire::{Confirm, Password, PasswordDisplayMode, Text};

#[derive(Parser)]
#[command(name = "branedb")]
#[command(about = "BraneDB command-line interface", long_about = None)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Authentication and license management
    Auth {
        #[command(subcommand)]
        command: AuthCommands,
    },
}

#[derive(Subcommand)]
enum AuthCommands {
    /// Register a new account
    Register {
        /// Email address (optional, will prompt if not provided)
        #[arg(short, long)]
        email: Option<String>,
        /// Plan to subscribe to (free, pro)
        #[arg(short, long, default_value = "free")]
        plan: String,
    },
    /// Login to an existing account
    Login {
        /// Email address (optional, will prompt if not provided)
        #[arg(short, long)]
        email: Option<String>,
    },
    /// Show current license status
    Status,
    /// Logout and clear credentials
    Logout,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Auth { command } => match command {
            AuthCommands::Register { email, plan } => {
                if let Err(e) = handle_register(email, plan) {
                    eprintln!("{} {}", style("Error:").red().bold(), e);
                    std::process::exit(1);
                }
            }
            AuthCommands::Login { email } => {
                if let Err(e) = handle_login(email) {
                    eprintln!("{} {}", style("Error:").red().bold(), e);
                    std::process::exit(1);
                }
            }
            AuthCommands::Status => {
                if let Err(e) = handle_status() {
                    eprintln!("{} {}", style("Error:").red().bold(), e);
                    std::process::exit(1);
                }
            }
            AuthCommands::Logout => {
                if let Err(e) = handle_logout() {
                    eprintln!("{} {}", style("Error:").red().bold(), e);
                    std::process::exit(1);
                }
            }
        },
    }
}

fn handle_register(email: Option<String>, plan: String) -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", style("BraneDB Registration").cyan().bold());
    println!();

    let email = match email {
        Some(e) => e,
        None => Text::new("Email:").prompt()?,
    };

    let password = Password::new("Password:")
        .with_display_mode(PasswordDisplayMode::Masked)
        .with_custom_confirmation_message("Confirm password:")
        .with_custom_confirmation_error_message("Passwords don't match")
        .prompt()?;

    println!();
    println!("Registering with plan: {}", style(&plan).yellow());

    let mut manager = LicenseManager::new()?;
    match manager.register(&email, &password, &plan) {
        Ok(license) => {
            println!();
            println!("{}", style("Registration successful!").green().bold());
            println!();
            print_license_info(&license);
            Ok(())
        }
        Err(e) => Err(format!("Registration failed: {}", e).into()),
    }
}

fn handle_login(email: Option<String>) -> Result<(), Box<dyn std::error::Error>> {
    println!("{}", style("BraneDB Login").cyan().bold());
    println!();

    let email = match email {
        Some(e) => e,
        None => Text::new("Email:").prompt()?,
    };

    let password = Password::new("Password:")
        .with_display_mode(PasswordDisplayMode::Masked)
        .without_confirmation()
        .prompt()?;

    let mut manager = LicenseManager::new()?;
    match manager.login(&email, &password) {
        Ok(license) => {
            println!();
            println!("{}", style("Login successful!").green().bold());
            println!();
            print_license_info(&license);
            Ok(())
        }
        Err(e) => Err(format!("Login failed: {}", e).into()),
    }
}

fn handle_status() -> Result<(), Box<dyn std::error::Error>> {
    let mut manager = LicenseManager::new()?;

    if manager.api_key().is_none() {
        println!("{}", style("Not logged in").yellow());
        println!();
        println!(
            "Run {} to create an account",
            style("branedb auth register").cyan()
        );
        println!("Run {} to login", style("branedb auth login").cyan());
        return Ok(());
    }

    println!("{}", style("BraneDB License Status").cyan().bold());
    println!();

    match manager.validate() {
        Ok(license) => {
            print_license_info(&license);
            Ok(())
        }
        Err(e) => Err(format!("Failed to validate license: {}", e).into()),
    }
}

fn handle_logout() -> Result<(), Box<dyn std::error::Error>> {
    let manager = LicenseManager::new()?;

    if manager.api_key().is_none() {
        println!("{}", style("Not logged in").yellow());
        return Ok(());
    }

    let confirm = Confirm::new("Are you sure you want to logout?")
        .with_default(false)
        .prompt()?;

    if confirm {
        manager.clear_credentials()?;
        println!("{}", style("Logged out successfully").green());
    } else {
        println!("Cancelled");
    }

    Ok(())
}

fn print_license_info(license: &LicenseResponse) {
    let tier_color = match license.tier.as_str() {
        "pro" => style(&license.tier).magenta().bold(),
        "enterprise" => style(&license.tier).blue().bold(),
        _ => style(&license.tier).white(),
    };

    println!("  {} {}", style("Tier:").dim(), tier_color);

    let doc_limit = if license.limits.max_documents < 0 {
        "unlimited".to_string()
    } else {
        license.limits.max_documents.to_string()
    };
    let edge_limit = if license.limits.max_edges < 0 {
        "unlimited".to_string()
    } else {
        license.limits.max_edges.to_string()
    };

    println!(
        "  {} {} documents, {} edges",
        style("Limits:").dim(),
        style(&doc_limit).yellow(),
        style(&edge_limit).yellow()
    );

    if license.valid {
        println!("  {} {}", style("Status:").dim(), style("valid").green());
    } else {
        println!("  {} {}", style("Status:").dim(), style("invalid").red());
    }

    if !license.valid_until.is_empty() {
        println!(
            "  {} {}",
            style("Valid until:").dim(),
            &license.valid_until
        );
    }
}
