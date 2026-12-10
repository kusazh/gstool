#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // hide console window on Windows in release

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
  let native_options = eframe::NativeOptions {
    viewport: egui::ViewportBuilder::default()
      .with_inner_size([800.0, 600.0])
      .with_min_inner_size([740.0, 500.0]),
    ..Default::default()
  };
  eframe::run_native(
    &gstool::App::name(),
    native_options,
    Box::new(|cc| {
      egui_extras::install_image_loaders(&cc.egui_ctx);
      Ok(Box::new(gstool::App::new(cc)))
    }),
  )
}

#[cfg(target_arch = "wasm32")]
fn main() {
  wasm_bindgen_futures::spawn_local(async {
    if let Err(error) = gstool::web::start().await {
      if let Some(document) = web_sys::window().and_then(|window| window.document()) {
        if let Some(loading) = document.get_element_by_id("loading") {
          loading.set_text_content(Some(&format!(
            "启动失败，请刷新页面或更换支持 WebGL 的浏览器。\n{error:?}"
          )));
        }
      }
    }
  });
}
