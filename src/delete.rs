use crate::{HashMap, PathBuf, fs};

pub fn delete_host(
    config_path: PathBuf,
    deleted_host: &Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear el HashMap
    let config_file = fs::read_to_string(&config_path)?;
    let mut config_content: HashMap<&str, &str> = serde_json::from_str(&config_file)?;

    // Borrar el host indicado
    if let Some(deleted) = deleted_host {
        match config_content.remove(deleted.as_str()) {
            Some(old_host) => println!("Host {}: {} Borrado!", deleted, old_host),
            None => {
                eprintln!("RCONNECT:");
                eprintln!("- El host que intentaba borrar no existia");
                return Err("Host inexistente".into());
            }
        }
        // Guardar la config
        let json_file = serde_json::to_string_pretty(&config_content)?;
        fs::write(&config_path, &json_file)?;
    } else {
        eprintln!("RCONNECT:");
        eprintln!("- No se han proporcionado hosts para borrar");
        return Err("Argumento faltante".into());
    }

    Ok(())
}
