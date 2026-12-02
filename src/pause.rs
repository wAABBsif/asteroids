use macroquad::{color, input::{self, KeyCode}, math::*, shapes};

use crate::{game, main_menu, menus::*, options, scenes::{Scene, Transition}};

const BACKGROUND_COLOR: color::Color = color::BLACK.with_alpha(0.7);
const PROPERTIES: DrawProperties = DrawProperties {
    unselected_color: color::WHITE,
    selected_color: color::YELLOW,
    text_color: color::BLACK,
    position_offset: vec2(0.0, 0.0),
    item_gap: 1.5,
    font_size: 0.75,
};

pub struct PauseScene {
    menu: Menu<4>
}

impl PauseScene {
    pub fn new() -> PauseScene {
        PauseScene {
            menu: Menu::new([
                Box::new(Button {
                    text: "RESUME",
                    size: vec2(4.0, 1.0),
                    press_action: || Transition::Remove
                }),
                Box::new(Button {
                    text: "RESTART",
                    size: vec2(4.0, 1.0),
                    press_action: || Transition::Clear(Box::new(game::GameScene::new()))
                }),
                Box::new(Button {
                    text: "OPTIONS",
                    size: vec2(4.0, 1.0),
                    press_action: || Transition::Add(Box::new(options::OptionsScene::new()))
                }),
                Box::new(Button {
                    text: "MAIN MENU",
                    size: vec2(4.0, 1.0),
                    press_action: || Transition::Clear(Box::new(main_menu::MainMenuScene::new()))
                }),
            ])
        }
    }
}

impl Scene for PauseScene {
    fn update(&mut self, _delta: f32, _sounds: &crate::sounds::SoundCollection) -> Transition {
        if input::is_key_pressed(KeyCode::Escape) {
            return Transition::Remove
        }
        return self.menu.update();
    }

    fn draw(&self) {
        let size = crate::screen::screen_size();
        shapes::draw_rectangle(0.0, 0.0, size.x, size.y, BACKGROUND_COLOR);
        return self.menu.draw(&PROPERTIES);
    }
}
