use dialoguer::{Input, Select};
mod dashboard;
pub use dashboard::dashboard;
use recova_security::{Error, Result};
pub const LOGO: &str = r" ____  _____ ____ _____     ___
██████╗ ███████╗ ██████╗ ██████╗ ██╗   ██╗ █████╗ 
██╔══██╗██╔════╝██╔════╝██╔═══██╗██║   ██║██╔══██╗
██████╔╝█████╗  ██║     ██║   ██║██║   ██║███████║
██╔══██╗██╔══╝  ██║     ██║   ██║╚██╗ ██╔╝██╔══██║
██║  ██║███████╗╚██████╗╚██████╔╝ ╚████╔╝ ██║  ██║
╚═╝  ╚═╝╚══════╝ ╚═════╝ ╚═════╝   ╚═══╝  ╚═╝  ╚═╝";

pub fn heading() {
    eprintln!("{LOGO}\nOFFLINE  |  Adeagbo Josiah  | T  github.com/intellidevelopers\n")
}
pub fn choose(label: &str, items: &[&str]) -> Result<usize> {
    Select::new()
        .with_prompt(label)
        .items(items)
        .default(0)
        .interact_opt()
        .map_err(|_| Error::Io)?
        .ok_or(Error::Cancel)
}
pub fn input(label: &str) -> Result<String> {
    Input::new()
        .with_prompt(label)
        .interact_text()
        .map_err(|_| Error::Io)
}
pub fn colors(enabled: bool) {
    console::set_colors_enabled(enabled);
    console::set_colors_enabled_stderr(enabled)
}
