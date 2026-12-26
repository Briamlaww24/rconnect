use crate::{HashMap, fs};
use dirs::config_dir;

pub fn create_config() -> Result<(), Box<dyn std::error::Error>> {
    // Resolver la carpeta .config del SO
    let base_config = config_dir().ok_or("No se ha encontrado carpeta de configuración")?;
    let app_dir = base_config.join("rconnect");

    // Crear la carpeta si no existe
    fs::create_dir_all(&app_dir)?;

    //Crear archivo de configuración
    let config_path = app_dir.join("rconfig.json");
    let config_content: HashMap<String, Vec<String>> = HashMap::new();

    // Escribirlo en el sistema
    let json_file = serde_json::to_string_pretty(&config_content)?;
    fs::write(&config_path, &json_file)?;

    Ok(())
}
