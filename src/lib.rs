use std::{iter::Map, path::Path};
use wasm_bindgen::prelude::*;
use web_sys::*;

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
    sprite: String,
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

/*
OPTION: Utilizado quando um valor pode ou nao existir(NULL)
  Some() Tem o valor | None() Nao tem o valor
  ---------------------------------------------------------- 
RESULT: Utilizado quando uma operacao pode falhar(ler arquivo)
  Ok() Tem o valor | Err() Deu errado, motivo
  */
pub fn fetch_w_dims() -> Result<(i32, i32), String> {
    let to_str = |_| String::from("Failed to fetch window information");
    let window = match web_sys::window() {
        Some(w) => w,
        None => return Err(String::from("Failed to fetch window information")),
    };
    
    let width = window.inner_width()
        .map_err(to_str)?
        .as_f64()
        .unwrap_or(0.0) as i32;

    let height = window.inner_height()
        .map_err(to_str)?
        .as_f64()
        .unwrap_or(0.0) as i32;

    Ok((width, height))
    //Ok((width, height))

}
/*
Operator ?: 
1. If Ok, unwraps value and continues execution
2. If Err, Stop function and return err to caller
Ok_or_else:
1. My function needs to return a Result, but i have an option,
converts it to Result, if some, Ok, if None, Err
map_err:
1. Mapping values to another value, in this case, mapping Err to a String
unwrap_or() Apenas um valor padrao  caso conversion falhe, nao retorna erro apenas valor
*/

/* DEFAULT: Spawns olny one cat at the top of the screen */


//Map that MAPS STRING to PATH MAYBE??
#[wasm_bindgen]
pub fn load_sprites() -> Result<String, Err> {
    let sprites = Path::new("/assets");

    let sprites_iterator = match sprites.read_dir() {
        Ok(it) => it,
        Err(e) => return Err(String::from("ERROR: unable to read assets directory"))
    };

    for sprite in sprites_iterator {

    }


    Ok(String::from("Sprites Loaded"))
}

#[wasm_bindgen]
pub fn spawn() -> Result<String, Err> {

    let current_sprite = String::from("assets/still.png");

    let (screen_width, screen_height) = match fetch_w_dims() {
        Ok(v) => v,
        Err(e) => return Err(e),
    };

    let mut gatinho = Neko {
        waiting: false,
        x: screen_width,
        y: screen_height,
        distance: 0,
        count: 0,
        min: 0,
        max: 0,
        state: 0,
        sprite: current_sprite,
    };
    Ok(String::from("Gatinho has been spawned"))
}
