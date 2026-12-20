use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn services_json(category: &str) -> String {
    pharma_core::services_json(category)
}

#[wasm_bindgen]
pub fn checklist_count(ids_csv: &str) -> usize {
    pharma_core::checklist_count(ids_csv)
}

#[wasm_bindgen]
pub fn address() -> String {
    pharma_core::ADDRESS.to_string()
}

#[wasm_bindgen]
pub fn maps_url() -> String {
    pharma_core::MAPS_URL.to_string()
}
