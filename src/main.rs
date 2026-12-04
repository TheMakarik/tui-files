mod fs;
use fs::*;

fn main() {
    clear();
    let start_folder = DirEntry::new("/home/themakarik");
    let content_res = start_folder.get_content();
    match content_res {
        Ok(content) => {
            for entry in content {
                let folder_or_file_text = if entry.path.is_dir() {"Каталог"} else {"Файл"};
                println!("Файл: {0} является {1}", entry.path.to_str().unwrap(), folder_or_file_text);
            }
        }
        Err(e) => {
            match_dir_entry_content_res(e);
        }
    }
}

fn match_dir_entry_content_res(result: DirEntryContentError) {
    match result {
        DirEntryContentError::NoAccess => {
            println!("Нет доступа к файлу!");
        }
    }
}

fn clear() {
    print!("\x1b[2J\x1b[1;1H");
}
