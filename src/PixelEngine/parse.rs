use std::fs;
use sdl3::render::{Texture, WindowCanvas};
use serde_json::Value;
use sdl3::render::FRect;
use sdl3::video::Window;
use crate::PixelEngine::attack::attacks;
use crate::PixelEngine::basic::{enemy, hazard, mainCharacter, meshBox};
use crate::PixelEngine::bosses::boss;
use crate::PixelEngine::objects::object;
use crate::PixelEngine::roam::roamPattern;
use crate::PixelEngine::trigger::trigger;

pub fn loadSaveFromJson (path: String) -> (mainCharacter, String, f32, f32) {
    let content = fs::read_to_string(path + "save.json").unwrap();
    let data: Value = serde_json::from_str(&content).unwrap();

    let mainCharacter = mainCharacter::new(data["mainX"].as_f64().unwrap() as f32, data["mainY"].as_f64().unwrap() as f32, data["maxHealth"].as_f64().unwrap() as f32, data["damage"].as_f64().unwrap() as f32);
    let path = data["currentArea"].as_str().unwrap();

    (mainCharacter, path.to_string(), data["x"].as_f64().unwrap() as f32, data["y"].as_f64().unwrap() as f32)
}

pub fn createEnvironmentFromJson (file: String, trueTextureVec: &mut Vec<Texture>, renderer: &mut WindowCanvas, window: &Window, saveLocation: String) -> (Vec<String>, meshBox, Vec<enemy>, Vec<trigger>, Vec<hazard>, Vec<object>, Vec<boss>) {
    let meshBox: meshBox;
    let mut textureVec = Vec::new();
    let mut enemies = Vec::new();
    let mut triggerVec = Vec::new();
    let mut hazardVec = Vec::new();
    let mut objectVec = Vec::new();
    let mut bosses = Vec::new();

    let content = fs::read_to_string(&file).unwrap();
    let data: Value = serde_json::from_str(&content).unwrap();

    for meshBox in data["meshBox"].as_array().unwrap() {
        textureVec.push(meshBox["foreground"].as_str().unwrap().to_string());
        textureVec.push(meshBox["background"].as_str().unwrap().to_string());
        for trigger in meshBox["triggers"].as_array().unwrap() {
            let triggerArea = FRect::new(
                trigger["x"].as_f64().unwrap() as f32,
                trigger["y"].as_f64().unwrap() as f32,
                trigger["w"].as_f64().unwrap() as f32,
                trigger["h"].as_f64().unwrap() as f32,
            );
            let mut strings = Vec::new();
            for string in trigger["strings"].as_array().unwrap() {
                strings.push(string.as_str().unwrap().to_string());
            }
            triggerVec.push(trigger::new(trigger["triggerType"].as_str().unwrap().to_string(), triggerArea, strings, trueTextureVec, renderer));
        }
        for hazard in meshBox["hazards"].as_array().unwrap() {
            let hazardArea = FRect::new(
                hazard["x"].as_f64().unwrap() as f32,
                hazard["y"].as_f64().unwrap() as f32,
                hazard["w"].as_f64().unwrap() as f32,
                hazard["h"].as_f64().unwrap() as f32,
            );
            hazardVec.push(hazard::new(hazard["damage"].as_f64().unwrap() as f32, hazardArea));
        }
    }
    meshBox = meshBox::new(0.0, 0.0,1+trueTextureVec.len(), window);

    let content = fs::read_to_string(saveLocation.clone() + "enemies.json").unwrap();
    let enemyData: Value = serde_json::from_str(&content).unwrap();
    let mut texturePos = trueTextureVec.len() + textureVec.len();


    for enemy in data["enemies"].as_array().unwrap() {
        for enemyType in enemyData[enemy["enemyType"].as_str().unwrap().to_string()].as_array().unwrap() {
            let mut up = Vec::new();
            let mut down = Vec::new();
            let mut left = Vec::new();
            let mut right = Vec::new();

            for frect in enemyType["up"].as_array().unwrap() {
                up.push(FRect::new(
                    frect["x"].as_f64().unwrap() as f32,
                    frect["y"].as_f64().unwrap() as f32,
                    frect["w"].as_f64().unwrap() as f32,
                    frect["h"].as_f64().unwrap() as f32,
                ))
            }
            for frect in enemyType["down"].as_array().unwrap() {
                down.push(FRect::new(
                    frect["x"].as_f64().unwrap() as f32,
                    frect["y"].as_f64().unwrap() as f32,
                    frect["w"].as_f64().unwrap() as f32,
                    frect["h"].as_f64().unwrap() as f32,
                ))
            }
            for frect in enemyType["left"].as_array().unwrap() {
                left.push(FRect::new(
                    frect["x"].as_f64().unwrap() as f32,
                    frect["y"].as_f64().unwrap() as f32,
                    frect["w"].as_f64().unwrap() as f32,
                    frect["h"].as_f64().unwrap() as f32,
                ))
            }
            for frect in enemyType["right"].as_array().unwrap() {
                right.push(FRect::new(
                    frect["x"].as_f64().unwrap() as f32,
                    frect["y"].as_f64().unwrap() as f32,
                    frect["w"].as_f64().unwrap() as f32,
                    frect["h"].as_f64().unwrap() as f32,
                ))
            }
            let roamArea = FRect::new(
                enemy["roamX"].as_f64().unwrap() as f32,
                enemy["roamY"].as_f64().unwrap() as f32,
                enemy["roamW"].as_f64().unwrap() as f32,
                enemy["roamH"].as_f64().unwrap() as f32,
            );
            enemies.push(enemy::new(
                enemy["x"].as_f64().unwrap() as f32,
                enemy["y"].as_f64().unwrap() as f32,
                up,
                down,
                left,
                right,
                enemyType["health"].as_f64().unwrap() as f32,
                enemyType["damage"].as_f64().unwrap() as f32,
                attacks::new(enemyType["attackType"].as_str().unwrap().to_string()),
                roamPattern::new(enemyType["roamType"].as_str().unwrap().to_string(), roamArea),
                texturePos.clone()
            ));
            textureVec.push("src/Assets/".to_string() + enemyType["textureFile"].as_str().unwrap());
        }
        texturePos += 1;
    }
    for object in data["objects"].as_array().unwrap() {
        let area = FRect::new(
            object["x"].as_f64().unwrap() as f32,
            object["y"].as_f64().unwrap() as f32,
            object["w"].as_f64().unwrap() as f32,
            object["h"].as_f64().unwrap() as f32,
        );
        let areaOfEffect = FRect::new(
            object["ex"].as_f64().unwrap() as f32,
            object["ey"].as_f64().unwrap() as f32,
            object["ew"].as_f64().unwrap() as f32,
            object["eh"].as_f64().unwrap() as f32,
        );
        let mut animations = Vec::new();
        for frect in object["animations"].as_array().unwrap() {
            animations.push(FRect::new(
                frect["x"].as_f64().unwrap() as f32,
                frect["y"].as_f64().unwrap() as f32,
                frect["w"].as_f64().unwrap() as f32,
                frect["h"].as_f64().unwrap() as f32,
            ))
        }
        let newObject = object::new(area, areaOfEffect, object["objectType"].as_str().unwrap().to_string(), animations, texturePos);
        objectVec.push(newObject);
        texturePos += 1;
        textureVec.push("src/Assets/".to_string() + object["texture"].as_str().unwrap());
    }

    let content = fs::read_to_string(saveLocation + "bosses.json").unwrap();
    let bossData: Value = serde_json::from_str(&content).unwrap();

    for boss in data["bosses"].as_array().unwrap() {
        let mut up = Vec::new();
        let mut down = Vec::new();
        let mut left = Vec::new();
        let mut right = Vec::new();

        for frect in bossData[boss["boss"].as_str().unwrap().to_string()]["up"].as_array().unwrap() {
            up.push(FRect::new(
                frect["x"].as_f64().unwrap() as f32,
                frect["y"].as_f64().unwrap() as f32,
                frect["w"].as_f64().unwrap() as f32,
                frect["h"].as_f64().unwrap() as f32,
            ))
        }
        for frect in bossData[boss["boss"].as_str().unwrap().to_string()]["down"].as_array().unwrap() {
            down.push(FRect::new(
                frect["x"].as_f64().unwrap() as f32,
                frect["y"].as_f64().unwrap() as f32,
                frect["w"].as_f64().unwrap() as f32,
                frect["h"].as_f64().unwrap() as f32,
            ))
        }
        for frect in bossData[boss["boss"].as_str().unwrap().to_string()]["left"].as_array().unwrap() {
            left.push(FRect::new(
                frect["x"].as_f64().unwrap() as f32,
                frect["y"].as_f64().unwrap() as f32,
                frect["w"].as_f64().unwrap() as f32,
                frect["h"].as_f64().unwrap() as f32,
            ))
        }
        for frect in bossData[boss["boss"].as_str().unwrap().to_string()]["right"].as_array().unwrap() {
            right.push(FRect::new(
                frect["x"].as_f64().unwrap() as f32,
                frect["y"].as_f64().unwrap() as f32,
                frect["w"].as_f64().unwrap() as f32,
                frect["h"].as_f64().unwrap() as f32,
            ))
        }

        bosses.push(boss::new(
            boss["boss"].as_str().unwrap().to_string(),
            boss["x"].as_f64().unwrap() as f32,
            boss["y"].as_f64().unwrap() as f32,
            boss["tx"].as_f64().unwrap() as f32,
            boss["ty"].as_f64().unwrap() as f32,
            boss["tw"].as_f64().unwrap() as f32,
            boss["th"].as_f64().unwrap() as f32,
            up,
            down,
            left,
            right,
            bossData[boss["boss"].as_str().unwrap().to_string()]["damage"].as_f64().unwrap() as f32,
            bossData[boss["boss"].as_str().unwrap().to_string()]["health"].as_f64().unwrap() as f32,
            texturePos,
        ));
        textureVec.push("src/Assets/".to_string() + bossData[boss["boss"].as_str().unwrap().to_string()]["textureFile"].as_str().unwrap());
        textureVec.push("src/Assets/".to_string() + bossData[boss["boss"].as_str().unwrap().to_string()]["swordFile"].as_str().unwrap());
        texturePos += 1;
    }
    (textureVec, meshBox, enemies, triggerVec, hazardVec, objectVec, bosses)
}