//! The folder of the images sent to nodes: `sends/` in the extension's data
//! folder. Each send gets its own file, never overwritten: an agent may read
//! it long after.

use std::path::{Path, PathBuf};

use crate::application::{Sends, StoreError};

/// The folder, under the data folder.
pub const SENDS: &str = "sends";

/// The images sent, as files of one folder.
pub struct SendFolder {
    folder: PathBuf,
}

impl SendFolder {
    /// The folder `sends/` of `data_dir`, made absolute: the path laid in a
    /// node's input is read from the node's own folder.
    pub fn new(data_dir: &Path) -> Self {
        let folder = data_dir.join(SENDS);
        let folder = std::path::absolute(&folder).unwrap_or(folder);
        Self { folder }
    }
}

fn storage(error: std::io::Error) -> StoreError {
    StoreError::Storage(format!("cannot keep the image sent: {error}"))
}

impl Sends for SendFolder {
    fn keep(&self, stem: &str, extension: &str, bytes: &[u8]) -> Result<String, StoreError> {
        std::fs::create_dir_all(&self.folder).map_err(storage)?;
        let unique = uuid::Uuid::new_v4().simple().to_string();
        let path = self
            .folder
            .join(format!("{stem}-{}.{extension}", &unique[..12]));
        // `create_new`: a file never replaces another.
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .and_then(|mut file| std::io::Write::write_all(&mut file, bytes))
            .map_err(storage)?;
        Ok(path.to_string_lossy().into_owned())
    }

    fn discard(&self, path: &str) {
        let path = Path::new(path);
        // Only a file of this folder.
        if path.parent() == Some(self.folder.as_path()) {
            let _ = std::fs::remove_file(path);
        }
    }
}
