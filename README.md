# Uiua Coder Pro

A coding console for the [Uiua](https://www.uiua.org) programming language that runs entirely in the browser. It is a sister app to Lua Coder Pro, with the same layout, themes, fonts and settings.

**Open it:** once GitHub Pages is turned on for this repository, the app is at `https://cemaccarthy.github.io/uiua/`.

## What it does

- Runs the real Uiua interpreter (version 0.19.1), compiled to WebAssembly. There is no server. Programs run in a background worker, so **Stop** (or Esc) ends any program, even an endless loop.
- Has a glyph bar with every primitive, coloured by kind. Hover over a glyph to see its name and what it does.
- Lets you type names instead of glyphs. `reverse range 5` becomes `⇌ ⇡ 5` when you run or press **Format** (Alt+F).
- Shows arrays that look like pictures as images, frame lists as animated GIFs, and sample lists as audio, each with a Save link.
- Keeps files in the browser, with a sidebar to create, import, rename, delete and download them. `~ "file.ua"` imports another file, and `&fras` / `&fwa` read and write files in the sidebar.
- Supplies input for `&sc` from the box under the output.
- Comes with 12 examples: arrays, functions, FizzBuzz, primes, text, the Mandelbrot set, a colour image, the Game of Life animation, sound, modules and files.
- Has 44 themes (dark, retro CRT and light) and 33 fonts, including Uiua386. Other settings cover font size, line numbers, the glyph bar, format on run, sounds and clearing output.

## Files

| File | What it is |
| --- | --- |
| `index.html` | The app |
| `worker.js` | Runs programs off the main thread |
| `uiua.wasm`, `uiua.js` | The Uiua interpreter and its JavaScript glue |
| `Uiua386.ttf` | The Uiua386 font, from the Uiua project |
| `icon.png` | The app icon |
| `build/` | The Rust source for `uiua.wasm` and a build script |

The app has to be served over http(s), for example from GitHub Pages. Opening `index.html` directly as a file does not work, because browsers do not allow WebAssembly or workers to load from `file://`. To try it locally, run `python3 -m http.server` in this folder and open http://localhost:8000.

## Rebuilding the interpreter

To move to a newer Uiua, change the version in `build/Cargo.toml` and run `build/build.sh`. It needs Rust with the `wasm32-unknown-unknown` target, `wasm-bindgen-cli` at the same version as the `wasm-bindgen` crate in `Cargo.lock`, and `wasm-opt` from Binaryen.

## Credits

Uiua is created by Kai Schmidt and contributors and is MIT licensed (see `build/LICENSE-uiua.txt`). The Uiua386 font comes from the Uiua project.
