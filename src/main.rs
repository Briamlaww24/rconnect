use clap::{Parser, Subcommand};
use dirs::config_dir;
use std::{
    collections::HashMap,
    fs::{self},
    path::PathBuf,
};

mod add;
mod clean;
mod completions;
mod config;
mod connection;
mod delete;
mod list;
use crate::add::add_host;
use crate::clean::clean_hosts;
use crate::completions::install_completions;
use crate::config::create_config;
use crate::connection::connect;
use crate::delete::delete_host;
use crate::list::list_host;

// Autocompletado de linea de comandos
#[derive(Parser)]
#[command(name = "rconnect")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}
#[derive(Subcommand)]
enum Commands {
    /// Lista todos los hosts guardados
    List,
    /// Añade nuevos hosts, uso: rconnect add <host> <ip>
    Add { host: String, ip: String },
    /// Borra hosts guardados, uso: rconnect delete <host>
    Delete { host: String },
    /// Borra todos los hosts guardados
    CleanHosts,
    /// Genera la configuracion de autocompletado
    Completions,

    #[command(external_subcommand)]
    Other(Vec<String>),
}

// Inicio del programa
fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Comprobar si existe archivo de configuracion
    let check_config = config_dir()
        .ok_or("No se ha encontrado carpeta de configuración")?
        .join("rconnect")
        .join("rconfig.json");

    // Si no existe genera archivo de configuración
    if !check_config.exists() {
        create_config()?;
    }

    // Argumentos de linea de comandos
    let cli = Cli::parse();

    match cli.command {
        Commands::List => {
            list_host(check_config)?;
        }
        Commands::Add { host, ip } => {
            add_host(check_config, &Some(host), &Some(ip))?;
        }
        Commands::Delete { host } => {
            delete_host(check_config, &Some(host))?;
        }
        Commands::CleanHosts => {
            clean_hosts(check_config)?;
        }
        Commands::Completions => {
            install_completions()?;
        }
        Commands::Other(args) => {
            let action: &str = args[0].as_str();
            connect(check_config, &action)?;
        }
    }

    Ok(())
}
