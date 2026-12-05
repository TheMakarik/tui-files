use dirs::home_dir;
use std::path::{PathBuf};
use std::env;

pub struct Args{
    pub start_path: PathBuf
}
pub fn get_program_args() -> Args {
    let start_path = env::args().nth(1).map(PathBuf::from);
    let home_dir = home_dir().expect("Не удалось прочитать путь к домашнему каталогу");
    let path = start_path.unwrap_or(home_dir);

    Args {start_path: path}
}