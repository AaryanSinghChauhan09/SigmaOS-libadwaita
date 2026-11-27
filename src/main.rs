#![forbid(unsafe_code)]
use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(name = "libadwaita", about = "SigmaOS libadwaita UI toolkit")]
struct Cli { #[command(subcommand)] cmd: Commands }
#[derive(Subcommand)]
enum Commands { List, Status }
fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List   => println!("libadwaita: no entries configured."),
        Commands::Status => println!("libadwaita: ready."),
    }
}
