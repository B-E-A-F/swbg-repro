use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[derive(Serialize, Deserialize)]
pub struct Options {
    pub my_field: String,
    pub another_field: i32,
}

#[wasm_bindgen]
#[derive(Clone)]
pub struct Example;

#[wasm_bindgen]
impl Example {
    #[wasm_bindgen(js_name = processOptions)]
    pub fn process_options(options: JsValue) -> Result<String, JsValue> {
        let options: Options = serde_wasm_bindgen::from_value(options)
            .map_err(|e| JsValue::from_str(&format!("{e:?}")))?;
        Ok(format!(
            "Processed: {} and {}",
            options.my_field, options.another_field
        ))
    }
}
