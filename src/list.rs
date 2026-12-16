use crate::{HashMap, PathBuf, fs};

pub fn list_host(config_path: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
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
