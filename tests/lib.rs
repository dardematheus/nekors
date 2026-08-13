// wasm-pack test --headless --firefox   # ou --chrome

#![cfg(target_arch = "wasm32")]

use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn fetch_w_dims_returns_dimensions() {
    let dims = nekors::fetch_w_dims().expect("Must obtain window dimensions");
    let (width, height) = dims;
    assert!(width > 0, "width must be positive, value: {width}");
    assert!(height > 0, "altura deve ser positiva, veio: {height}");
}

#[wasm_bindgen_test]
fn fetch_w_dims_is_ok_in_browser() {
    let result = nekors::fetch_w_dims();
    assert!(result.is_ok(), "esperava Ok em navegador, veio Err");
}

#[wasm_bindgen_test]
fn spawn_returns_ok_zero() {
    let result = nekors::spawn();
    assert!(result.is_ok(), "spawn deveria retornar Ok em navegador");
    assert_eq!(result.unwrap(), 0);
}
