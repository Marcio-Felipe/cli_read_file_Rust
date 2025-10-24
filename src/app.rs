use anyhow::Result;
use clap::{Arg, ArgMatches, Command};
use std::io::IsTerminal;
use std::path::Path;

use crate::config::Config;
use crate::input::{new_file_input, new_stdin_input, Input};

pub struct App {
    pub matches: ArgMatches,
    pub interactive_output: bool,
}

impl App {
    pub fn new() -> Result<Self> {
        let interactive_output = std::io::stdout().is_terminal();

        let matches = Command::new("jsoncat")
            .version("0.1.0")
            .about("Pretty-prints JSON files or stdin with color")
            .arg(
                Arg::new("file")
                    .help("Arquivo JSON de entrada (ou use stdin)")
                    .index(1),
            )
            .arg(
                Arg::new("color")
                    .long("color")
                    .default_value("auto")
                    .value_parser(["always", "never", "auto"])
                    .help("Controla colorização"),
            )
            .arg(
                Arg::new("compact")
                    .short('c')
                    .long("compact")
                    .help("Compacta o JSON (sem espaços)")
                    .action(clap::ArgAction::SetTrue),
            )
            .arg(
                Arg::new("uppercase")
                    .short('u')
                    .long("uppercase")
                    .help("Mostra tudo em MAIÚSCULAS")
                    .action(clap::ArgAction::SetTrue),
            )
            .get_matches();

        Ok(Self {
            matches,
            interactive_output,
        })
    }

    pub fn inputs(&self) -> Result<Vec<Input<'_>>> {
        let file = self.matches.get_one::<String>("file");
        let input = if let Some(file) = file {
            new_file_input(Path::new(file))
        } else {
            new_stdin_input()
        }?;
        Ok(vec![input])
    }


    pub fn config(&self, _inputs: &[Input]) -> Result<Config> {
        let color_mode = self.matches.get_one::<String>("color").map(|s| s.as_str()).unwrap_or("auto");
        let compact = self.matches.get_flag("compact");
        let uppercase = self.matches.get_flag("uppercase");

        Ok(Config{
            color_mode : color_mode.into(),
            compact,
            uppercase,
            interactive_output: self.interactive_output,
        })

    }
}
