#[cfg(not(target_arch = "wasm32"))]
use jiff::{Unit, ZonedDateTime};

#[cfg(not(target_arch = "wasm32"))]
pub fn now() -> String {
  let now = ZonedDateTime::now().round(Unit::Millisecond).unwrap();
  // https://docs.rs/jiff/latest/jiff/fmt/strtime/index.html
  now.strftime("%Y/%m/%d %T%.3f").to_string()
}

#[cfg(target_arch = "wasm32")]
pub fn now() -> String {
  let date = js_sys::Date::new_0();
  format!(
    "{:04}/{:02}/{:02} {:02}:{:02}:{:02}.{:03}",
    date.get_full_year(),
    date.get_month() + 1,
    date.get_date(),
    date.get_hours(),
    date.get_minutes(),
    date.get_seconds(),
    date.get_milliseconds()
  )
}
