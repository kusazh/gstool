#[cfg(not(target_arch = "wasm32"))]
mod clipboard;
#[cfg(any(target_arch = "wasm32", test))]
pub mod download;
mod dyrati;
mod input;
mod path;
pub mod picker;
mod read;
pub mod render;
mod write;

#[cfg(not(target_arch = "wasm32"))]
pub use clipboard::clipboard_get_text;
pub use input::InputFile;

#[cfg(not(target_arch = "wasm32"))]
pub use path::input_dir;
pub use path::{
  derived_output_dir, patched_rom_file_name, resolve_output_dir_multi, resolve_output_dir_single,
  slot_dir_name, suffixed_file_name,
};

pub use read::{analyze_rom_file, classify_rom_file, read_bytes, read_text};

pub use write::{
  write_cheat_code, write_converted_password_text, write_memory_dump, write_named_bytes,
  write_password_data_text, write_password_text,
};

pub use dyrati::{sheet_from_password_bytes, sheet_from_password_data, sheet_from_save_slot};
