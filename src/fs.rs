use std::fs;
use std::io::{self, ErrorKind};
use std::path::PathBuf;

const UNIX_HIDDEN_FILES_START: char = '.';

pub enum DirEntryContentError {
    NoAccess,
    UnknownIoError(io::Error),
}

#[derive(Debug, Default)]
pub struct DirEntry {
    pub path: PathBuf,
}


impl DirEntry {
    pub fn new(path: impl Into<PathBuf>) -> DirEntry {
        DirEntry { path: path.into() }
    }

    pub fn is_hidden(&self) -> bool {
        self.path.exists() && self.path.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with(UNIX_HIDDEN_FILES_START))
    }

    pub fn get_content(&self) -> Result<Vec<DirEntry>, DirEntryContentError> {
        assert!(self.path.is_dir(), "Можно получить содержимое только каталога");

        let mut dir_content_vec: Vec<DirEntry> = Vec::new();
        let read_dir_result = fs::read_dir(&self.path);
        match read_dir_result {
            Ok(read_dir) => {
                for entry_result in read_dir {
                    match entry_result {
                        Ok(entry) => {
                            let dir_entry = DirEntry::new(entry.path());
                            dir_content_vec.push(dir_entry);
                        }
                        Err(error) => {
                            return Err(DirEntryContentError::UnknownIoError(error))
                        }
                    }
                }
                Ok(dir_content_vec)
            }
            Err(error) if error.kind() == ErrorKind::PermissionDenied => {
                Err(DirEntryContentError::NoAccess)
            }
            Err(error) => Err(DirEntryContentError::UnknownIoError(error)),
        }
    }
}
