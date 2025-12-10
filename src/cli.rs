use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct CityCli {
    #[command(subcommand)]
    command: Commands,
}

impl CityCli {
    pub fn run() {
        let cli = CityCli::parse();
        match cli.command {
            Commands::Open { path } => {
                
            }
        }
    }
}

#[derive(Subcommand, Debug)]
enum Commands {
    Open { path: String },
}
