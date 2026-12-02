use macroquad::{color, math::*};

use crate::{menus::*, scenes::{Scene, Transition}, screen::{Background}};

const PROPERTIES: DrawProperties = DrawProperties {
    unselected_color: color::WHITE,
    selected_color: color::YELLOW,
    text_color: color::BLACK,
    position_offset: vec2(0.0, 0.0),
    item_gap: 1.5,
    font_size: 0.75,
};


pub struct OptionsScene {
    menu: Menu<1>,
    background: Background,
}

impl OptionsScene {
    pub fn new() -> OptionsScene {
        OptionsScene {
            menu: Menu::new([
                Box::new(Button {
                    text: "SAVE & EXIT",
                    size: vec2(4.0, 1.0),
                    press_action: || Transition::Remove
                }),
            ]),
            background: Background::new(),
        }
    }
}

impl Scene for OptionsScene {
    fn update(&mut self, _delta: f32, _sounds: &crate::sounds::SoundCollection) -> Transition {
        return self.menu.update();
    }

    fn draw(&self) {
        self.background.draw();
        self.menu.draw(&PROPERTIES);
    }
}
