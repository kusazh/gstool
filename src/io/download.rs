use std::{
  io::{Cursor, Write},
  path::{Component, PathBuf},
};

pub struct OutputFile {
  pub path: PathBuf,
  pub bytes: Vec<u8>,
}

pub struct Download {
  pub name: String,
  pub bytes: Vec<u8>,
  pub file_count: usize,
}

impl Download {
  /// Preserve a single binary verbatim; package multiple outputs with their slot directories.
  pub fn prepare(mut files: Vec<OutputFile>) -> Result<Self, String> {
    let file_count = files.len();
    if file_count == 0 {
      return Err("没有可下载的文件。".into());
    }
    if file_count == 1 {
      let file = files.pop().unwrap();
      let name = file
        .path
        .file_name()
        .ok_or("输出文件名无效。")?
        .to_string_lossy()
        .into_owned();
      return Ok(Self {
        name,
        bytes: file.bytes,
        file_count,
      });
    }

    let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options =
      zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for file in files {
      let mut parts = Vec::new();
      for component in file.path.components() {
        match component {
          Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
          Component::CurDir => {}
          _ => return Err("输出文件路径必须是相对路径。".into()),
        }
      }
      let name = parts.join("/");
      archive
        .start_file(name, options)
        .map_err(|e| format!("打包失败：{e}"))?;
      archive
        .write_all(&file.bytes)
        .map_err(|e| format!("打包失败：{e}"))?;
    }
    let bytes = archive
      .finish()
      .map_err(|e| format!("打包失败：{e}"))?
      .into_inner();
    Ok(Self {
      name: "GSTool_输出.zip".into(),
      bytes,
      file_count,
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::io::Read;

  #[test]
  fn single_binary_is_not_changed_or_zipped() {
    let bytes = vec![0, 255, 128, 1];
    let result = Download::prepare(vec![OutputFile {
      path: "./黄金太阳_转换.sav".into(),
      bytes: bytes.clone(),
    }])
    .unwrap();
    assert_eq!(result.name, "黄金太阳_转换.sav");
    assert_eq!(result.bytes, bytes);
    assert_eq!(result.file_count, 1);
  }

  #[test]
  fn archive_preserves_unicode_slot_paths_and_binary_content() {
    let files = vec![
      OutputFile {
        path: "存档_输出/存档01（通关）/密码文本.txt".into(),
        bytes: "あいうえお".as_bytes().to_vec(),
      },
      OutputFile {
        path: "存档_输出/存档02/密码内存转储.dmp".into(),
        bytes: vec![0, 255, 128],
      },
    ];
    let expected: Vec<_> = files
      .iter()
      .map(|file| (file.path.to_string_lossy().into_owned(), file.bytes.clone()))
      .collect();
    let result = Download::prepare(files).unwrap();
    assert_eq!(result.file_count, 2);
    let mut archive = zip::ZipArchive::new(Cursor::new(result.bytes)).unwrap();
    assert_eq!(archive.len(), expected.len());
    for (name, bytes) in expected {
      let mut actual = Vec::new();
      archive
        .by_name(&name)
        .unwrap()
        .read_to_end(&mut actual)
        .unwrap();
      assert_eq!(actual, bytes);
    }
  }

  #[test]
  fn archive_rejects_paths_outside_the_download() {
    assert!(
      Download::prepare(vec![
        OutputFile {
          path: "../escape.txt".into(),
          bytes: vec![]
        },
        OutputFile {
          path: "safe.txt".into(),
          bytes: vec![]
        },
      ])
      .is_err()
    );
  }
}
