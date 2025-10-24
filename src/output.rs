use anyhow::Result;
use crate::config::Config;
use crate::input::Input;
use colored::*;
use serde_json::Value;

pub fn run(inputs: Vec<Input<'_>>, config: Config) -> Result<()> {
    for input in inputs {
        let content = input.content();
        let json: Value = serde_json::from_str(content)
            .map_err(|e| anyhow::anyhow!("Erro ao parsear JSON: {e}"))?;

        let mut output = if config.compact {
            serde_json::to_string(&json)?
        } else {
            serde_json::to_string_pretty(&json)?
        };

        if config.uppercase {
            output = output.to_uppercase();
        }

        if config.color_mode != "never" {
            println!("{}", output.green());
        } else {
            println!("{}", output);
        }
    }
    Ok(())
}
