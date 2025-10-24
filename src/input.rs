use anyhow::{Context, Result};
use std::fs;
use std::io::{self, Read};
use std::path::Path;

pub enum Input<'a> {
    File(&'a Path, String),
    Stdin(String),
}

pub fn new_file_input(path: &Path) -> Result<Input<'_>> {
    let content = fs::read_to_string(path)
        .with_context(|| format!("Erro ao ler arquivo: {}", path.display()))?;
    Ok(Input::File(path, content))
}

pub fn new_stdin_input() -> Result<Input<'static>> {
    let mut buffer = String::new();
    io::stdin()
        .read_to_string(&mut buffer)
        .context("Erro ao ler da entrada padrão")?;
    Ok(Input::Stdin(buffer))
}

impl<'a> Input<'a> {
    pub fn content(&self) -> &str {
        match self {
            Input::File(_, s) | Input::Stdin(s) => s,
        }
    }
}
