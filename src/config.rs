#[derive(Debug)]
pub struct Config<'a> {
    pub color_mode: &'a str,
    pub compact: bool,
    pub uppercase: bool,
    pub interactive_output: bool,
}