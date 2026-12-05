#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

mod PixelEngine;
mod PixelUI;

use std::fs;
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;
use sdl3::pixels::Color;
use sdl3::render::{create_renderer, WindowCanvas, FRect, Texture};
use sdl3::surface::Surface;
use sdl3::timer::delay;
use sdl3::video::Window;
use serde_json::Value;
use crate::PixelEngine::basic::{mainCharacter, meshBox};
use crate::PixelEngine::pixelEngine;
use crate::PixelEngine::parse::{createEnvironmentFromJson, loadSaveFromJson};
use crate::PixelUI::pixelUI;

fn main() {
    let mut running = true;
    let videoSubsystem = sdl3::init().unwrap().video().unwrap();
    let mut window = videoSubsystem.window("Game", 1920, 1080).position_centered().resizable().opengl().build().unwrap();
    let mut renderer = create_renderer(window.clone(), None).unwrap();

    renderer.set_draw_color(Color::RGB(255, 255, 255));
    renderer.clear();
    renderer.present();

    let content = fs::read_to_string(&"src/Metadata/initialSave.json").unwrap();
    let data: Value = serde_json::from_str(&content).unwrap();
    //let mut file = File::create("src/Metadata/save.json").unwrap();
    //file.write_all(serde_json::to_string(&data).unwrap().as_bytes()).unwrap();
    while running {
        let mut textureVec = Vec::new();

        UILoop(&mut renderer, &window, &mut textureVec, &mut running);
        textureVec.clear();

        let surfaceMain = Surface::load_png("src/Assets/gameCharacter.png").unwrap();
        let mut textureMain = renderer.create_texture_from_surface(&surfaceMain).unwrap();
        textureMain.set_scale_mode(sdl3::render::ScaleMode::Nearest);
        textureVec.push(textureMain);

        let surfaceCrest = Surface::load_png("src/Assets/crest.png").unwrap();
        let mut textureCrest = renderer.create_texture_from_surface(&surfaceCrest).unwrap();
        textureCrest.set_scale_mode(sdl3::render::ScaleMode::Nearest);
        textureVec.push(textureCrest);

        let surfaceSword = Surface::load_png("src/Assets/mainSword.png").unwrap();
        let mut textureSword = renderer.create_texture_from_surface(&surfaceSword).unwrap();
        textureSword.set_scale_mode(sdl3::render::ScaleMode::Nearest);
        textureVec.push(textureSword);

        let save = loadSaveFromJson();

        gameLoop(&mut renderer, &mut window, &mut textureVec, save.0, save.1, save.2, save.3, &mut running);
    }
}

fn UILoop (renderer: &mut WindowCanvas, window: & Window, mut textureVec: &mut Vec<Texture>,running: &mut bool) {
    let mut pixelUI = pixelUI::new(textureVec, renderer);

    let surfaceMain = Surface::load_png("src/Assets/blank.png").unwrap();
    let mut textureMain = renderer.create_texture_from_surface(&surfaceMain).unwrap();
    textureMain.set_scale_mode(sdl3::render::ScaleMode::Nearest);
    textureVec.push(textureMain);

    let surfaceFore = Surface::load_png("src/Assets/blank.png").unwrap();
    let mut textureFore = renderer.create_texture_from_surface(&surfaceFore).unwrap();
    textureFore.set_scale_mode(sdl3::render::ScaleMode::Nearest);
    textureVec.push(textureFore);

    let meshBox = meshBox::new(0.0, 0.0, window.size_in_pixels().0 as f32, window.size_in_pixels().1 as f32, 4);

    let mut newEnv = false;

    while *running && !pixelUI.start {
        pixelUI.input(running, window, &meshBox);
        pixelUI.update(&mut newEnv);
        pixelUI.render(textureVec, renderer, window, &meshBox);

        renderer.set_draw_color(Color::RGB(0, 0, 0));
        renderer.present();
        renderer.clear()
    }
}

fn gameLoop(renderer: &mut WindowCanvas, window: &mut Window, mut textureVec: &mut Vec<Texture>, mainCharacter: mainCharacter, environmentFile: String, startX: f32, startY: f32, running: &mut bool) {
    let environment = createEnvironmentFromJson(PathBuf::from(Path::new(&("src/Metadata/".to_string() + &*environmentFile+ ".json"))), textureVec, renderer);

    let mut parentFunc = false;
    let backgroundLocation = environment.0[1].clone();
    let mut currentLocation = "".to_string();
    let mut currentLetter = 0;
    for letter in backgroundLocation.chars().rev() {
        currentLetter += 1;
        if letter == '/' {break}
        if currentLetter > 4 {
            currentLocation.push(letter);
        }
    }

    currentLocation = currentLocation.chars().rev().collect();

    for location in environment.0 {
        let surface = Surface::load_png(location).unwrap();
        let mut texture = renderer.create_texture_from_surface(&surface).unwrap();
        texture.set_scale_mode(sdl3::render::ScaleMode::Nearest);
        textureVec.push(texture);
    }

    let mut meshBox = environment.1;
    meshBox.x = startX;
    if meshBox.x == -1.0{
        meshBox.x = textureVec[meshBox.texturePos].width() as f32 - window.size_in_pixels().0 as f32 / 6.0;
    }
    meshBox.y = startY;
    if meshBox.y == -1.0{
        meshBox.y =  textureVec[meshBox.texturePos].height() as f32 - window.size_in_pixels().1 as f32 / 6.0;
    }
    meshBox.respawnCoords = (startX, startY);

    let mut pixelEngine = pixelEngine::new(meshBox, mainCharacter, environment.2, environment.6, environment.3, environment.4, environment.5, currentLocation);

    while *running && pixelEngine.alive && !parentFunc{
        let now = Instant::now();

        pixelEngine.input(window, &textureVec, running);
        pixelEngine.render(&textureVec, renderer, &window);
        pixelEngine.update(&mut textureVec, renderer, window, running, &mut parentFunc);

        renderer.present();
        renderer.clear();

        let mut elapsed = now.elapsed().as_nanos() as f32 / 1000000000.0;
        if elapsed.floor() > 16.0 {
            elapsed = 16.0;
        }
        let extraTime = 16 - elapsed.floor() as usize;
        delay(extraTime as u32);
    }

    let path = Path::new("src/Assets/DovesTypeText-Regular.ttf"); //here
    let ttfContext = sdl3::ttf::init().map_err(|e| e.to_string()).unwrap();
    let font = ttfContext.load_font(path, 100.0).expect("SDL_TTF failed to load font.");

    let gameOverSurface = font.render("You Died").blended(Color::RGB(150, 50, 50)).unwrap();
    let gameOverTexture = renderer.create_texture_from_surface(&gameOverSurface).unwrap();

    if *running && !parentFunc {
        delay(250);
        renderer.set_draw_color(Color::RGB(0, 0, 0));
        renderer.clear();


        let deathMsgRect = FRect::new(
            window.size_in_pixels().0 as f32 / 4.0,
            50.0,
            window.size_in_pixels().0 as f32 / 2.0,
            window.size_in_pixels().1 as f32 / 3.0,
        );

        renderer.copy(&gameOverTexture, None, deathMsgRect).unwrap();

        renderer.present();
        delay(1250);
    }
}

