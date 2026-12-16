use crate::{HashMap, PathBuf, fs};

pub fn add_host(
    config_path: PathBuf,
    new_host: &Option<String>,
    new_ip: &Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    // Leer el config y crear un HashMap
    let config_file = fs::read_to_string(&config_path)?;
    let mut config_content: HashMap<&str, &str> = serde_json::from_str(&config_file)?;

    // Insertar el nuevo host en el HashMap
    if let (Some(host), Some(ip)) = (new_host, new_ip) {
        // Lanzar error si la key ya existe en la config
        if config_content.contains_key(host.as_str()) {
            eprintln!("RCONNECT:");
            eprintln!("- El nombre de host que se intentaba añadir ya existe");
            return Err("Dato Duplicado".into());
        }
        config_content.insert(host.as_str(), ip.as_str());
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
