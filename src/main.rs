mod app;
mod args_helper;
mod fs;

use app::App;
use std::io;
use args_helper::{get_program_args};
use fs::{DirEntry, DirEntryContentError};


fn main() -> io::Result<()> {
    let args= get_program_args();
    let start_path = args.start_path;
    let start_entry = DirEntry::new(start_path);
    let content = start_entry.get_content();
    
    ratatui::run(|terminal| App::default().run(terminal))
}

