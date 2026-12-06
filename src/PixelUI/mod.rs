use std::path::Path;
use sdl3::mouse::MouseButton;
use sdl3::pixels::Color;
use sdl3::render::{FRect, Texture, WindowCanvas};
use sdl3::video::Window;
use crate::PixelEngine::basic::meshBox;
use crate::PixelUI::button::{buttonTrait, deleteButton, sceneButton};

mod button;

pub struct pixelUI {
    pub(crate) scene: String,
    pub start: bool,
    sceneButtons: Vec<sceneButton>,
    deleteButtons: Vec<deleteButton>,
}

impl pixelUI {
    pub fn new (textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas) -> pixelUI {
        let mut sceneButtons = Vec::new();
        let mut deleteButtons = Vec::new();

        buildScene(&mut sceneButtons, &mut deleteButtons, &"home".to_string(), textureVec, renderer);

        pixelUI {
            scene: "home".to_string(),
            start: false,
            sceneButtons,
            deleteButtons,
        }
    }

    pub fn input (&mut self, running: &mut bool, window: &Window, meshBox: &meshBox) {
        let mut eventPump = sdl3::init().unwrap().event_pump().unwrap();
        let mut mousePressed = false;

        for event in eventPump.poll_iter() {
            use sdl3::event::Event;
            match event {
                Event::Quit { .. } =>  {
                    *running = false;
                },
                Event::MouseButtonDown { timestamp: _, window_id: _, which: _, mouse_btn, clicks: _, x: _, y: _ } => {
                    if mouse_btn == MouseButton::Left {
                        mousePressed = true;
                    }
                }
                _ => {}
            }
        }
        for button in self.sceneButtons.iter_mut() {
            button.asButton().input(& eventPump, window, meshBox, mousePressed);
        }
        for button in self.deleteButtons.iter_mut() {
            button.asButton().input(& eventPump, window, meshBox, mousePressed);
        }
    }

    pub fn update (&mut self, newEnv: &mut bool, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas) {
        if self.scene.contains("save") {
            self.start = true;
        }
        for button in self.sceneButtons.iter_mut() {
            button.update(&mut self.scene, newEnv)
        }
        for button in self.deleteButtons.iter_mut() {
            button.update()
        }
        if *newEnv {
            buildScene(&mut self.sceneButtons, &mut self.deleteButtons, &self.scene, textureVec, renderer);
            *newEnv = false;
        }
    }

    pub fn render (&mut self, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas, window: &Window, meshBox: &mut meshBox) {
        meshBox.render(textureVec, renderer, window, true, None);
        match self.scene.as_str() {
            "home" => {
                let path = Path::new("src/Assets/pixel-cowboy2.ttf"); //here
                let ttfContext = sdl3::ttf::init().map_err(|e| e.to_string()).unwrap();
                let font = ttfContext.load_font(path, 100.0).expect("SDL_TTF failed to load font.");

                let h = 55.0;
                let w = h*0.4*6.0;
                let y = -5.0;
                let x = (meshBox.width - w)/2.0;

                let textHitbox = FRect::new(
                    x * meshBox.scalingFactor,
                    y * meshBox.scalingFactor,
                    w * meshBox.scalingFactor,
                    h * meshBox.scalingFactor
                );

                let textSurface = font.render("Beacon").blended(Color::RGB(255, 255, 185)).unwrap();
                let textTexture = renderer.create_texture_from_surface(&textSurface).unwrap();

                renderer.copy(&textTexture, None, textHitbox).unwrap();
            }
            "settings" => {
                let screenRect = FRect::new(0.0, 0.0, window.size_in_pixels().0 as f32, window.size_in_pixels().1 as f32);
                renderer.set_draw_color(Color::RGBA(0, 0, 0, 100));
                renderer.fill_rect(screenRect).unwrap();

                let path = Path::new("src/Assets/DovesTypeText-Regular.ttf"); //here
                let ttfContext = sdl3::ttf::init().map_err(|e| e.to_string()).unwrap();
                let font = ttfContext.load_font(path, 100.0).expect("SDL_TTF failed to load font.");

                let h = 21.67;
                let w = h*0.3*8.0;
                let y = 2.5;
                let x = (meshBox.width - w)/2.0;

                let textHitbox = FRect::new(
                    x * meshBox.scalingFactor,
                    y * meshBox.scalingFactor,
                    w * meshBox.scalingFactor,
                    h * meshBox.scalingFactor
                );
                let textSurface = font.render("Settings").blended(Color::RGB(255, 255, 185)).unwrap();
                let textTexture = renderer.create_texture_from_surface(&textSurface).unwrap();

                renderer.copy(&textTexture, None, textHitbox).unwrap();
            }
            "play" => {
                let screenRect = FRect::new(0.0, 0.0, window.size_in_pixels().0 as f32, window.size_in_pixels().1 as f32);
                renderer.set_draw_color(Color::RGBA(0, 0, 0, 100));
                renderer.fill_rect(screenRect).unwrap();

                let path = Path::new("src/Assets/DovesTypeText-Regular.ttf"); //here
                let ttfContext = sdl3::ttf::init().map_err(|e| e.to_string()).unwrap();
                let font = ttfContext.load_font(path, 100.0).expect("SDL_TTF failed to load font.");

                let h = 21.67;
                let w = h*0.4*5.0;
                let y = 2.5;
                let x = (meshBox.width - w)/2.0;

                let textHitbox = FRect::new(
                    x * meshBox.scalingFactor,
                    y * meshBox.scalingFactor,
                    w * meshBox.scalingFactor,
                    h * meshBox.scalingFactor
                );
                let textSurface = font.render("Saves").blended(Color::RGB(255, 255, 185)).unwrap();
                let textTexture = renderer.create_texture_from_surface(&textSurface).unwrap();

                renderer.copy(&textTexture, None, textHitbox).unwrap();
            }
            _ => {}
        }

        for button in self.sceneButtons.iter_mut() {
            button.asButton().render(renderer, textureVec, meshBox, window);
        }
        for button in self.deleteButtons.iter_mut() {
            button.asButton().render(renderer, textureVec, meshBox, window);
        }
    }
}

fn buildScene(sceneButtons: &mut Vec<sceneButton>, deleteButtons: &mut Vec<deleteButton>, scene: &String, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas) {
    sceneButtons.clear();
    deleteButtons.clear();

    let path = Path::new("src/Assets/DovesTypeText-Regular.ttf"); //here
    let ttfContext = sdl3::ttf::init().map_err(|e| e.to_string()).unwrap();
    let font = ttfContext.load_font(path, 100.0).expect("SDL_TTF failed to load font.");

    match scene.as_str() {
        "home" => {
            sceneButtons.push(sceneButton::new(
                "play".to_string(),
                20.0,
                50.0,
                50.0,
                11.67,
                textureVec.len(),
                "Play".to_string(),
                renderer,
                textureVec,
                &font
            ));
            sceneButtons.push(sceneButton::new(
                "settings".to_string(),
                20.0,
                66.67,
                66.67,
                11.67,
                textureVec.len(),
                "Settings".to_string(),
                renderer,
                textureVec,
                &font
            ));
            /*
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
             */
        }
        "settings" => {
            sceneButtons.push(sceneButton::new(
                "home".to_string(),
                16.67,
                10.0,
                50.0,
                11.67,
                textureVec.len(),
                "Return".to_string(),
                renderer,
                textureVec,
                &font
            ));
        }
        "play" => {
            sceneButtons.push(sceneButton::new(
                "home".to_string(),
                16.67,
                10.0,
                50.0,
                11.67,
                textureVec.len(),
                "Return".to_string(),
                renderer,
                textureVec,
                &font
            ));
            sceneButtons.push(sceneButton::new(
                "save1".to_string(),
                50.0,
                43.33,
                50.0,
                11.67,
                textureVec.len(),
                "Save 1".to_string(),
                renderer,
                textureVec,
                &font
            ));
            deleteButtons.push(deleteButton::new(
                "save1".to_string(),
                50.0,
                60.0,
                50.0,
                11.67,
                textureVec.len(),
                "Delete".to_string(),
                renderer,
                textureVec,
                &font
            ));
            sceneButtons.push(sceneButton::new(
                "save2".to_string(),
                220.0,
                43.33,
                50.0,
                11.67,
                textureVec.len(),
                "Save 2".to_string(),
                renderer,
                textureVec,
                &font
            ));
            deleteButtons.push(deleteButton::new(
                "save2".to_string(),
                220.0,
                60.0,
                50.0,
                11.67,
                textureVec.len(),
                "Delete".to_string(),
                renderer,
                textureVec,
                &font
            ));
            sceneButtons.push(sceneButton::new(
                "save3".to_string(),
                50.0,
                110.0,
                50.0,
                11.67,
                textureVec.len(),
                "Save 3".to_string(),
                renderer,
                textureVec,
                &font
            ));
            deleteButtons.push(deleteButton::new(
                "save3".to_string(),
                50.0,
                126.67,
                50.0,
                11.67,
                textureVec.len(),
                "Delete".to_string(),
                renderer,
                textureVec,
                &font
            ));
            sceneButtons.push(sceneButton::new(
                "save4".to_string(),
                220.0,
                110.0,
                50.0,
                11.67,
                textureVec.len(),
                "Save 4".to_string(),
                renderer,
                textureVec,
                &font
            ));
            deleteButtons.push(deleteButton::new(
                "save4".to_string(),
                220.0,
                126.67,
                50.0,
                11.67,
                textureVec.len(),
                "Delete".to_string(),
                renderer,
                textureVec,
                &font
            ));
        }
        _ => {}
    }
}