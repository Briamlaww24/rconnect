use clap::{Parser, Subcommand, value_parser};
use dirs::config_dir;
use std::{
    collections::HashMap,
    fs::{self},
    path::PathBuf,
};

mod completions;
mod config;
mod input;
mod manage;
use crate::completions::install_completions;
use crate::config::create_config;
use crate::input::ask_input;
use crate::manage::{add_host, clean_hosts, connect, delete_host, list_host};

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
    Add {
        /// Nombre del nuevo host que sera asociado
        host: Option<String>,
        /// Usuario e ip del nuevo host que sera asociado
        ip: Option<String>,
        /// Puerto de conexión del host
        #[arg(long, default_value_t = 22, value_parser = value_parser!(u16).range(1..))]
        port: u16,
    },
    /// Borra hosts guardados, uso: rconnect delete <host>
    Delete {
        /// Nombre del host que sera borrado
        host: Option<String>,
    },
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
        Commands::Add { host, ip, port } => {
            let host = match host {
                Some(host) => host,
                None => ask_input("Ingrese el nombre del host: ")?.parse()?,
            };
            let ip = match ip {
                Some(ip) => ip,
                None => ask_input("Ingrese la ip del host que desea registrar: ")?.parse()?,
            };

            add_host(check_config, &host, &ip, port)?;
        }
        Commands::Delete { host } => {
            let host = match host {
                Some(host) => host,
                None => ask_input("Ingrese el nombre del host que desea borrar: ")?.parse()?,
            };
            delete_host(check_config, &host)?;
        }
        Commands::CleanHosts => {
            clean_hosts(check_config)?;
        }
        Commands::Completions => {
            install_completions()?;
        }
        Commands::Other(args) => {
            let action: &str = args[0].as_str();
            connect(check_config, action)?;
        }
    }

    Ok(())
}
