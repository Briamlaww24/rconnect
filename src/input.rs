use std::{cell::RefCell, io, path::PathBuf};

use rustyline::{DefaultEditor, config::Configurer, error::ReadlineError};

thread_local! {
    // Se conserva el editor y su historial entre todos los prompts del proceso.
    static EDITOR: RefCell<Option<(DefaultEditor, PathBuf)>> = const { RefCell::new(None) };
}

fn read_line(prompt: &str) -> Result<String, ReadlineError> {
    EDITOR.with(|editor| {
        let mut editor = editor.borrow_mut();
        if editor.is_none() {
            let history_path = dirs::config_dir()
                .ok_or_else(|| io::Error::other("No se encontró la carpeta de configuración"))?
                .join("odoo-dev")
                .join("input-history");
            let history_dir = history_path
                .parent()
                .expect("la ruta de historial siempre tiene una carpeta padre");
            std::fs::create_dir_all(history_dir).map_err(ReadlineError::Io)?;

            let mut readline = DefaultEditor::new()?;
            readline.set_max_history_size(50)?;
            // Si el historial aún no existe, el editor empieza vacío.
            let _ = readline.load_history(&history_path);
            *editor = Some((readline, history_path));
        }

        let (readline, history_path) = editor.as_mut().expect("editor initialized above");
        let input = readline.readline(prompt)?;
        if !input.trim().is_empty() {
            readline.add_history_entry(input.as_str())?;
            readline.save_history(history_path)?;
        } else {
            return Err(ReadlineError::Io(io::Error::other("entrada vacia")));
        }
        Ok(input.trim().to_owned())
    })
}

pub fn ask_input(question: &str) -> Result<String, ReadlineError> {
    read_line(question)
}
