use crate::PixelUI::button::sceneButton;

mod button;

pub struct pixelUI {
    scene: String,
    pub start: bool,
    sceneButtons: Vec<sceneButton>
}

impl pixelUI {
    pub fn new () -> pixelUI {
        let sceneButtons = Vec::new();

        pixelUI {
            scene: "home".to_string(),
            start: false,
            sceneButtons,
        }
    }

    pub fn input (&mut self) {

    }

    pub fn update (&mut self) {
        if self.scene == "start" {
            self.start = true;
        }
    }

    pub fn render (&mut self) {

    }
}

fn buildScene(sceneButtons: &mut Vec<sceneButton>, scene: String) {
    match scene.as_str() {
        "home" => {
            //sceneButtons.push(sceneButton::new(
            //    "start".to_string(),

            //))
        }
        _ => {}
    }
}