//! The document fonts the host serves, fetched once after the app starts from the folder `?fonts=`
//! names, `../fonts/` beside the app's own folder by default. A browser has no installed fonts to
//! draw a document with. These are the open fonts as wide as Word's own: Liberation for Times New
//! Roman, Arial and Courier New, and Carlito for Calibri; `wordcraft_fonts::word` picks among them.
//! Until they arrive, and without them, the bundled fonts stay in use.

use wasm_bindgen::{JsCast as _, JsValue};
use wasm_bindgen_futures::JsFuture;

/// The families, each with the start of its files' names.
const FAMILIES: [(&str, &str); 4] =
    [("Liberation Serif", "LiberationSerif"), ("Liberation Sans", "LiberationSans"), ("Liberation Mono", "LiberationMono"), ("Carlito", "Carlito")];

const STYLES: [&str; 4] = ["Regular", "Bold", "Italic", "BoldItalic"];

pub fn load(ctx: egui::Context, base: Option<String>) {
    let base = base.unwrap_or_else(|| "../fonts/".into());
    wasm_bindgen_futures::spawn_local(async move {
        match fetch_all(&base).await {
            // All at once: a family with only some of its styles would be drawn in the wrong one.
            Ok(files) => {
                wordcraft_fonts::FontDb::global().add_document_fonts(files);
                ctx.request_repaint();
            }
            Err(e) => log::warn!("document fonts stay off: {}", e.as_string().unwrap_or_else(|| format!("{e:?}"))),
        }
    });
}

async fn fetch_all(base: &str) -> Result<Vec<(Vec<u8>, String)>, JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    // Asked for together, then read one after the other.
    let asked: Vec<_> = FAMILIES
        .iter()
        .flat_map(|(family, file)| STYLES.map(|style| (*family, format!("{base}{file}-{style}.ttf"))))
        .map(|(family, url)| (family, JsFuture::from(window.fetch_with_str(&url)), url))
        .collect();
    let mut files = Vec::new();
    for (family, answer, url) in asked {
        let response: web_sys::Response = answer.await?.dyn_into()?;
        if !response.ok() {
            return Err(format!("HTTP {} for {url}", response.status()).into());
        }
        let bytes = JsFuture::from(response.array_buffer()?).await?;
        files.push((js_sys::Uint8Array::new(&bytes).to_vec(), family.to_string()));
    }
    Ok(files)
}
