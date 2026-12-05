use std::path::Path;
use sdl3::pixels::Color;
use sdl3::render::{FRect, Texture, WindowCanvas};
use sdl3::video::Window;
use crate::PixelEngine::basic::meshBox;
use crate::PixelUI::button::{buttonTrait, sceneButton};

mod button;

pub struct pixelUI {
    scene: String,
    pub start: bool,
    sceneButtons: Vec<sceneButton>
}

impl pixelUI {
    pub fn new (textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas) -> pixelUI {
        let mut sceneButtons = Vec::new();

        buildScene(&mut sceneButtons, "home".to_string(), textureVec, renderer);

        pixelUI {
            scene: "home".to_string(),
            start: false,
            sceneButtons,
        }
    }

    pub fn input (&mut self, running: &mut bool, window: &Window, meshBox: &meshBox) {
        let mut eventPump = sdl3::init().unwrap().event_pump().unwrap();

        for button in self.sceneButtons.iter_mut() {
            button.asButton().input(&eventPump, window, meshBox);
        }

        for event in eventPump.poll_iter() {
            use sdl3::event::Event;
            match event {
                Event::Quit { .. } =>  {
                    *running = false;
                }
                _ => {}
            }
        }
    }

    pub fn update (&mut self, newEnv: &mut bool) {
        if self.scene == "start" {
            self.start = true;
        }
        for button in self.sceneButtons.iter_mut() {
            button.update(&mut self.scene, newEnv)
        }
    }

    pub fn render (&mut self, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas, window: &Window, meshBox: &meshBox) {
        for button in self.sceneButtons.iter_mut() {
            button.asButton().render(renderer, textureVec, meshBox, window);
        }

        match self.scene.as_str() {
            "home" => {
                let path = Path::new("src/Assets/pixel-cowboy2.ttf"); //here
                let ttfContext = sdl3::ttf::init().map_err(|e| e.to_string()).unwrap();
                let font = ttfContext.load_font(path, 100.0).expect("SDL_TTF failed to load font.");



                let h = 330.0;
                let w = h*0.4*6.0;
                let y = -30.0 ;
                let x = (window.size_in_pixels().0 as f32 - w)/2.0;

                let textHitbox = FRect::new(x, y, w, h);

                let textSurface = font.render("Beacon").blended(Color::RGB(255, 255, 185)).unwrap();
                let textTexture = renderer.create_texture_from_surface(&textSurface).unwrap();

                renderer.copy(&textTexture, None, textHitbox).unwrap();
            }
            _ => {}
        }
    }
}

fn buildScene(sceneButtons: &mut Vec<sceneButton>, scene: String, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas) {
    let path = Path::new("src/Assets/DovesTypeText-Regular.ttf"); //here
    let ttfContext = sdl3::ttf::init().map_err(|e| e.to_string()).unwrap();
    let font = ttfContext.load_font(path, 100.0).expect("SDL_TTF failed to load font.");

    match scene.as_str() {
        "home" => {
            sceneButtons.push(sceneButton::new(
                "start".to_string(),
                120.0,
                300.0,
                300.0,
                70.0,
                textureVec.len(),
                "Play".to_string(),
                renderer,
                textureVec,
                &font
            ));
            sceneButtons.push(sceneButton::new(
                "settings".to_string(),
                120.0,
                400.0,
                400.0,
                70.0,
                textureVec.len(),
                "Settings".to_string(),
                renderer,
                textureVec,
                &font
            ));
            sceneButtons.push(sceneButton::new(
                "credits".to_string(),
                120.0,
                500.0,
                370.0,
                70.0,
                textureVec.len(),
                "Credits".to_string(),
                renderer,
                textureVec,
                &font
            ))
        }
        _ => {}
    }
}