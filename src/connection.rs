use crate::{HashMap, PathBuf, fs};
use std::process::Command;

pub fn connect(config_path: PathBuf, host: &str) -> Result<(), Box<dyn std::error::Error>> {
    // Leer la config y crear el HashMap
    let config_file = fs::read_to_string(&config_path)?;
    let config_content: HashMap<&str, &str> = serde_json::from_str(&config_file)?;

    if config_content.contains_key(host) {
        // Declarar el comando de conección
        let connection_var = Command::new("ssh").arg(config_content[host]).status()?;

        if !connection_var.success() {
            return Err(format!(
                "El intento de conexion SSH termino con codigo {:?}",
                connection_var.code()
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
