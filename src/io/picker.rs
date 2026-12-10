use egui::{Id, Ui};

use super::InputFile;

/// Poll an asynchronous browser selection; desktop dialogs stay synchronous.
pub fn pick_file(ui: &mut Ui, id: Id, clicked: bool) -> Option<InputFile> {
  #[cfg(not(target_arch = "wasm32"))]
  {
    let _ = (ui, id);
    clicked
      .then(|| rfd::FileDialog::new().pick_file())
      .flatten()
      .map(InputFile::from_path)
  }

  #[cfg(target_arch = "wasm32")]
  {
    #[derive(Clone, Default)]
    struct Selection {
      pending: bool,
      file: Option<InputFile>,
      error: Option<String>,
    }

    let mut selection = ui
      .ctx()
      .data_mut(|data| data.get_temp::<Selection>(id))
      .unwrap_or_default();
    let file = selection.file.take();
    if let Some(error) = &selection.error {
      ui.colored_label(ui.visuals().error_fg_color, error);
    }
    if clicked && !selection.pending {
      selection.pending = true;
      selection.error = None;
      let ctx = ui.ctx().clone();
      wasm_bindgen_futures::spawn_local(async move {
        let result = crate::web::choose_file().await;
        let mut selection = Selection::default();
        match result {
          Ok(file) => selection.file = file,
          Err(error) => selection.error = Some(error),
        }
        ctx.data_mut(|data| data.insert_temp(id, selection));
        ctx.request_repaint();
      });
    }
    if selection.pending {
      ui.spinner();
    }
    ui.ctx().data_mut(|data| data.insert_temp(id, selection));
    file
  }
}
