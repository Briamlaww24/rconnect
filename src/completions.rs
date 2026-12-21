use clap::CommandFactory;
use clap_complete::{Shell, generate};
use std::{env, fs};

use crate::Cli;

pub fn install_completions() -> Result<(), Box<dyn std::error::Error>> {
    // Detectar el shell
    let user_shell = env::var("SHELL").unwrap_or_default();
    let shell = user_shell.rsplit('/').next().unwrap_or("bash");

    let (shell_type, path) = match shell {
        "zsh" => (
            Shell::Zsh,
            dirs::home_dir()
                .unwrap()
                .join(".oh-my-zsh/custom/plugins/zsh-completions/src/_rconnect"),
        ),
        "fish" => (
            Shell::Fish,
            dirs::home_dir()
                .unwrap()
                .join(".config/fish/completions/rconnect.fish"),
        ),
        _ => (
            Shell::Bash,
            dirs::home_dir()
                .unwrap()
                .join(".local/share/bash-completion/completions/rconnect"),
        ),
    };

    // Crear carpeta si esta no existe
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    // Escribir el script
    let mut file = fs::File::create(&path)?;
    generate(shell_type, &mut Cli::command(), "rconnect", &mut file);

    // Printar mensaje de exito
    println!("RCONNECT:");
    println!("- Completions instalados en {}", path.display());
    if shell == "fish" {
        println!("- Abra una nueva terminal para recargar las completions")
    } else {
        println!("- Ejecuta source ~/.{}rc", shell);
    }
    println!("- Nota: Para shells zsh solo funciona si posee 'oh-my-zsh'");

    Ok(())
}
