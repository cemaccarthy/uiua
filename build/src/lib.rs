//! A small bridge between the Uiua interpreter and the Uiua Coder web app.
//!
//! `run` executes a program and streams everything it produces back to the page through
//! the global JavaScript function `uiuaEmit(kind, text, bytes)`, where kind is one of
//! "out", "err", "diag", "png", "gif", "wav", "svg" or "file".

use std::{any::Any, collections::BTreeMap, path::Path, sync::Mutex};

use uiua::{
    format::{format_str, FormatConfig},
    media::{image_to_bytes, SmartOutput},
    PrimClass, PrimDoc, Primitive, Report, ReportFragment, ReportKind, SysBackend, Uiua,
};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = uiuaEmit)]
    fn emit(kind: &str, text: &str, bytes: &[u8]);
}

#[derive(Default)]
struct WebSys {
    stdin: Mutex<Vec<String>>,
    files: Mutex<BTreeMap<String, Vec<u8>>>,
}

fn norm(path: &str) -> String {
    let p = path.replace('\\', "/");
    let p = p.trim_start_matches("./").trim_start_matches('/');
    p.to_string()
}

impl SysBackend for WebSys {
    fn any(&self) -> &dyn Any {
        self
    }
    fn any_mut(&mut self) -> &mut dyn Any {
        self
    }
    fn print_str_stdout(&self, s: &str) -> Result<(), String> {
        emit("out", s, &[]);
        Ok(())
    }
    fn print_bytes_stdout(&self, bytes: &[u8]) -> Result<(), String> {
        emit("out", &String::from_utf8_lossy(bytes), &[]);
        Ok(())
    }
    fn print_str_stderr(&self, s: &str) -> Result<(), String> {
        emit("err", s, &[]);
        Ok(())
    }
    fn print_bytes_stderr(&self, bytes: &[u8]) -> Result<(), String> {
        emit("err", &String::from_utf8_lossy(bytes), &[]);
        Ok(())
    }
    fn print_str_trace(&self, s: &str) {
        emit("diag", s, &[]);
    }
    fn show(&self, value: uiua::Value) -> Result<(), String> {
        show_value(value, self);
        Ok(())
    }
    fn scan_line_stdin(&self) -> Result<Option<String>, String> {
        let mut lines = self.stdin.lock().unwrap();
        Ok(if lines.is_empty() {
            None
        } else {
            Some(lines.remove(0))
        })
    }
    fn scan_stdin(&self, count: Option<usize>) -> Result<Vec<u8>, String> {
        let mut lines = self.stdin.lock().unwrap();
        let all = lines.join("\n");
        lines.clear();
        let bytes = all.into_bytes();
        Ok(match count {
            Some(n) if n < bytes.len() => {
                let rest = String::from_utf8_lossy(&bytes[n..]).to_string();
                *lines = rest.split('\n').map(Into::into).collect();
                bytes[..n].to_vec()
            }
            _ => bytes,
        })
    }
    fn var(&self, _name: &str) -> Option<String> {
        None
    }
    fn term_size(&self) -> Result<(usize, usize), String> {
        Ok((80, 24))
    }
    fn file_exists(&self, path: &str) -> bool {
        let p = norm(path);
        let files = self.files.lock().unwrap();
        files.contains_key(&p) || files.keys().any(|k| k.starts_with(&format!("{p}/")))
    }
    fn is_file(&self, path: &str) -> Result<bool, String> {
        Ok(self.files.lock().unwrap().contains_key(&norm(path)))
    }
    fn list_dir(&self, path: &str) -> Result<Vec<String>, String> {
        let p = norm(path);
        let prefix = if p.is_empty() || p == "." {
            String::new()
        } else {
            format!("{p}/")
        };
        let mut out: Vec<String> = Vec::new();
        for k in self.files.lock().unwrap().keys() {
            if let Some(rest) = k.strip_prefix(&prefix) {
                let first = rest.split('/').next().unwrap_or(rest).to_string();
                if !out.contains(&first) {
                    out.push(first);
                }
            }
        }
        Ok(out)
    }
    fn delete(&self, path: &str) -> Result<(), String> {
        let p = norm(path);
        self.files.lock().unwrap().remove(&p);
        emit("del", &p, &[]);
        Ok(())
    }
    fn file_read_all(&self, path: &Path) -> Result<Vec<u8>, String> {
        let p = norm(&path.to_string_lossy());
        (self.files.lock().unwrap().get(&p).cloned())
            .ok_or_else(|| format!("File not found: {p}"))
    }
    fn file_write_all(&self, path: &Path, contents: &[u8]) -> Result<(), String> {
        let p = norm(&path.to_string_lossy());
        self.files.lock().unwrap().insert(p.clone(), contents.to_vec());
        emit("file", &p, contents);
        Ok(())
    }
    fn sleep(&self, seconds: f64) -> Result<(), String> {
        let end = uiua::now() + seconds.clamp(0.0, 60.0);
        while uiua::now() < end {}
        Ok(())
    }
    fn show_image(&self, image: image::DynamicImage, label: Option<&str>) -> Result<(), String> {
        let bytes = image_to_bytes(&image, image::ImageFormat::Png)?;
        emit("png", label.unwrap_or(""), &bytes);
        Ok(())
    }
    fn show_gif(&self, gif_bytes: Vec<u8>, label: Option<&str>) -> Result<(), String> {
        emit("gif", label.unwrap_or(""), &gif_bytes);
        Ok(())
    }
    fn show_apng(&self, apng_bytes: Vec<u8>, label: Option<&str>) -> Result<(), String> {
        emit("png", label.unwrap_or(""), &apng_bytes);
        Ok(())
    }
    fn play_audio(&self, wave_bytes: Vec<u8>, label: Option<&str>) -> Result<(), String> {
        emit("wav", label.unwrap_or(""), &wave_bytes);
        Ok(())
    }
    fn audio_sample_rate(&self) -> u32 {
        44100
    }
}

fn show_value(value: uiua::Value, backend: &dyn SysBackend) {
    match SmartOutput::from_value(value, 16.0, backend) {
        SmartOutput::Normal(s) => emit("out", &format!("{s}\n"), &[]),
        SmartOutput::Png(b, l) | SmartOutput::Apng(b, l) => {
            emit("png", &l.unwrap_or_default(), &b)
        }
        SmartOutput::Gif(b, l) => emit("gif", &l.unwrap_or_default(), &b),
        SmartOutput::Wav(b, l) => emit("wav", &l.unwrap_or_default(), &b),
        SmartOutput::Svg { svg, .. } => emit("svg", &svg, &[]),
    }
}

fn report_text(report: &Report) -> String {
    let mut s = String::new();
    for frag in &report.fragments {
        match frag {
            ReportFragment::Plain(t)
            | ReportFragment::Faint(t)
            | ReportFragment::Fainter(t)
            | ReportFragment::Colored(t, _) => s.push_str(t),
            ReportFragment::Newline => s.push('\n'),
        }
    }
    s
}

fn report_kind(report: &Report) -> &'static str {
    for frag in &report.fragments {
        if let ReportFragment::Colored(_, kind) = frag {
            return match kind {
                ReportKind::Error => "err",
                _ => "diag",
            };
        }
    }
    "diag"
}

/// Run a program. `files_json` is a JSON object of file name to text, `stdin` is the input text.
/// Returns true if it finished without error.
#[wasm_bindgen]
pub fn run(code: &str, main_name: &str, files_json: &str, stdin: &str) -> bool {
    let sys = WebSys::default();
    {
        let mut files = sys.files.lock().unwrap();
        if let Ok(map) = serde_json::from_str::<BTreeMap<String, String>>(files_json) {
            for (k, v) in map {
                files.insert(norm(&k), v.into_bytes());
            }
        }
        files.insert(norm(main_name), code.as_bytes().to_vec());
        if !stdin.is_empty() {
            *sys.stdin.lock().unwrap() = stdin.split('\n').map(Into::into).collect();
        }
    }
    let mut env = Uiua::with_backend(sys);
    let result = env.run_str(code);
    // Whatever is left on the stack is shown first, then any error, as in the Uiua pad
    let stack = env.take_stack();
    for value in stack {
        show_value(value, env.backend());
    }
    let ok = match result {
        Ok(mut comp) => {
            for d in comp.take_diagnostics() {
                emit("diag", &format!("{}\n", report_text(&d.report())), &[]);
            }
            true
        }
        Err(e) => {
            let r = e.report();
            emit(report_kind(&r), &format!("{}\n", report_text(&r)), &[]);
            false
        }
    };
    for r in env.take_reports() {
        emit(report_kind(&r), &format!("{}\n", report_text(&r)), &[]);
    }
    ok
}

/// Format code: turns primitive names into glyphs. Returns JSON {ok, code} or {ok, error}.
#[wasm_bindgen]
pub fn format(code: &str) -> String {
    match format_str(code, &FormatConfig::default()) {
        Ok(out) => serde_json::json!({"ok": true, "code": out.output}).to_string(),
        Err(e) => serde_json::json!({"ok": false, "error": report_text(&e.report())}).to_string(),
    }
}

fn class_name(c: PrimClass) -> String {
    match c {
        PrimClass::Sys(_) => "Sys".into(),
        c => format!("{c:?}"),
    }
}

/// Every primitive as JSON: name, glyph, ascii, class, args, outputs, modifier args and a short description.
#[wasm_bindgen]
pub fn primitives() -> String {
    let list: Vec<_> = Primitive::non_deprecated()
        .map(|p| {
            serde_json::json!({
                "name": p.name(),
                "glyph": p.glyph().map(|c| c.to_string()),
                "ascii": p.ascii().map(|a| a.to_string()),
                "class": class_name(p.class()),
                "args": p.args(),
                "outputs": p.outputs(),
                "margs": p.modifier_args(),
                "doc": PrimDoc::from(p).short_text().to_string(),
                "exp": p.is_experimental(),
            })
        })
        .collect();
    serde_json::Value::Array(list).to_string()
}

#[wasm_bindgen]
pub fn version() -> String {
    uiua::VERSION.into()
}
