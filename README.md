# gstool
A simple GUI tool for Golden Sun and Golden Sun: The Lost Age.  
Golden Sun Chinese Fan Translation 2022-202?

## Web version

The web version uses Rust and egui compiled to WebAssembly. Password export,
save conversion, custom character names, Chinese translation patches, and
password injection all run locally in your browser. Your files are never uploaded.

Try it online: <https://kus.ai/gstool/>

### Run locally

Install the current stable Rust toolchain, then run:

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.21.14 --locked
trunk serve
```

Open <http://127.0.0.1:8080>.

To create a production build:

```sh
trunk build --release --locked
```

Serve the generated `dist/` directory with any static web server. Asset URLs are
relative, so hosting under a subdirectory is supported. Use HTTP or HTTPS;
opening the HTML file directly is not supported.

### Usage

- Select a save, password text, memory dump, or ROM file to import it.
- Password text can also be pasted into the text box and loaded directly.
- Run the selected operation, then download the result. Single files keep their
  original format; multiple files are packaged as a ZIP with save slot directories.
- The browser version uses downloads instead of local output directories and
  never overwrites the original files. Refreshing the page clears loaded data
  and results that have not been downloaded.
- Chinese and Japanese fonts are bundled with the app; no font service is required.

The web version is primarily designed for desktop browsers with WebAssembly and
WebGL support. Processing large ROMs can briefly pause the interface.

Run the desktop version with `cargo run`. Run the download packaging regression
tests with `cargo test --locked`.
