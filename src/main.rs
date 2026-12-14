use dirs::config_dir;
use serde_json;
use std::{
    collections::HashMap,
    env::args,
    fs::{self},
    path::PathBuf,
    process::Command,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Comprobar si existe archivo de configuracion
    let check_config = config_dir()
        .ok_or("No se ha encontrado carpeta de configuración")?
        .join("rconnect")
        .join("rconfig.json");

    // Si no existe genera archivo de configuración
    if !check_config.exists() {
        create_config()?;
    } else {
    }

    // Argumentos de linea de comandos
    let action = args().nth(1).expect("No se han proporcionado acciones");

    match action.as_str() {
        "into" => {
            let host = args().nth(2).expect("No se ah proporcionado un host");
            connect(check_config, &host.as_str())?;
        }
        "add" => {
            let host = args().nth(2).expect("No se ah proporcionado un host");
            let ip = args().nth(3).expect("No se ah proporcionado una ip");
            add_host(check_config, Some(&host), Some(&ip))?;
        }
        "delete" => {
            let host = args().nth(2).expect("No se ah proporcionado un host");
            delete_host(check_config, Some(&host))?;
        }
        "clean_hosts" => {
            clean_hosts(check_config)?;
        }
        "list" => {
            list_host(check_config)?;
        }
        _ => {
            eprintln!("USAGE:");
            eprintln!("into -> Conectarse a hosts guardados: rconnect into <nombre>");
            eprintln!("list -> Listar todos los hosts guardados: rconnect list");
            eprintln!("add -> Añadir nuevos hosts: rconnect add <nombre> <ip>");
            eprintln!("delete -> Borrar hosts guardados: rconnect delete <nombre>");
            eprintln!("clean_hosts -> Borrar todos los hosts guardados: rconnect clean_hosts");
        }
    }

    Ok(())
}

fn create_config() -> Result<(), Box<dyn std::error::Error>> {
    // Resolver la carpeta .config del SO
    let base_config = config_dir().ok_or("No se ha encontrado carpeta de configuración")?;
    let app_dir = base_config.join("rconnect");

    // Crear la carpeta si no existe
    fs::create_dir_all(&app_dir)?;

    //Crear archivo de configuración
    let config_path = app_dir.join("rconfig.json");
    let config_content: HashMap<&str, &str> = HashMap::new();

    // Escribirlo en el sistema
    let json_file = serde_json::to_string_pretty(&config_content)?;
    fs::write(&config_path, &json_file)?;

    Ok(())
}

fn add_host(
    config_path: PathBuf,
    new_host: Option<&str>,
    new_ip: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    // Leer el config y crear un HashMap
    let config_file = fs::read_to_string(&config_path)?;
    let mut config_content: HashMap<&str, &str> = serde_json::from_str(&config_file)?;

    // Insertar el nuevo host en el HashMap
    if let (Some(host), Some(ip)) = (new_host, new_ip) {
        // Lanzar error si la key ya existe en la config
        if config_content.contains_key(host) {
            eprintln!("RCONNECT:");
            eprintln!("- El nombre de host que se intentaba añadir ya existe");
            return Err("Dato Duplicado".into());
        }
        config_content.insert(host, ip);
        // Guardar la config
        let json_file = serde_json::to_string_pretty(&config_content)?;
        fs::write(&config_path, &json_file)?;
        println!("Nuevo Host Añadido! \nNombre: {} \nIp: {}", host, ip);
    } else {
        eprintln!("RCONNECT:");
        eprintln!("- No se han pasado nuevos host para añadir");
        return Err("Argumentos insuficientes".into());
    }

    Ok(())
}

fn delete_host(
    config_path: PathBuf,
    deleted_host: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear el HashMap
    let config_file = fs::read_to_string(&config_path)?;
    let mut config_content: HashMap<&str, &str> = serde_json::from_str(&config_file)?;

    // Borrar el host indicado
    if let Some(deleted) = deleted_host {
        match config_content.remove(deleted) {
            Some(old_host) => println!("Host {:?} Borrado!", old_host),
            None => {
                eprintln!("RCONNECT:");
                eprintln!("- El host que intentaba borrar no existia");
            }
        }
        // Guardar la config
        let json_file = serde_json::to_string_pretty(&config_content)?;
        fs::write(&config_path, &json_file)?;
    }

    Ok(())
}

fn connect(config_path: PathBuf, host: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear el HashMap
    let config_file = fs::read_to_string(&config_path)?;
    let config_content: HashMap<&str, &str> = serde_json::from_str(&config_file)?;

    let mut connection_var = Command::new("ssh");
    connection_var.arg(config_content[host]).status()?;

    Ok(())
}

fn list_host(config_path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear el Hashmap
    let config_file = fs::read_to_string(&config_path)?;
    let config_content: HashMap<&str, &str> = serde_json::from_str(&config_file)?;

    if !config_content.is_empty() {
        println!("LISTA DE HOSTS:");
        for (host, ip) in &config_content {
            println!("{}: {}", &host, &ip);
        }
    } else {
        eprintln!("RCONNECT:");
        eprintln!("- Aun no hay hosts asociados");
        return Err("Diccionario vacio".into());
    }

    Ok(())
}

fn clean_hosts(config_path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear el HashMap
    let config_content: HashMap<&str, &str> = HashMap::new();
    let json_file = serde_json::to_string_pretty(&config_content)?;
    fs::write(&config_path, &json_file)?;

    println!("RCONNECT:");
    println!("- Todos los hosts han sido removidos");

    Ok(())
}
