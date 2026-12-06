use std::fs::{exists, remove_dir_all};
use sdl3::EventPump;
use sdl3::pixels::Color;
use sdl3::render::{FPoint, FRect, Texture, WindowCanvas};
use sdl3::ttf::Font;
use sdl3::video::Window;
use crate::PixelEngine::basic::meshBox;

#[derive(Clone)]
pub(crate) struct button {
    pub active: bool,
    pub pressed: bool,
    pub(crate) hitbox: FRect,
    pub textRenderArea: FRect,
    pub(crate) text: String,
    pub texturePos: usize,
}

impl button {
    pub fn new(x: f32, y: f32, width: f32, height: f32, texturePos: usize, textureVec: &mut Vec<Texture>, text: String, renderer: &WindowCanvas, font: &Font) -> button {
        let textSurface = font.render(&*text).blended(Color::RGB(255, 255, 185)).unwrap();
        let textTexture = renderer.create_texture_from_surface(&textSurface).unwrap();

        drop(textSurface);

        textureVec.push(textTexture);
        button {text,active: false, pressed: false, hitbox: FRect::new(x, y, width, height), textRenderArea: FRect::new(0.0,0.0,0.0,0.0), texturePos }
    }

    pub(crate) fn input(&mut self, events: &EventPump, window: &Window, meshBox: &meshBox, mousePressed: bool) {
        let usedHitbox = FRect::new(
            self.hitbox.x * (window.size_in_pixels().0 as f32 / meshBox.width),
            self.hitbox.y * (window.size_in_pixels().1 as f32 / meshBox.height),
            self.hitbox.w * (window.size_in_pixels().0 as f32 / meshBox.width),
            self.hitbox.h * (window.size_in_pixels().1 as f32 / meshBox.height)
        );
        if frectContains(events.mouse_state().x(), events.mouse_state().y(), usedHitbox) {
            self.active = true;
        } else {
            self.active = false;
        }

        if mousePressed && self.active {
            self.pressed = true;
        }
        else {
            self.pressed = false;
        }
    }

    pub(crate) fn render(&mut self, renderer: &mut WindowCanvas, textureVec: &Vec<Texture>, meshBox: &meshBox, window: &Window) {
        let usedHitbox = FRect::new(
            self.hitbox.x * (window.size_in_pixels().0 as f32 / meshBox.width),
            self.hitbox.y * (window.size_in_pixels().1 as f32 / meshBox.height),
            self.hitbox.w * (window.size_in_pixels().0 as f32 / meshBox.width),
            self.hitbox.h * (window.size_in_pixels().1 as f32 / meshBox.height)
        );
        let radius = usedHitbox.h / 2.0;
        let borderColor = match self.active {
            true => Color::RGB(200, 200, 200),
            false => Color::RGB(150, 150, 150)
        };
        let color = match self.active {
            true => Color::RGB(125, 25, 125),
            false => Color::RGB(75, 5, 75)
        };
        let mut rectRenderRect = FRect::new(
            usedHitbox.x + radius,
            usedHitbox.y,
            usedHitbox.w - usedHitbox.h,
            usedHitbox.h + 1.0
        );
        renderCircle(renderer, rectRenderRect.x, rectRenderRect.y + radius, radius, borderColor);
        renderCircle(renderer, rectRenderRect.x + rectRenderRect.w, rectRenderRect.y + radius, radius, borderColor);
        renderer.set_draw_color(borderColor);
        renderer.fill_rect(rectRenderRect).unwrap();

        renderCircle(renderer, rectRenderRect.x, rectRenderRect.y + radius, radius - 2.0, color);
        renderCircle(renderer, rectRenderRect.x + rectRenderRect.w, rectRenderRect.y + radius, radius - 2.0, color);

        rectRenderRect.x += 2.0;
        rectRenderRect.y += 2.0;
        rectRenderRect.w -= 4.0;
        rectRenderRect.h -= 4.0;

        renderer.set_draw_color(color);
        renderer.fill_rect(rectRenderRect).unwrap();

        rectRenderRect.y += 3.0;
        rectRenderRect.h -= 6.0;
        rectRenderRect.x = rectRenderRect.x + rectRenderRect.w /2.0;

        rectRenderRect.w = rectRenderRect.h * 0.4 * self.text.len() as f32;

        rectRenderRect.x -= rectRenderRect.w /2.0;
        self.textRenderArea = rectRenderRect;
        renderer.copy(&textureVec[self.texturePos], None, rectRenderRect).unwrap();
    }
}

pub(crate) trait buttonTrait {
    fn asButton(&mut self) -> &mut button;
}

pub struct sceneButton {
    changeTo: String,
    button: button
}

impl buttonTrait for sceneButton{
    fn asButton(&mut self) -> &mut button{
        &mut self.button
    }
}

impl sceneButton{
    pub(crate) fn new(changeTo: String, x: f32, y: f32, width: f32, height: f32, texturePos: usize, text: String, renderer: &WindowCanvas, textureVec: &mut Vec<Texture>, font: &Font) -> sceneButton{ sceneButton{changeTo, button: button::new(x, y, width, height, texturePos, textureVec, text, renderer, font)} }
    pub fn update(&mut self, mode: &mut String, newEnv: &mut bool) {
        if self.asButton().pressed{
            *mode = self.changeTo.clone();
            *newEnv = true;
        }
    }
}

pub struct deleteButton {
    deleteFile: String,
    button: button
}

impl buttonTrait for deleteButton{
    fn asButton(&mut self) -> &mut button{
        &mut self.button
    }
}

impl deleteButton{
    pub(crate) fn new(deleteFile: String, x: f32, y: f32, width: f32, height: f32, texturePos: usize, text: String, renderer: &WindowCanvas, textureVec: &mut Vec<Texture>, font: &Font) -> deleteButton{ deleteButton{deleteFile, button: button::new(x, y, width, height, texturePos, textureVec, text, renderer, font)} }
    pub fn update(&mut self) {
        if self.asButton().pressed{
            if exists("src/Metadata/".to_string() + self.deleteFile.as_str()).unwrap() {
                remove_dir_all("src/Metadata/".to_string() + self.deleteFile.as_str()).unwrap();
            }
        }
    }
}

fn frectContains (pointX: f32, pointY: f32, rect: FRect) -> bool{
    let mut isWithin = true;

    if pointX < rect.x || pointX > rect.x + rect.w {
        isWithin = false;
    }
    if pointY < rect.y || pointY > rect.y + rect.h {
        isWithin = false;
    }

    isWithin
}

fn renderCircle(renderer: &mut WindowCanvas, centerX: f32, centerY: f32, radius:f32, color: Color) {
    renderer.set_draw_color(color);

    let mut offsetx = 0.0;
    let mut offsety = radius;
    let mut d = radius - 1.0;
    let status = 0.0;

    while offsety >= offsetx {
        renderer.draw_line(FPoint::new(centerX - offsety, centerY + offsetx), FPoint::new(centerX + offsety, centerY + offsetx)).unwrap();
        renderer.draw_line(FPoint::new(centerX - offsetx, centerY + offsety), FPoint::new(centerX + offsetx, centerY + offsety)).unwrap();
        renderer.draw_line(FPoint::new(centerX - offsetx, centerY - offsety), FPoint::new(centerX + offsetx, centerY - offsety)).unwrap();
        renderer.draw_line(FPoint::new(centerX - offsety, centerY - offsetx), FPoint::new(centerX + offsety, centerY - offsetx)).unwrap();


        if status < 0.0{
            break;
        }
        if d >= offsetx*2.0 {
            d -= offsetx*2.0 + 1.0;
            offsetx += 1.0;
        }
        else if d > 2.0 * (radius - offsety) {
            d += offsety*2.0 - 1.0;
            offsety -= 1.0;
        }
        else {
            d += 2.0*(offsety-offsetx-1.0);
            offsety -= 1.0;
            offsetx += 1.0;
        }
    }
}
