#[wasm_bindgen]
pub fn gather_info(){
    let window: Window = web_sys::window(); //Corrigir fato de que 1: pode nao ter window, 2: pode nao ter apenas 1 window
    let screen_width = 
}