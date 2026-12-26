use crate::{HashMap, PathBuf, fs};
use std::process::Command;

pub fn list_host(config_path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear el Hashmap
    let config_file = fs::read_to_string(&config_path)?;
    let config_content: HashMap<String, Vec<String>> = serde_json::from_str(&config_file)?;

    if !config_content.is_empty() {
        println!("LISTA DE HOSTS:");
        for (host, info) in &config_content {
            println!("{}: {} | puerto: {}", host, info[0], info[1]);
        }
    } else {
        eprintln!("RCONNECT:");
        eprintln!("- Aun no hay hosts asociados");
        return Err("Diccionario vacio".into());
    }

    Ok(())
}

pub fn add_host(
    config_path: PathBuf,
    new_host: &String,
    new_ip: &String,
    port: u16,
) -> Result<(), Box<dyn std::error::Error>> {
    // Leer el config y crear un HashMap
    let config_file = fs::read_to_string(&config_path)?;
    let mut config_content: HashMap<String, Vec<String>> = serde_json::from_str(&config_file)?;

    // Insertar el nuevo host en el HashMap

    // Lanzar error si la key ya existe en la config
    if config_content.contains_key(new_host.as_str()) {
        eprintln!("RCONNECT:");
        eprintln!("- El nombre de host que se intentaba añadir ya existe");
        return Err("Dato Duplicado".into());
    }
    config_content.insert(
        new_host.to_string(),
        vec![new_ip.to_string(), port.to_string()],
    );
    // Guardar la config
    let json_file = serde_json::to_string_pretty(&config_content)?;
    fs::write(&config_path, &json_file)?;
    println!(
        "Nuevo Host Añadido! \nNombre: {} \nIp: {}",
        new_host, new_ip
    );

    Ok(())
}

pub fn delete_host(
    config_path: PathBuf,
    deleted_host: &String,
) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear el HashMap
    let config_file = fs::read_to_string(&config_path)?;
    let mut config_content: HashMap<String, Vec<String>> = serde_json::from_str(&config_file)?;

    // Borrar el host indicado

    match config_content.remove(deleted_host.as_str()) {
        Some(old_host) => println!("Host {}: {} Borrado!", deleted_host, old_host[0]),
        None => {
            eprintln!("RCONNECT:");
            eprintln!("- El host que intentaba borrar no existia");
            return Err("Host inexistente".into());
        }
    }
    // Guardar la config
    let json_file = serde_json::to_string_pretty(&config_content)?;
    fs::write(&config_path, &json_file)?;

    Ok(())
}

pub fn connect(config_path: PathBuf, host: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear el HashMap
    let config_file = fs::read_to_string(&config_path)?;
    let config_content: HashMap<String, Vec<String>> = serde_json::from_str(&config_file)?;

    if config_content.contains_key(host) {
        // Declarar el comando de conección
        let connection_var = Command::new("ssh")
            .arg(&config_content[host][0])
            .arg("-p")
            .arg(&config_content[host][1])
            .status()?;

        if !connection_var.success() {
            return Err(format!(
                "El intento de conexion SSH termino con codigo {:?}",
                connection_var.code().unwrap()
            )
            .into());
        }
    } else {
        eprintln!("RCONNECT:");
        eprintln!("- El host al que intenta conectarse no existe");
        return Err("Host Invalido".into());
    }

    Ok(())
}

pub fn clean_hosts(config_path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear el HashMap
    let config_content: HashMap<&str, &str> = HashMap::new();
    let json_file = serde_json::to_string_pretty(&config_content)?;
    fs::write(&config_path, &json_file)?;

    println!("RCONNECT:");
    println!("- Todos los hosts han sido removidos");

    Ok(())
}
