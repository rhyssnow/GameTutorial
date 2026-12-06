#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

pub mod roam;
pub mod attack;
pub mod parse;
pub mod trigger;
pub mod basic;
pub mod bosses;
pub mod objects;

use std::time::Instant;
use sdl3::render::{FRect, Texture, WindowCanvas};
use sdl3::keyboard::Scancode;
use sdl3::pixels::Color;
use sdl3::video::Window;
use serde_json::Value;
use crate::PixelEngine::basic::{enemy, meshBox, mainCharacter, hazard};
use crate::PixelEngine::bosses::boss;
use crate::PixelEngine::objects::object;

pub struct pixelEngine {
    pub(crate) meshBox: meshBox,
    pub(crate) mainCharacter: mainCharacter,
    enemies: Vec<enemy>,
    pub(crate) triggers: Vec<trigger::trigger>,
    hazards: Vec<hazard>,
    objects: Vec<object>,
    currentArea: String,
    pub(crate) alive: bool,
    bosses: Vec<boss>,
}

impl pixelEngine {
    pub fn new(meshBox: meshBox, mainCharacter: mainCharacter, enemies: Vec<enemy>, bosses: Vec<boss>, triggers: Vec<trigger::trigger>, hazards: Vec<hazard>, objects: Vec<object>, currentArea: String) -> pixelEngine {pixelEngine{ meshBox, mainCharacter, enemies, bosses, alive: true, triggers, hazards, objects, currentArea}}

    pub fn input (&mut self, window: &Window, textureVec: &Vec<Texture>, running: &mut bool, saveLocation: String, keybinds: &Value) {
        let mut eventPump = sdl3::init().unwrap().event_pump().unwrap();
        let keyboardState = eventPump.keyboard_state();
        let mut speed = 1.0;
        let mut walking = false;
        let mut arrowKeys = false;
        let mut usedStamina = false;

        let mut moveBackInDirection = Vec::new();
        let mut moveMainInDirection = Vec::new();

        if keyboardState.is_scancode_pressed(Scancode::Space) && !self.mainCharacter.jumping && self.mainCharacter.stats.stamina > 1.0 && self.mainCharacter.timeSinceJumped.elapsed().as_millis() > 100 {
            self.mainCharacter.velocity = 10.0;
            self.mainCharacter.stats.stamina -= 2.5;
            usedStamina = true;
        }
        if self.mainCharacter.jumping {
            usedStamina = true;
        }

        if !keyboardState.is_scancode_pressed(Scancode::from_name(keybinds["jump"].as_str().unwrap()).unwrap()) && self.mainCharacter.jumping && self.mainCharacter.velocity > 0.1 {
            self.mainCharacter.velocity = 0.1;
        }

        if keyboardState.is_scancode_pressed(Scancode::from_name(keybinds["up"].as_str().unwrap()).unwrap()){
            self.mainCharacter.direction = "up".to_string();
            arrowKeys = true;
        }
        if keyboardState.is_scancode_pressed(Scancode::from_name(keybinds["down"].as_str().unwrap()).unwrap()){
            self.mainCharacter.direction = "down".to_string();
            arrowKeys = true;
        }
        if keyboardState.is_scancode_pressed(Scancode::from_name(keybinds["left"].as_str().unwrap()).unwrap()){
            self.mainCharacter.direction = "left".to_string();
            arrowKeys = true;
        }
        if keyboardState.is_scancode_pressed(Scancode::from_name(keybinds["right"].as_str().unwrap()).unwrap()){
            self.mainCharacter.direction = "right".to_string();
            arrowKeys = true;
        }
        if self.mainCharacter.swordAttack.swingPhase != 6 {
            self.mainCharacter.direction = self.mainCharacter.swordAttack.direction.clone();
            arrowKeys = true;
        }

        if keyboardState.is_scancode_pressed(Scancode::from_name(keybinds["moveUp"].as_str().unwrap()).unwrap()) && !keyboardState.is_scancode_pressed(Scancode::from_name(keybinds["moveDown"].as_str().unwrap()).unwrap())  {
            walking = true;
            if !arrowKeys {
                self.mainCharacter.direction = "up".to_string();
            }
            if self.meshBox.endOfDirection.contains(&"up".to_string()) || self.mainCharacter.y > window.size_in_pixels().1 as f32 / 2.0 {
                moveMainInDirection.push("up".to_string());
            }
            else {
                moveBackInDirection.push("up".to_string());
            }
        }
        if keyboardState.is_scancode_pressed(Scancode::from_name(keybinds["moveDown"].as_str().unwrap()).unwrap()) && !keyboardState.is_scancode_pressed(Scancode::from_name(keybinds["moveUp"].as_str().unwrap()).unwrap())  {
            walking = true;
            if !arrowKeys {
                self.mainCharacter.direction = "down".to_string();
            }
            if self.meshBox.endOfDirection.contains(&"down".to_string()) || self.mainCharacter.y < window.size_in_pixels().1 as f32 / 2.0 {
                moveMainInDirection.push("down".to_string());
            }
            else {
                moveBackInDirection.push("down".to_string());
            }
        }
        if keyboardState.is_scancode_pressed(Scancode::from_name(keybinds["moveLeft"].as_str().unwrap()).unwrap()) && !keyboardState.is_scancode_pressed(Scancode::from_name(keybinds["moveRight"].as_str().unwrap()).unwrap())  {
            walking = true;
            if !arrowKeys {
                self.mainCharacter.direction = "left".to_string();
            }
            if self.meshBox.endOfDirection.contains(&"left".to_string()) || self.mainCharacter.x > window.size_in_pixels().0 as f32 / 2.0 -35.0 {
                moveMainInDirection.push("left".to_string());
            }
            else {
                moveBackInDirection.push("left".to_string());
            }
        }
        if keyboardState.is_scancode_pressed(Scancode::from_name(keybinds["moveRight"].as_str().unwrap()).unwrap()) && !keyboardState.is_scancode_pressed(Scancode::from_name(keybinds["moveLeft"].as_str().unwrap()).unwrap())  {
            walking = true;
            if !arrowKeys {
                self.mainCharacter.direction = "right".to_string();
            }
            if self.meshBox.endOfDirection.contains(&"right".to_string()) || self.mainCharacter.x < window.size_in_pixels().0 as f32 / 2.0 -35.0 {
                moveMainInDirection.push("right".to_string());
            }
            else {
                moveBackInDirection.push("right".to_string());
            }
        }

        if keyboardState.is_scancode_pressed(Scancode::from_name(keybinds["jump"].as_str().unwrap()).unwrap()) && walking == true {
            usedStamina = true;
            if self.mainCharacter.stats.stamina > 0.0 {
                if self.mainCharacter.jumping {
                    speed *= 1.3;
                    self.mainCharacter.stats.stamina -= 0.035;
                }
                else{
                    speed *= 1.25;
                    self.mainCharacter.stats.stamina -= 0.05;
                }
            }
        }

        if keyboardState.is_scancode_pressed(Scancode::from_name(keybinds["attack"].as_str().unwrap()).unwrap()) && self.mainCharacter.swordAttack.swingCooldown.elapsed().as_millis() > 350 && self.mainCharacter.stats.stamina > 1.0 && !self.mainCharacter.jumping{
            self.mainCharacter.swordAttack.swingPhase = 0;
            self.mainCharacter.swordAttack.swingPhaseFloat = 0.0;
            self.mainCharacter.swordAttack.direction = self.mainCharacter.direction.clone();
            self.mainCharacter.stats.stamina -= 3.0;
            self.mainCharacter.swordAttack.swingCooldown = Instant::now();
            usedStamina = true;
        }

        for object in self.objects.iter_mut() {
            object.updateInput(&self.mainCharacter, window, &keyboardState, &self.meshBox, &self.currentArea, saveLocation.clone(), keybinds);
        }

        let directions = [moveBackInDirection.clone(), moveMainInDirection.clone()].concat();
        if !directions.contains(&self.mainCharacter.direction){
            speed /= 3.0;
        }
        if (directions.contains(&"up".to_string()) || directions.contains(&"down".to_string())) && (directions.contains(&"left".to_string())  || directions.contains(&"right".to_string())) {
            speed /= 1.5;
        }

        for direction in moveMainInDirection {
            match direction.as_str() {
                "up" => self.mainCharacter.updatePosition(0.0, -5.0 * speed, window),
                "down" => self.mainCharacter.updatePosition(0.0, 5.0 * speed, window),
                "left" => self.mainCharacter.updatePosition(-5.0 * speed, 0.0, window),
                "right" => self.mainCharacter.updatePosition(5.0 * speed, 0.0, window),
                &_ => {}
            }
        }
        for direction in moveBackInDirection {
            match direction.as_str() {
                "up" => self.meshBox.updatePosition(0.0, -1.0 * speed, &textureVec[self.meshBox.texturePos]),
                "down" => self.meshBox.updatePosition(0.0, 1.0 * speed, &textureVec[self.meshBox.texturePos]),
                "left" => self.meshBox.updatePosition(-1.0 * speed, 0.0, &textureVec[self.meshBox.texturePos]),
                "right" => self.meshBox.updatePosition(1.0 * speed, 0.0, &textureVec[self.meshBox.texturePos]),
                &_ => {}
            }
        }

        if walking {
            self.mainCharacter.walkPhaseChange();

            if !usedStamina &&self.mainCharacter.stats.stamina < self.mainCharacter.stats.maxStamina {
                self.mainCharacter.stats.stamina += 0.04;
            }
        }
        else {
            self.mainCharacter.walkingPhase = 0;
            if self.mainCharacter.stats.stamina < self.mainCharacter.stats.maxStamina - 0.1 {
                self.mainCharacter.stats.stamina += 0.05;
            }
        }

        if self.mainCharacter.stats.stamina > self.mainCharacter.stats.maxStamina {
            self.mainCharacter.stats.stamina = self.mainCharacter.stats.maxStamina;
        }
        if self.mainCharacter.stats.mana > self.mainCharacter.stats.maxMana {
            self.mainCharacter.stats.mana = self.mainCharacter.stats.maxMana;
        }
        if self.mainCharacter.stats.health > self.mainCharacter.stats.maxHealth {
            self.mainCharacter.stats.health = self.mainCharacter.stats.maxHealth;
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
    pub fn update(&mut self, mut textureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas, window: &mut Window, running: &mut bool, parentFunc: &mut bool, saveLocation: String, keybinds: &Value) {
        self.mainCharacter.update();
        for enemy in self.enemies.iter_mut() {
            damageMainCharacter(&mut self.mainCharacter, window, enemy.hitBox, enemy.damage, &mut self.alive);
            if hitboxDetector(enemy.hitBox, self.mainCharacter.swordAttack.hitBox) {
                let speed = 1.0;
                let mainPosX = self.mainCharacter.x + self.meshBox.x * self.meshBox.scalingFactor;
                let mainPosY = self.mainCharacter.y + self.meshBox.y * self.meshBox.scalingFactor;

                let dx = mainPosX - enemy.x * self.meshBox.scalingFactor;
                let dy = mainPosY - enemy.y * self.meshBox.scalingFactor;

                let m = movementCalculator(dx, dy, speed);

                enemy.health -= self.mainCharacter.stats.damage;
                enemy.updatePosition(-m.0, -m.1, &textureVec[self.meshBox.texturePos], &self.meshBox);
                enemy.timeSinceHit = Instant::now();
            }
            enemy.update();
        }
        let mut enemiesClone=self.enemies.clone();
        let texturePos = self.meshBox.texturePos;
        for enemyPos in 0..self.enemies.len() {
            if self.enemies[enemyPos].roam {
                enemiesClone[enemyPos].roamPattern.roam(&mut self.mainCharacter, &mut self.meshBox, &mut self.enemies[enemyPos], &textureVec[texturePos]);
                self.enemies[enemyPos].roamPattern = enemiesClone[enemyPos].roamPattern.clone();
            }
            else {
                enemiesClone[enemyPos].attacks.attack(&mut self.mainCharacter, &mut self.meshBox, &mut self.enemies[enemyPos], &textureVec[texturePos]);
                self.enemies[enemyPos].attacks = enemiesClone[enemyPos].attacks.clone();
            }
        }

        for trigger in self.triggers.iter_mut() {
            trigger.trigger(&mut self.meshBox, &mut self.mainCharacter, &mut self.enemies, &mut self.bosses, &mut textureVec, renderer, window, running, parentFunc, saveLocation.clone(), keybinds);
        }
        for hazard in self.hazards.iter_mut() {
            hazard.update(&mut self.mainCharacter, &mut self.enemies, &mut self.meshBox, &mut self.alive, textureVec);
        }
        for boss in self.bosses.iter_mut() {
            boss.update(&mut self.mainCharacter, &mut self.meshBox, textureVec, window, &mut self.alive);
        }

        let mut removeEnemy = Vec::new();
        for enemy in 0..self.enemies.len() {
            if self.enemies[enemy].health < 0.0 {
                removeEnemy.push(enemy);
            }
        }
        removeEnemy.sort_by(|a, b| b.cmp(a));
        for enemy in removeEnemy {
            self.enemies.remove(enemy);
        }

        let mut removeBoss = Vec::new();
        for boss in 0..self.bosses.len() {
            if self.bosses[boss].dead {
                removeBoss.push(boss);
            }
        }
        removeBoss.sort_by(|a, b| b.cmp(a));
        for boss in removeBoss {
            self.bosses.remove(boss);
        }
    }
    pub fn render(&mut self, textureVec: &Vec<Texture>, renderer: &mut WindowCanvas, window: &Window) {
        renderer.set_draw_color(Color::RGB(50, 155, 50));

        let crestRenderArea = FRect::new(0.0, 0.0, 104.0, 115.0);

        self.meshBox.render(textureVec, renderer, window, false, Some(&mut self.mainCharacter));

        let mut renderThings = Vec::new();
        if self.mainCharacter.render {
            renderThings.push((0, (self.mainCharacter.y + self.mainCharacter.hitBox.h) / 6.0 + self.meshBox.y, 0));
        }
        for enemy in 0.. self.enemies.len() {
            if self.enemies[enemy].render {
                renderThings.push((enemy, self.enemies[enemy].y + self.enemies[enemy].hitBox.h /12.0, 1));
            }
        }
        for boss in 0.. self.bosses.len() {
            if self.bosses[boss].render {
                renderThings.push((boss, self.bosses[boss].y + self.bosses[boss].hitbox.h /12.0, 2));
            }
        }
        for object in 0..self.objects.len() {
            renderThings.push((object, self.objects[object].area.y + self.objects[object].area.h, 3));
        }
        if renderThings.len() > 0 {
            renderThings.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            for thing in renderThings {
                match thing.2 {
                    0 => self.mainCharacter.render(textureVec, renderer, &self.meshBox),
                    1 => self.enemies[thing.0].render(textureVec, renderer, &mut self.meshBox),
                    2 => self.bosses[thing.0].render(textureVec, renderer, &mut self.meshBox),
                    3 => self.objects[thing.0].render(renderer, &self.meshBox, textureVec, window, &self.mainCharacter),
                    _ => {}
                }
            }
        }

        self.mainCharacter.swordAttack.render(renderer, self.mainCharacter.hitBox, textureVec, &self.meshBox);
        self.meshBox.renderForeground(textureVec, renderer, false);
        self.mainCharacter.stats.render(renderer);

        renderer.copy(&textureVec[self.mainCharacter.stats.texturePos], None, crestRenderArea).unwrap();
    }

}
fn hitboxDetector(hitbox1: FRect, hitbox2: FRect) -> bool {
    let mut touching = true;

    let top1 = hitbox1.y;
    let bottom1 = hitbox1.y + hitbox1.h;
    let left1 = hitbox1.x;
    let right1 = hitbox1.x + hitbox1.w;

    let top2 = hitbox2.y;
    let bottom2 = hitbox2.y + hitbox2.h;
    let left2 = hitbox2.x;
    let right2 = hitbox2.x + hitbox2.w;

    if bottom1 < top2{
        touching = false;
    }
    if top1 > bottom2{
        touching = false;
    }
    if left1 > right2{
        touching = false;
    }
    if right1 < left2{
        touching = false;
    }

    touching
}

fn movementCalculator(dx: f32, dy: f32, speed: f32) -> (f32, f32) {
    let mut dxRatio = dx / dy;
    if dxRatio < 0.0{
        dxRatio = -dxRatio;
    }
    dxRatio += 1.0;

    let mut my = speed / dxRatio;
    let mut mx = speed - my;
    if my > speed {
        mx = speed / dxRatio;
        my = speed - my;
    }

    if dx < 0.0 {
        mx = -mx;
    }
    if dy < 0.0 {
        my = -my;
    }
    (mx, my)
}

fn asPositive(x: f32) -> f32 {
    let mut returnVal = x;
    if returnVal.is_sign_negative() {
        returnVal = -returnVal;
    }
    returnVal
}

fn damageMainCharacter (mainCharacter: &mut mainCharacter, window: &Window, enemyHitbox: FRect, damage: f32, alive: &mut bool) {
    let enemyUsedHitbox = FRect::new(
        enemyHitbox.x + enemyHitbox.w * 0.1,
        enemyHitbox.y + enemyHitbox.h * 0.1,
        enemyHitbox.w * 0.8,
        enemyHitbox.h * 0.8
    );
    if hitboxDetector(enemyUsedHitbox, mainCharacter.hitBox) && !mainCharacter.immune {
        mainCharacter.timeSinceHit = Instant::now();
        mainCharacter.stats.health -= damage;
        mainCharacter.immune = true;
        let speed = 20.0;

        let dx = mainCharacter.x - enemyUsedHitbox.x;
        let dy = mainCharacter.y - enemyUsedHitbox.y;

        let m = movementCalculator(dx, dy, speed);

        mainCharacter.updatePosition(m.0, m.1, window);
        if mainCharacter.stats.health <= 0.0 {
            *alive = false;
        }
    }
}