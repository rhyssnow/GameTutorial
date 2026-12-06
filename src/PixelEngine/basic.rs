#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

use sdl3::render::{FRect, Texture, WindowCanvas};
use std::time::Instant;
use sdl3::pixels::Color;
use sdl3::video::Window;
use crate::PixelEngine::attack::attacks;
use crate::PixelEngine::{hitboxDetector, movementCalculator};
use crate::PixelEngine::roam::roamPattern;

pub struct meshBox {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub endOfDirection: Vec<String>,
    pub texturePos: usize,
    pub scalingFactor: f32,
    pub respawnCoords: (f32, f32),
}

impl meshBox {
    pub fn new(x: f32, y: f32, texturePos: usize, window: &Window) -> meshBox {
        let height = 180.0;
        let scalingFactor = window.size_in_pixels().1 as f32 / height;
        let width = window.size_in_pixels().0 as f32 / scalingFactor;
        meshBox{x, y, width, height, endOfDirection: Vec::new(), texturePos, scalingFactor, respawnCoords: (x, y)}
    }

    pub fn render(&mut self, textureVec: &Vec<Texture>, renderer: &mut WindowCanvas, window: &Window, fullTex: bool, mainCharacter: Option<&mut mainCharacter>) {
        match mainCharacter {
            Some(mainCharacter) => {
                let mainXRatio = mainCharacter.x / (self.width * self.scalingFactor);
                let mainYRatio = mainCharacter.y / (self.height * self.scalingFactor);

                let oldWidth = self.width;

                self.scalingFactor = window.size_in_pixels().1 as f32 / self.height;
                self.width = window.size_in_pixels().0 as f32 / self.scalingFactor;

                self.x -= (self.width - oldWidth) / 2.0;

                //To Fix: currently if at endOfDirection and then the user resizes, the mainCharacter like teleports. this seems hard to fix, so maybe don't fix.
                mainCharacter.x = window.size_in_pixels().0 as f32 * mainXRatio;
                mainCharacter.y = window.size_in_pixels().1 as f32 * mainYRatio;
            }
            None => {
                let oldWidth = self.width;

                self.scalingFactor = window.size_in_pixels().1 as f32 / self.height;
                self.width = window.size_in_pixels().0 as f32 / self.scalingFactor;

                self.x -= (self.width - oldWidth) / 2.0;
            }
        }

        let mut textureArea = Some(FRect::new(self.x, self.y, self.width, self.height));

        if fullTex {
            textureArea = None;
        }

        renderer.copy(&textureVec[self.texturePos], textureArea, None).unwrap();
    }
    pub fn renderForeground(&mut self, textureVec: &Vec<Texture>, renderer: &mut WindowCanvas, fullTex: bool) {
        let mut textureArea = Some(FRect::new(self.x, self.y, self.width, self.height));

        if fullTex {
            textureArea = None;
        }

        renderer.copy(&textureVec[self.texturePos - 1], textureArea, None).unwrap();
    }
    pub fn updatePosition(&mut self, mx: f32, my: f32, texture: &Texture) {
        self.x += mx;
        self.y += my;
        self.endOfDirection.clear();

        if self.x <= 0.0 {
            self.x = 0.0;
            self.endOfDirection.push("left".to_string());
        }

        if self.x + self.width >= texture.width() as f32 {
            self.x = texture.width() as f32 - self.width;
            self.endOfDirection.push("right".to_string());
        }

        if self.y <= 0.0 {
            self.y = 0.0;
            self.endOfDirection.push("up".to_string());
        }

        if self.y + self.height >= texture.height() as f32 {
            self.y = texture.height() as f32 - self.height;
            self.endOfDirection.push("down".to_string());
        }
    }
}

pub struct hazard {
    pub damage: f32,
    pub area: FRect,
}

impl hazard {
    pub fn new(damage: f32, area: FRect) -> hazard {hazard{damage, area}}
    pub fn update(&mut self, mainCharacter: &mut mainCharacter, enemies: &mut Vec<enemy>, meshBox: &mut meshBox, alive: &mut bool, textureVec: &Vec<Texture>) {
        let hitbox = FRect::new((self.area.x - meshBox.x) * meshBox.scalingFactor, (self.area.y - meshBox.y) * meshBox.scalingFactor, self.area.w * meshBox.scalingFactor , self.area.h * meshBox.scalingFactor);
        let mainHitbox = FRect::new(
            mainCharacter.x + 3.5,
            mainCharacter.y + 110.0,
            mainCharacter.hitBox.w - 7.0,
            mainCharacter.hitBox.h - 110.0,
        );

        if hitboxDetector(hitbox, mainHitbox) && !mainCharacter.immune {
            mainCharacter.timeSinceHit = Instant::now();
            mainCharacter.stats.health -= self.damage;
            mainCharacter.immune = true;
            if mainCharacter.stats.health < 0.0 {
                *alive = false;
            }
            meshBox.x = meshBox.respawnCoords.0;
            meshBox.y = meshBox.respawnCoords.1;
            mainCharacter.x = mainCharacter.respawnCoords.0;
            mainCharacter.y = mainCharacter.respawnCoords.1;
        }
        for mut enemy in enemies.iter_mut() {
            if hitboxDetector(enemy.hitBox, hitbox) {
                let speed = 1.0;

                let dx = hitbox.x - enemy.hitBox.x;
                let dy = hitbox.y - enemy.hitBox.y;

                let m = movementCalculator(dx, dy, speed);

                enemy.health -= 0.1;
                enemy.updatePosition(-m.0, -m.1, &textureVec[meshBox.texturePos], meshBox);
                enemy.timeSinceHit = Instant::now();
            }
        }
    }
}

#[derive(Clone)]
pub struct mainCharacter{
    pub x: f32,
    pub y: f32,
    pub direction: String,
    pub walkingPhase: usize,
    characterUp: [FRect; 3],
    characterDown: [FRect; 3],
    characterRight: [FRect; 3],
    characterLeft: [FRect; 3],
    pub hitBox: FRect,
    pub stats: stats,
    pub swordAttack: swordAttack,
    lastPhaseChange: Instant,
    pub immune: bool,
    pub render: bool,
    pub timeSinceHit: Instant,
    pub timeSinceJumped: Instant,
    texturePos: usize,
    pub jumping: bool,
    height: f32,
    pub velocity: f32,
    pub respawnCoords: (f32, f32),
}
impl mainCharacter {
    pub fn new(x: f32, y: f32, health: f32, damage: f32) -> mainCharacter {mainCharacter{
        x,
        y,
        direction: "down".to_string(),
        walkingPhase: 0,
        characterUp: [FRect::new(2.0, 33.0, 9.0, 16.0), FRect::new(12.0, 33.0, 9.0, 16.0), FRect::new(22.0, 33.0, 9.0, 16.0)],
        characterDown: [FRect::new(2.0, 49.0, 9.0, 16.0), FRect::new(12.0, 49.0, 9.0, 16.0), FRect::new(22.0, 49.0, 9.0, 16.0)] ,
        characterRight: [FRect::new(1.0, 17.0, 10.0, 16.0), FRect::new(12.0, 17.0, 10.0, 16.0), FRect::new(23.0, 17.0, 10.0, 16.0)],
        characterLeft: [FRect::new(1.0, 1.0, 10.0, 16.0), FRect::new(12.0, 1.0, 10.0, 16.0), FRect::new(23.0, 1.0, 10.0, 16.0)],
        hitBox: FRect{x, y, w: 70.0, h: 112.0},
        stats: stats::new(health, damage),
        swordAttack: swordAttack::new("up".to_string(), 2),
        lastPhaseChange: Instant::now(),
        immune: false,
        render: true,
        timeSinceHit: Instant::now(),
        texturePos: 0,
        timeSinceJumped: Instant::now(),
        jumping: false,
        height: 0.0,
        velocity: 0.0,
        respawnCoords: (x, y),
    }}
    pub fn walkPhaseChange(&mut self) {
        if self.lastPhaseChange.elapsed().as_millis() >= 200 {
            self.walkingPhase += 1;
            if self.walkingPhase > 2 {
                self.walkingPhase = 1;
            }
            self.lastPhaseChange = Instant::now();
        }
    }
    pub fn update (&mut self) {
        if self.timeSinceHit.elapsed().as_millis() <= 400 {
            self.render = !self.render;
            self.immune = true;
        }
        else {
            self.immune = false;
            self.render = true;
        }
        if self.velocity != 0.0 {
            self.jumping = true;
        }
        else {
            self.jumping = false;
        }
        if self.jumping {
            self.immune = true;
            self.velocity -= 0.2;
            self.height += self.velocity;
            if self.height <= 0.0 {
                self.jumping = false;
                self.velocity = 0.0;
                self.height = 0.0;
                self.timeSinceJumped = Instant::now();
            }
        }
    }
    pub fn render(&mut self, textureVec: &Vec<Texture>, renderer: &mut WindowCanvas, meshBox: &meshBox) {
        self.hitBox.x = self.x;
        self.hitBox.y = self.y;

        if !self.jumping {
            let rectSet = match self.direction.as_str() {
                "up" => self.characterUp,
                "down" => self.characterDown,
                "right" => self.characterRight,
                "left" => self.characterLeft,
                _ => self.characterDown
            };

            self.hitBox.w = rectSet[self.walkingPhase].w * (meshBox.scalingFactor * 1.167);
            self.hitBox.h = rectSet[self.walkingPhase].h * (meshBox.scalingFactor * 1.167);
            renderer.copy(&textureVec[self.texturePos], rectSet[self.walkingPhase], self.hitBox).unwrap();
        }

        if self.jumping {

            let mut mainCharacterRect = FRect::new(15.0, 66.0, 10.0, 15.0);
            mainCharacterRect.y += match self.direction.as_str() {
                "up" => 32.0,
                "down" => 48.0,
                "right" => 16.0,
                "left" => 0.0,
                _ => 2.0
            };

            if self.direction == "up" || self.direction == "down"{
                mainCharacterRect.w -= 1.0;
            }

            self.hitBox.w = mainCharacterRect.w * (meshBox.scalingFactor * 1.167);
            self.hitBox.h = mainCharacterRect.h * (meshBox.scalingFactor * 1.167);

            let mut mainCharacterRenderRect = self.hitBox;
            mainCharacterRenderRect.y -= self.height;

            let mut shadowRect = FRect::new(0.0, 66.0, 10.0, 15.0);

            shadowRect.x = match self.direction.as_str() {
                "up" => 2.0,
                "down" => 2.0,
                "right" => 0.0,
                "left" => 3.0,
                _ => 2.0
            };
            renderer.copy(&textureVec[self.texturePos], shadowRect, self.hitBox).unwrap();

            renderer.copy(&textureVec[self.texturePos], mainCharacterRect, mainCharacterRenderRect).unwrap();
        }
    }
    pub fn updatePosition(&mut self, x: f32, y: f32, window: &Window) {
        self.x += x;
        self.y += y;

        if self.x < 0.0 - self.hitBox.w / 2.0 {
            self.x = 0.0;
        }
        if self.y < 0.0 - self.hitBox.h / 2.0 {
            self.y = 0.0;
        }
        if self.x + 70.0 > window.size_in_pixels().0 as f32 + self.hitBox.w / 2.0 {
            self.x = window.size_in_pixels().0 as f32 - 70.0;
        }
        if self.y + 105.0 > 0.0 + window.size_in_pixels().1 as f32 + self.hitBox.h / 2.0 {
            self.y = window.size_in_pixels().1 as f32 - 105.0;
        }
    }
}

#[derive(Clone)]
pub struct stats {
    pub health: f32,
    pub(crate) maxHealth: f32,
    pub damage: f32,
    pub stamina: f32,
    pub maxStamina: f32,
    pub(crate) mana: f32,
    pub(crate) maxMana: f32,
    pub(crate) texturePos: usize
}
impl stats {
    fn new(health: f32, damage: f32) -> stats {stats{health, maxHealth: health, damage, stamina:10.0, maxStamina:10.0, mana:10.0, maxMana:10.0, texturePos: 1}}
    pub fn render(&self, renderer: &mut WindowCanvas) {
        let maxHealthRenderBox = FRect::new(
            104.0,
            10.0,
            self.maxHealth * 25.0,
            25.0,
        );
        let healthRenderBox = FRect::new(
            107.0,
            13.0,
            self.health * 25.0 - 6.0,
            19.0,
        );


        renderer.set_draw_color(Color::RGB(180, 180, 180));
        renderer.fill_rect(maxHealthRenderBox).unwrap();
        renderer.set_draw_color(Color::RGB(130, 20, 20));
        renderer.fill_rect(healthRenderBox).unwrap();

        let maxStaminaRenderBox = FRect::new(
            104.0,
            47.0,
            self.maxStamina * 50.0,
            25.0,
        );
        let staminaRenderBox = FRect::new(
            107.0,
            50.0,
            self.stamina * 50.0 - 6.0,
            19.0,
        );
        renderer.set_draw_color(Color::RGB(180, 180, 180));
        renderer.fill_rect(maxStaminaRenderBox).unwrap();
        if self.stamina > 0.0 {
            renderer.set_draw_color(Color::RGB(30, 130, 30));
            renderer.fill_rect(staminaRenderBox).unwrap();
        }

        let maxManaRenderBox = FRect::new(
            104.0,
            85.0,
            self.maxMana * 50.0,
            25.0,
        );
        let manaRenderBox = FRect::new(
            107.0,
            88.0,
            self.mana * 50.0 - 6.0,
            19.0,
        );
        renderer.set_draw_color(Color::RGB(180, 180, 180));
        renderer.fill_rect(maxManaRenderBox).unwrap();
        if self.mana > 0.0 {
            renderer.set_draw_color(Color::RGB(80, 0, 140));
            renderer.fill_rect(manaRenderBox).unwrap();
        }
    }
}

#[derive(Clone)]
pub struct swordAttack {
    swingUp: [FRect; 6],
    swingDown: [FRect; 6],
    swingLeft: [FRect; 6],
    swingRight: [FRect; 6],
    pub hitBox: FRect,
    pub swingPhase: usize,
    pub(crate) swingPhaseFloat: f32,
    pub direction: String,
    pub(crate) swingCooldown: Instant,
    texturePos: usize,
}

impl swordAttack{
    pub(crate) fn new(direction: String, texturePos: usize) -> swordAttack {swordAttack{
        swingUp: [FRect::new(1.0, 1.0, 3.0, 3.0), FRect::new(5.0, 1.0, 13.0, 11.0), FRect::new(19.0, 1.0, 25.0, 13.0), FRect::new(47.0, 1.0, 31.0, 11.0), FRect::new(79.0, 1.0, 33.0, 10.0), FRect::new(113.0, 1.0, 32.0, 14.0)],
        swingDown: [FRect::new(1.0, 16.0, 3.0, 3.0), FRect::new(5.0, 16.0, 13.0, 11.0), FRect::new(19.0, 16.0, 25.0, 13.0), FRect::new(47.0, 16.0, 31.0, 11.0), FRect::new(79.0, 16.0, 33.0, 11.0), FRect::new(113.0, 16.0, 32.0, 14.0)],
        swingLeft: [FRect::new(1.0, 30.0, 3.0, 2.0), FRect::new(5.0, 30.0, 12.0, 9.0), FRect::new(17.0, 30.0, 12.0, 15.0), FRect::new(30.0, 30.0, 11.0, 20.0), FRect::new(42.0, 30.0, 10.0, 21.0), FRect::new(53.0, 30.0, 14.0, 20.0)],
        swingRight: [FRect::new(1.0, 53.0, 3.0, 2.0), FRect::new(5.0, 53.0, 12.0, 8.0), FRect::new(17.0, 53.0, 12.0, 15.0), FRect::new(30.0, 53.0, 11.0, 20.0), FRect::new(42.0, 53.0, 10.0, 21.0), FRect::new(53.0, 53.0, 14.0, 20.0)],
        hitBox: FRect{x: 0.0, y: 0.0, w: 0.0, h: 0.0},
        swingPhase: 6,
        swingPhaseFloat: 6.0,
        direction,
        swingCooldown: Instant::now(),
        texturePos,
    }}
    pub fn render (&mut self, renderer: &mut WindowCanvas, characterHitbox: FRect, textureVec: &Vec<Texture>, meshBox: &meshBox) {
        if self.swingPhase == 6 {
            self.hitBox.w = 0.0;
            self.hitBox.h = 0.0;
            self.hitBox.x = 0.0;
            self.hitBox.y = 0.0;
            return;
        }
        let renderX:f32 = match self.direction.as_str() {
            "up" => match self.swingPhase as f32 {
                0.0 | 1.0 | 2.0 => characterHitbox.x - 19.5 * (meshBox.scalingFactor * 1.167) + characterHitbox.w/2.0,
                3.0 => characterHitbox.x - 17.5 * (meshBox.scalingFactor * 1.167) + characterHitbox.w/2.0,
                4.0 => characterHitbox.x - 14.5 * (meshBox.scalingFactor * 1.167) + characterHitbox.w/2.0,
                5.0 => characterHitbox.x - 11.5 * (meshBox.scalingFactor * 1.167) + characterHitbox.w/2.0,
                _ => 0.0,
            }
            "down" => match self.swingPhase as f32 {
                0.0 => characterHitbox.x + 16.5 * (meshBox.scalingFactor * 1.167) + characterHitbox.w/2.0,
                1.0 => characterHitbox.x + 6.5 * (meshBox.scalingFactor * 1.167) + characterHitbox.w/2.0,
                2.0 => characterHitbox.x + -5.5 * (meshBox.scalingFactor * 1.167) + characterHitbox.w/2.0,
                3.0 => characterHitbox.x + -11.5 * (meshBox.scalingFactor * 1.167) + characterHitbox.w/2.0,
                4.0 => characterHitbox.x + -16.5 * (meshBox.scalingFactor * 1.167) + characterHitbox.w/2.0,
                5.0 => characterHitbox.x + -18.5 * (meshBox.scalingFactor * 1.167) + characterHitbox.w/2.0,
                _ => 0.0,
            },
            "left" => match self.swingPhase as f32 {
                0.0 => characterHitbox.x - 3.0 * 7.9 - characterHitbox.h /2.5,
                1.0  => characterHitbox.x - 11.0 * (meshBox.scalingFactor * 1.167) - characterHitbox.h /2.5,
                2.0 |3.0 |4.0 | 5.0 => characterHitbox.x - 12.0 * (meshBox.scalingFactor * 1.167) - characterHitbox.h /2.5,

                _ => 0.0,
            },
            "right" => match self.swingPhase as f32 {
                0.0 | 1.0 | 2.0  => characterHitbox.x + characterHitbox.h/2.5 + characterHitbox.w,
                3.0 => characterHitbox.x + 1.0 * (meshBox.scalingFactor * 1.167) + characterHitbox.h/2.5 + characterHitbox.w,
                4.0 => characterHitbox.x + 2.0 * (meshBox.scalingFactor * 1.167) + characterHitbox.h/2.5 + characterHitbox.w,
                5.0 => characterHitbox.x - 2.0 * (meshBox.scalingFactor * 1.167) + characterHitbox.h/2.5 + characterHitbox.w,
                _ => 0.0,
            },
            _ => 0.0,
        };
        let renderY:f32 = match self.direction.as_str() {
            "up" => match self.swingPhase as f32 {
                0.0 => characterHitbox.y - 3.0 * (meshBox.scalingFactor * 1.167),
                1.0 => characterHitbox.y - 11.0 * (meshBox.scalingFactor * 1.167),
                2.0 | 3.0 | 4.0 | 5.0 => characterHitbox.y - 13.0 * (meshBox.scalingFactor * 1.167),
                _ => 0.0
            }
            "down" => match self.swingPhase as f32 {
                0.0 | 1.0 | 2.0 | 5.0 => characterHitbox.y + characterHitbox.h,
                3.0 |4.0 => characterHitbox.y + (meshBox.scalingFactor * 1.167) * 2.0 + characterHitbox.h,
                _ => 0.0
            }
            "left" => match self.swingPhase as f32 {
                0.0 => characterHitbox.y + 9.0 * (meshBox.scalingFactor * 1.167) + characterHitbox.h/2.0,
                1.0 => characterHitbox.y + 2.0 * (meshBox.scalingFactor * 1.167) + characterHitbox.h/2.0,
                2.0 => characterHitbox.y - 4.0 * (meshBox.scalingFactor * 1.167) + characterHitbox.h/2.0,
                3.0 => characterHitbox.y - 10.0 * (meshBox.scalingFactor * 1.167) + characterHitbox.h/2.0,
                4.0 => characterHitbox.y - 13.0 * (meshBox.scalingFactor * 1.167) + characterHitbox.h/2.0,
                5.0 => characterHitbox.y - 14.0 * (meshBox.scalingFactor * 1.167) + characterHitbox.h/2.0,
                _ => 0.0
            }
            "right" => match self.swingPhase as f32 {
                0.0 | 1.0 | 2.0 | 3.0 => characterHitbox.y - 14.0 * (meshBox.scalingFactor * 1.167) + characterHitbox.h/2.0,
                4.0 => characterHitbox.y - 11.0 * (meshBox.scalingFactor * 1.167) + characterHitbox.h/2.0,
                5.0 => characterHitbox.y - 9.0 * (meshBox.scalingFactor * 1.167) + characterHitbox.h/2.0,
                _ => 0.0,
            }
            _ => 0.0,
        };


        self.hitBox = match self.direction.as_str() {
            "up" => FRect { x: renderX, y: renderY, w: self.swingUp[self.swingPhase].w * (meshBox.scalingFactor * 1.167), h: self.swingUp[self.swingPhase].h * (meshBox.scalingFactor * 1.167) },
            "down" => FRect { x: renderX, y: renderY, w: self.swingDown[self.swingPhase].w * (meshBox.scalingFactor * 1.167), h: self.swingDown[self.swingPhase].h * (meshBox.scalingFactor * 1.167) },
            "left" => FRect { x: renderX, y: renderY, w: self.swingLeft[self.swingPhase].w * (meshBox.scalingFactor * 1.167), h: self.swingLeft[self.swingPhase].h * (meshBox.scalingFactor * 1.167) },
            "right" => FRect { x: renderX, y: renderY, w: self.swingRight[self.swingPhase].w * (meshBox.scalingFactor * 1.167), h: self.swingRight[self.swingPhase].h * (meshBox.scalingFactor * 1.167) },
            _ => FRect::new(0.0, 0.0, 0.0, 0.0),
        };

        match self.direction.as_str() {
            "up" => renderer.copy(&textureVec[self.texturePos], self.swingUp[self.swingPhase], self.hitBox).unwrap(),
            "down" => renderer.copy(&textureVec[self.texturePos], self.swingDown[self.swingPhase], self.hitBox).unwrap(),
            "left" => renderer.copy(&textureVec[self.texturePos], self.swingLeft[self.swingPhase], self.hitBox).unwrap(),
            "right" => renderer.copy(&textureVec[self.texturePos], self.swingRight[self.swingPhase], self.hitBox).unwrap(),
            _ => return
        };

        self.swingPhaseFloat += 0.5;
        self.swingPhase = self.swingPhaseFloat.floor() as usize;
    }
}

#[derive(Clone)]
pub struct enemy {
    pub x: f32,
    pub y: f32,
    pub(crate) direction: String,
    pub(crate) walkingPhase: usize,
    enemyUp: Vec<FRect>,
    enemyDown: Vec<FRect>,
    enemyRight: Vec<FRect>,
    enemyLeft: Vec<FRect>,
    pub hitBox: FRect,
    pub health: f32,
    pub damage: f32,
    pub(crate) lastPhaseChange: Instant,
    pub render: bool,
    pub timeSinceHit: Instant,
    pub(crate) roam: bool,
    pub(crate) attacks: attacks,
    pub roamPattern: roamPattern,
    texturePos: usize,
    pub speed: f32,
}
impl enemy {
    pub fn new(x: f32, y: f32, enemyUp: Vec<FRect>, enemyDown: Vec<FRect>, enemyLeft: Vec<FRect>, enemyRight: Vec<FRect>, health: f32, damage: f32, attacks: attacks, roamPattern: roamPattern, texturePos: usize) -> enemy {enemy{
        x,
        y,
        direction: "up".to_string(),
        walkingPhase: 0,
        enemyUp,
        enemyDown,
        enemyLeft,
        enemyRight,
        hitBox: FRect{x, y, w: 0.0, h: 0.0},
        health,
        damage,
        lastPhaseChange: Instant::now(),
        render: true,
        timeSinceHit: Instant::now(),
        roam: true,
        attacks,
        roamPattern,
        texturePos,
        speed: 0.0
    }}
    pub fn render(&mut self, textureVec: &Vec<Texture>, renderer: &mut WindowCanvas, meshBox: &mut meshBox) {
        if !self.render{
            return;
        }
        self.hitBox.x = (self.x - meshBox.x) * meshBox.scalingFactor;
        self.hitBox.y = (self.y - meshBox.y) * meshBox.scalingFactor;

        let rectSet = match self.direction.as_str() {
            "up" => &self.enemyUp,
            "down" => &self.enemyDown,
            "right" => &self.enemyRight,
            "left" => &self.enemyLeft,
            _ => &self.enemyDown
        };

        self.hitBox.w = rectSet[self.walkingPhase].w * meshBox.scalingFactor;
        self.hitBox.h = rectSet[self.walkingPhase].h * meshBox.scalingFactor;

        self.hitBox.x -= self.hitBox.w / 2.0;
        self.hitBox.y -= self.hitBox.h / 2.0;

        renderer.copy(&textureVec[self.texturePos], rectSet[self.walkingPhase], self.hitBox).unwrap();
    }
    pub fn update(&mut self) {
        if self.timeSinceHit.elapsed().as_millis() <= 250 {
            self.render = !self.render;
        }
        else {
            self.render = true;
        }
    }
    pub fn updatePosition(&mut self, x: f32, y: f32, backgroundTexture: &Texture, meshBox: &meshBox) {
        self.x += x;
        self.y += y;

        if self.x < 0.0 {
            self.x = 0.0;
        }
        if self.y < 0.0 {
            self.y = 0.0;
        }
        if self.x + self.hitBox.w / meshBox.scalingFactor > backgroundTexture.width() as f32 {
            self.x = backgroundTexture.width() as f32 - self.hitBox.w;
        }
        if self.y + self.hitBox.h / meshBox.scalingFactor > backgroundTexture.height() as f32 {
            self.y = backgroundTexture.height() as f32 - self.hitBox.h;
        }
    }
}