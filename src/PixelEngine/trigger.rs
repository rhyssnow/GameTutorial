use std::path::Path;
use std::time::Instant;
use sdl3::pixels::Color;
use sdl3::render::{FRect, Texture, WindowCanvas};
use sdl3::video::Window;
use serde_json::Value;
use crate::gameLoop;
use crate::PixelEngine::basic::{enemy, mainCharacter, meshBox};
use crate::PixelEngine::{hitboxDetector};
use crate::PixelEngine::bosses::boss;

#[derive(Clone)]
pub struct trigger {
    triggerType: String,
    area: FRect,
    strings: Vec<String>,
    bools: Vec<bool>,
    time: Instant,
    position: usize
}

impl trigger {
    pub fn new(triggerType: String, area: FRect, strings: Vec<String>, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas) -> trigger {
        let mut position = 0;
        let mut bools = Vec::new();

        match triggerType.as_str() {
            "tutorialHint" => {
                position = hintSetup(textureVec, renderer, strings.get(0).unwrap().clone(), &mut bools);
            }
            _ => {}
        }
        trigger{triggerType, area, strings, time: Instant::now(), position, bools}
    }
    pub fn trigger(&mut self, meshBox: &mut meshBox, mainCharacter: &mut mainCharacter, enemies: &mut Vec<enemy>, bosses: &mut Vec<boss>, textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas, window: &mut Window, running: &mut bool, alive: &mut bool, saveLocation: String, keybinds: &Value) {
        let hitbox = FRect::new(
            (self.area.x - meshBox.x) * meshBox.scalingFactor,
            (self.area.y - meshBox.y) * meshBox.scalingFactor,
            self.area.w *meshBox.scalingFactor,
            self.area.h*meshBox.scalingFactor
        );

        match self.triggerType.as_str() {
            "impassable" => impassable(mainCharacter, hitbox, enemies, bosses, meshBox, &self.strings),
            "impassableOneWay" => impassableOneWay(mainCharacter, hitbox, enemies, bosses, meshBox, &self.strings),
            "setNewRespawn" => setNewRespawn(hitbox, mainCharacter, meshBox),
            "newArea" => loadNewArea(self.strings[0].clone(), hitbox, meshBox, renderer, window, mainCharacter, textureVec, running, alive, saveLocation, keybinds),
            "tutorialHint" => tutorialHint(self.strings.get(0).unwrap(), hitbox, &mut self.time, renderer, window, self.position, textureVec, mainCharacter, &mut self.bools),
            _ => {}
        }
    }
}

fn hintSetup (textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas, message: String, bools: &mut Vec<bool>) -> usize {
    let vecLength = textureVec.len();

    bools.push(false);
    bools.push(true);

    let path = Path::new("src/Assets/DovesTypeText-Regular.ttf"); //here
    let ttfContext = sdl3::ttf::init().map_err(|e| e.to_string()).unwrap();
    let font = ttfContext.load_font(path, 100.0).expect("SDL_TTF failed to load font.");

    let textSurface = font.render(message.as_str()).blended(Color::RGB(255, 255, 255)).unwrap();
    textureVec.push(renderer.create_texture_from_surface(&textSurface).unwrap());

    vecLength
}

fn tutorialHint (message: &String, hitbox: FRect, time: &mut Instant, renderer: &mut WindowCanvas, window: &Window, position: usize, textureVec: &mut Vec<Texture>, mainCharacter: &mut mainCharacter, bools: &mut Vec<bool>) {
    let h = 55.0;
    let w = h*0.4*message.len() as f32;
    let y = window.size_in_pixels().1 as f32 - 20.0 - h;
    let x = (window.size_in_pixels().0 as f32 - w)/2.0;

    let textHitbox = FRect::new(
        x,
        y,
        w,
        h
    );

    if !bools[0] {
        *time = Instant::now();
    }

    if hitboxDetector(hitbox, mainCharacter.hitBox) && bools[1] && time.elapsed().as_secs() < 3 {
        bools[0] = true;
        renderer.copy(textureVec.get(position).unwrap(), None, textHitbox).unwrap();
    }
    else if bools[0] {
        bools[1] = false;
    }
}

fn impassableOneWay (mainCharacter: &mut mainCharacter, hitBox: FRect, enemies: &mut Vec<enemy>, bosses: &mut Vec<boss>, meshBox: &meshBox, strings: &Vec<String>) {
    let direction = strings[0].clone();
    if strings.contains(&"character".to_string()) {
        if hitboxDetector(hitBox, mainCharacter.hitBox) {
            match direction.as_str() {
                "up" => mainCharacter.y = hitBox.y + hitBox.h,
                "down" => mainCharacter.y = hitBox.y,
                "left" => mainCharacter.x = hitBox.x + hitBox.w,
                "right" => mainCharacter.x = hitBox.x,
                _ => {}
            };
        }
    }

    if strings.contains(&"enemies".to_string()) {
        for enemy in enemies.iter_mut() {
            if hitboxDetector(hitBox, enemy.hitBox) {
                match direction.as_str() {
                    "up" => enemy.y = ((hitBox.y + hitBox.h + enemy.hitBox.h / 2.0) + meshBox.y * meshBox.scalingFactor) / meshBox.scalingFactor,
                    "down" => enemy.y = ((hitBox.y - enemy.hitBox.h / 2.0) + meshBox.y * meshBox.scalingFactor) / meshBox.scalingFactor,
                    "left" => enemy.x = ((hitBox.x + hitBox.w + enemy.hitBox.h / 2.0) + meshBox.x * meshBox.scalingFactor) / meshBox.scalingFactor,
                    "right" => enemy.x = ((hitBox.x - enemy.hitBox.w/2.0) + meshBox.x * meshBox.scalingFactor) / meshBox.scalingFactor,
                    _ => {}
                };
            }
        }
    }
    if strings.contains(&"bosses".to_string()) {
        for boss in bosses.iter_mut() {
            if hitboxDetector(hitBox, boss.hitbox) {
                match direction.as_str() {
                    "up" => boss.y = ((hitBox.y + hitBox.h + boss.hitbox.h / 2.0) + meshBox.y * meshBox.scalingFactor) / meshBox.scalingFactor,
                    "down" => boss.y = ((hitBox.y - boss.hitbox.h / 2.0) + meshBox.y * meshBox.scalingFactor) / meshBox.scalingFactor,
                    "left" => boss.x = ((hitBox.x + hitBox.w + boss.hitbox.h / 2.0) + meshBox.x * meshBox.scalingFactor) / meshBox.scalingFactor,
                    "right" => boss.x = ((hitBox.x - boss.hitbox.w/2.0) + meshBox.x * meshBox.scalingFactor) / meshBox.scalingFactor,
                    _ => {}
                };
            }
        }
    }

    if strings.contains(&"bosses".to_string()) {}
}
fn impassable (mainCharacter: &mut mainCharacter, hitBox: FRect, enemies: &mut Vec<enemy>, bosses: &mut Vec<boss>, meshBox: &meshBox, strings: &Vec<String>) {
    if strings.contains(&"character".to_string()) {
        if hitboxDetector(hitBox, mainCharacter.hitBox) {
            let topMain = mainCharacter.hitBox.y;
            let bottomMain = mainCharacter.hitBox.y + mainCharacter.hitBox.h;
            let leftMain = mainCharacter.hitBox.x;
            let rightMain = mainCharacter.hitBox.x + mainCharacter.hitBox.w;

            let top = hitBox.y;
            let bottom = hitBox.y + hitBox.h;
            let left = hitBox.x;
            let right = hitBox.x + hitBox.w;

            if leftMain > left - (mainCharacter.hitBox.w - 7.0) && rightMain < right + (mainCharacter.hitBox.w - 7.0) {
                if bottomMain > top && bottomMain < bottom {
                    mainCharacter.y = hitBox.y - mainCharacter.hitBox.h;
                }
                if topMain < bottom && topMain > top {
                    mainCharacter.y = hitBox.y + hitBox.h;
                }
            }
            else if topMain > top - (mainCharacter.hitBox.h - 7.0) && bottomMain < bottom + (mainCharacter.hitBox.h - 7.0) {
                if leftMain > left && leftMain < right {
                    mainCharacter.x = hitBox.x + hitBox.w;
                }
                if rightMain < right && rightMain > left {
                    mainCharacter.x = hitBox.x - mainCharacter.hitBox.w;
                }
            }
        }
    }
    // add this for enemies. also knockback for when the main character gets hit
    if strings.contains(&"enemies".to_string()) {
        for enemy in enemies.iter_mut() {
            if hitboxDetector(hitBox, enemy.hitBox) {
                let topMain = enemy.hitBox.y;
                let bottomMain = enemy.hitBox.y + enemy.hitBox.h;
                let leftMain = enemy.hitBox.x;
                let rightMain = enemy.hitBox.x + enemy.hitBox.w;

                let top = hitBox.y;
                let bottom = hitBox.y + hitBox.h;
                let left = hitBox.x;
                let right = hitBox.x + hitBox.w;

                if leftMain > left - (enemy.hitBox.w - enemy.speed * 12.0 + 1.0) && rightMain < right + (enemy.hitBox.w - enemy.speed * 12.0 + 1.0) {
                    if bottomMain > top && bottomMain < bottom {
                        enemy.y = ((hitBox.y - enemy.hitBox.h / 2.0) + meshBox.y * meshBox.scalingFactor) / meshBox.scalingFactor;
                    }
                    if topMain < bottom && topMain > top {
                        enemy.y = ((hitBox.y + hitBox.h + enemy.hitBox.h / 2.0) + meshBox.y * meshBox.scalingFactor) / meshBox.scalingFactor;
                    }
                } else if topMain > top - (enemy.hitBox.h - enemy.speed * 12.0 + 1.0) && bottomMain < bottom + (enemy.hitBox.h - enemy.speed * 12.0 + 1.0) {
                    if leftMain > left && leftMain < right {
                        enemy.x = ((hitBox.x + hitBox.w + enemy.hitBox.h / 2.0) + meshBox.x * meshBox.scalingFactor) / meshBox.scalingFactor;
                    }
                    if rightMain < right && rightMain > left {
                        enemy.x = ((hitBox.x - enemy.hitBox.w/2.0) + meshBox.x * meshBox.scalingFactor) / meshBox.scalingFactor;
                    }
                }
            }
        }
    }
    if strings.contains(&"bosses".to_string()) {
        for boss in bosses.iter_mut() {
            if hitboxDetector(hitBox, boss.hitbox) {
                let topMain = boss.hitbox.y;
                let bottomMain = boss.hitbox.y + boss.hitbox.h;
                let leftMain = boss.hitbox.x;
                let rightMain = boss.hitbox.x + boss.hitbox.w;

                let top = hitBox.y;
                let bottom = hitBox.y + hitBox.h;
                let left = hitBox.x;
                let right = hitBox.x + hitBox.w;

                if leftMain > left - (boss.hitbox.w - boss.speed * 18.0 + 1.0) && rightMain < right + (boss.hitbox.w - boss.speed * 18.0 + 1.0) {
                    if bottomMain > top && bottomMain < bottom {
                        boss.y = ((hitBox.y - boss.hitbox.h / 2.0) + meshBox.y * meshBox.scalingFactor) / meshBox.scalingFactor;
                    }
                    if topMain < bottom && topMain > top {
                        boss.y = ((hitBox.y + hitBox.h + boss.hitbox.h / 2.0) + meshBox.y * meshBox.scalingFactor) / meshBox.scalingFactor;
                    }
                } else if topMain > top - (boss.hitbox.h - boss.speed * 12.0 + 1.0) && bottomMain < bottom + (boss.hitbox.h - boss.speed * 12.0 + 1.0) {
                    if leftMain > left && leftMain < right {
                        boss.x = ((hitBox.x + hitBox.w + boss.hitbox.h / 2.0) + meshBox.x * meshBox.scalingFactor) / meshBox.scalingFactor;
                    }
                    if rightMain < right && rightMain > left {
                        boss.x = ((hitBox.x - boss.hitbox.w/2.0) + meshBox.x * meshBox.scalingFactor) / meshBox.scalingFactor;
                    }
                }
            }
        }
    }
}

fn setNewRespawn (area: FRect, mainCharacter: &mut mainCharacter, meshBox: &mut meshBox) {
    let mainHitbox = FRect::new(
        mainCharacter.x + 3.5,
        mainCharacter.y + 77.0,
        mainCharacter.hitBox.w - 7.0,
        mainCharacter.hitBox.h - 77.0,
    );
    if hitboxDetector(area, mainHitbox) {
        meshBox.respawnCoords = (meshBox.x, meshBox.y);
        mainCharacter.respawnCoords = (mainCharacter.x, mainCharacter.y);
    }
}

fn loadNewArea (file: String, area: FRect, meshBox: &meshBox, renderer: &mut WindowCanvas, window: &mut Window, mainCharacter: &mut mainCharacter, textureVec: &mut Vec<Texture>, running: &mut bool, parentFunc: &mut bool, saveLocation: String, keybinds: &Value) {
    if hitboxDetector(mainCharacter.hitBox, area) {
        let startX: f32;
        if area.x > textureVec[meshBox.texturePos].width() as f32 - 10.0 {
            startX = 0.0;
            mainCharacter.x = -12.0;
        } else if area.x < 10.0 {
            startX = -1.0;
            mainCharacter.x = window.size_in_pixels().0 as f32 - mainCharacter.hitBox.w + 12.0;
        } else {
            startX = meshBox.x;
        }

        let startY: f32;
        if area.y > textureVec[meshBox.texturePos].height() as f32 - 10.0 {
            startY = 0.0;
            mainCharacter.y = -40.0;
        } else if area.y < 10.0 {
            startY = -1.0;
            mainCharacter.y = window.size_in_pixels().1 as f32 - mainCharacter.hitBox.h + 40.0;
        } else {
            startY = meshBox.y;
        }
        
        while textureVec.len() > 3 {
            textureVec.pop().unwrap();
        }

        gameLoop(renderer, window, textureVec, mainCharacter.clone(), file, startX, startY, running, saveLocation, keybinds);
        *parentFunc = true;
    }
}