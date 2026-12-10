use std::path::{Path, PathBuf};

/// A selected file. Browsers provide a name and bytes, never a local filesystem path.
#[derive(Debug, Clone, PartialEq)]
pub struct InputFile {
  path: PathBuf,
  #[cfg(target_arch = "wasm32")]
  pub bytes: std::sync::Arc<[u8]>,
}

impl InputFile {
  #[cfg(not(target_arch = "wasm32"))]
  pub fn from_path(path: PathBuf) -> Self {
    Self { path }
  }

  #[cfg(target_arch = "wasm32")]
  pub fn from_bytes(name: &str, bytes: Vec<u8>) -> Self {
    let path = Path::new(name).file_name().unwrap_or_default().into();
    Self {
      path,
      bytes: bytes.into(),
    }
  }

  pub fn path(&self) -> &Path {
    &self.path
  }

  pub fn display_name(&self) -> String {
    self.path.to_string_lossy().into_owned()
  }
}
