use std::{collections::HashMap, fs::{self, File}, io::Read, iter::Map, path::{self, Path}};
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
pub fn update(_gatinho: Neko) {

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
}

pub fn load_sprites() -> Result<HashMap<String, String>, String> {
    let sprites = Path::new("/assets");

    let sprite_dir = sprites.read_dir()
        .map_err(|e| e.to_string())?;

    let mut sprite_map: HashMap<String, String> = HashMap::new();

    for sprite_entry in sprite_dir {
        let entry = sprite_entry
            .map_err(|e| format!("Failed to read diretory entry: {}", e))?;
        
        let path = entry.path();

        if !path.is_file() {
            continue;
        }

        let contents = fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read file: {:?}: {}", path, e))?;

        let filename = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or_else(|| format!("Invalid filename: {:?}", path))?
            .to_string();

        sprite_map.insert(filename, contents);
    }

    Ok(sprite_map)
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
