use crate::{HashMap, PathBuf, fs};
use serde_json;

pub fn clean_hosts(config_path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear el HashMap
    let config_content: HashMap<&str, &str> = HashMap::new();
    let json_file = serde_json::to_string_pretty(&config_content)?;
    fs::write(&config_path, &json_file)?;

    println!("RCONNECT:");
    println!("- Todos los hosts han sido removidos");

    Ok(())
}
