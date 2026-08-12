use std::path::Path;
use wasm_bindgen::prelude::*;
use web_sys::*;
use std::io;

#[wasm_bindgen] //WASM Translator, grants that functions in RUST can be used in the web/js
struct Neko {
    waiting: bool,
    x: i32,
    y: i32, 
    distance: i32,
    count: i32,
    min: i32,
    max: i32,
    state: i32,
}

#[wasm_bindgen]
struct Config {
    speed: i32,
    scale: f32,
    mouse_passthrought: bool,
}

const WIDTH: i32 = 32;
const HEIGHT: i32 = 32;

#[wasm_bindgen]
pub fn update(gatinho: Neko) {

}

/* DEFAULT: Spawns olny one cat at the top of the screen */
#[wasm_bindgen]
pub fn spawn() {

    let window = web_sys::window();
    let screen_width = 

    println!("Screen info - Width: {}, Height: {}", screen_width, screen_height);
    let mut current_sprite = Path::new("assets/still.png");
    
    let mut gatinho = Neko {
        waiting: false,
        x: screen_width,
        y: screen_height,
        distance: 0,
        count: 0,
        min: 0,
        max: 0,
        state: 0,
    };
}
