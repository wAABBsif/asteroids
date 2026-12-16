use macroquad::{color, math::*};

use crate::{save_data, scenes::{menus::*, Scene, Transition}, screen::Background};

const PROPERTIES: DrawProperties = DrawProperties {
    unselected_color: color::WHITE,
    selected_color: color::YELLOW,
    accent_color: color::BLACK,
    position_offset: vec2(0.0, 0.0),
    item_gap: 1.5,
    font_size: 0.75,
};


pub struct SettingsScene {
    menu: Menu<4>,
    background: Background,
    save_data: save_data::Data
}

impl SettingsScene {
    pub fn new() -> SettingsScene {
        let mut result = SettingsScene {
            menu: Menu::new([
                Box::new(Checkbox {
                    text: "PARTICLES",
                    size: 1.0,
                    left: -2.0,
                    text_offset: 1.5,
                    is_enabled: true
                }),
                Box::new(Checkbox {
                    text: "LIGHTING",
                    size: 1.0,
                    left: -2.0,
                    text_offset: 1.5,
                    is_enabled: true
                }),
                Box::new(Slider {
                    text: "VOLUME",
                    size: vec2(3.0, 1.0),
                    left: -4.0,
                    text_offset: 3.5,
                    value: 0.0,
                    step: 0.1
                }),
                Box::new(Button {
                    text: "SAVE & EXIT",
                    size: vec2(4.0, 1.0),
                    press_action: || Transition::Remove
                }),
            ]),
            background: Background::new(),
            save_data: save_data::Data::load().unwrap_or_default(),
        };

        let checkbox: &mut Checkbox = result.menu.items[0].as_any_mut().downcast_mut().unwrap();
        checkbox.is_enabled = result.save_data.settings.particles;
        let checkbox: &mut Checkbox = result.menu.items[1].as_any_mut().downcast_mut().unwrap();
        checkbox.is_enabled = result.save_data.settings.lighting;
        let slider: &mut Slider = result.menu.items[2].as_any_mut().downcast_mut().unwrap();
        slider.value = result.save_data.settings.volume;
        result
    }
}

impl Scene for SettingsScene {
    fn update(&mut self, _delta: f32) -> Transition {
        let checkbox: &Checkbox = self.menu.items[0].as_any().downcast_ref().unwrap();
        self.save_data.settings.particles = checkbox.is_enabled;
        let checkbox: &Checkbox = self.menu.items[1].as_any().downcast_ref().unwrap();
        self.save_data.settings.lighting = checkbox.is_enabled;
        let slider: &Slider = self.menu.items[2].as_any().downcast_ref().unwrap();
        self.save_data.settings.volume = slider.value;

        let result = self.menu.update();
        scenes::menus::set_sound_volume(self.save_data.settings.volume);

        if !matches!(result, Transition::None) {
            match self.save_data.save() {
                Ok(_v) => {}
                Err(_e) => println!("Failed to save data")
            }
        }
        result
    }

    fn draw(&self) {
        self.background.draw();
        self.menu.draw(&PROPERTIES);
    }
}
