use vajra::{decrypt_url as core_decrypt_url, encrypt_url as core_encrypt_url};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn encrypt_url(url: &str, password: &str) -> Result<String, JsValue> {
    core_encrypt_url(url, password).map_err(|error| JsValue::from_str(&error.to_string()))
}

#[wasm_bindgen]
pub fn decrypt_url(token: &str, password: &str) -> Result<String, JsValue> {
    core_decrypt_url(token, password).map_err(|error| JsValue::from_str(&error.to_string()))
}
