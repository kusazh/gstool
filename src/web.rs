use std::{cell::RefCell, path::PathBuf};

use wasm_bindgen::{JsCast, prelude::*};

use crate::io::{
  InputFile,
  download::{Download, OutputFile},
};

#[wasm_bindgen(module = "/web/platform.js")]
extern "C" {
  #[wasm_bindgen(catch, js_name = chooseFile)]
  async fn choose_file_js(max_size: u32) -> Result<JsValue, JsValue>;

  #[wasm_bindgen(catch, js_name = downloadFile)]
  fn download_file(name: &str, bytes: &[u8]) -> Result<(), JsValue>;
}

thread_local! {
  static OUTPUTS: RefCell<Vec<OutputFile>> = const { RefCell::new(Vec::new()) };
  static RUNNER: RefCell<Option<eframe::WebRunner>> = const { RefCell::new(None) };
}

fn error_text(error: &JsValue) -> String {
  error
    .as_string()
    .or_else(|| {
      js_sys::Reflect::get(error, &"message".into())
        .ok()?
        .as_string()
    })
    .unwrap_or_else(|| "浏览器操作失败，请重试。".into())
}

pub async fn choose_file() -> Result<Option<InputFile>, String> {
  let file = choose_file_js(crate::core::rom::format::MAX_ROM_SIZE as u32)
    .await
    .map_err(|error| error_text(&error))?;
  if file.is_null() {
    return Ok(None);
  }
  let name = js_sys::Reflect::get(&file, &"name".into())
    .map_err(|error| error_text(&error))?
    .as_string()
    .ok_or("无法读取文件名。")?;
  let bytes = js_sys::Reflect::get(&file, &"bytes".into()).map_err(|error| error_text(&error))?;
  Ok(Some(InputFile::from_bytes(
    &name,
    js_sys::Uint8Array::new(&bytes).to_vec(),
  )))
}

pub fn stage_output(path: PathBuf, bytes: Vec<u8>) {
  OUTPUTS.with_borrow_mut(|files| files.push(OutputFile { path, bytes }));
}

pub fn clear_outputs() {
  OUTPUTS.with_borrow_mut(Vec::clear);
}

pub fn take_download() -> Result<Option<Download>, String> {
  let files = OUTPUTS.with_borrow_mut(std::mem::take);
  if files.is_empty() {
    Ok(None)
  } else {
    Download::prepare(files).map(Some)
  }
}

pub fn show_download(ui: &mut egui::Ui, download: &Download) -> Result<(), String> {
  let mut result = Ok(());
  ui.group(|ui| {
    ui.label(format!(
      "最近生成：{} 个文件（{:.1} KiB）",
      download.file_count,
      download.bytes.len() as f64 / 1024.0
    ));
    if ui.button(format!("下载 {}", download.name)).clicked() {
      result = download_file(&download.name, &download.bytes).map_err(|error| error_text(&error));
    }
  });
  result
}

pub async fn start() -> Result<(), JsValue> {
  let document = web_sys::window()
    .ok_or("浏览器窗口不可用")?
    .document()
    .ok_or("页面不可用")?;
  let canvas = document
    .get_element_by_id("gstool_canvas")
    .ok_or("未找到画布")?
    .dyn_into::<web_sys::HtmlCanvasElement>()?;
  let runner = eframe::WebRunner::new();
  runner
    .start(
      canvas,
      eframe::WebOptions::default(),
      Box::new(|cc| {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert(
          "gstool_cjk".into(),
          std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/GSToolCJK.ttf"
          ))),
        );
        for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
          fonts
            .families
            .entry(family)
            .or_default()
            .push("gstool_cjk".into());
        }
        cc.egui_ctx.set_fonts(fonts);
        Ok(Box::new(crate::App::new(cc)))
      }),
    )
    .await?;
  if let Some(loading) = document.get_element_by_id("loading") {
    loading.remove();
  }
  // The runner owns event listeners for the lifetime of this page.
  RUNNER.with_borrow_mut(|active| *active = Some(runner));
  Ok(())
}
