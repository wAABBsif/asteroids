use macroquad::{color, math::*};

use crate::{game, menus::*, options, scenes::{Scene, Transition}, screen::{self, Background}};

const TITLE: &str = "Asteroids";
const TITLE_FONT_SIZE: f32 = 1.5;
const TITLE_HEIGHT: f32 = -1.5;
const TITLE_COLOR: color::Color = macroquad::color::WHITE;

const PROPERTIES: DrawProperties = DrawProperties {
    unselected_color: color::WHITE,
    selected_color: color::YELLOW,
    text_color: color::BLACK,
    position_offset: vec2(0.0, 1.5),
    item_gap: 1.5,
    font_size: 0.75,
};


pub struct MainMenuScene {
    menu: Menu<3>,
    background: Background,
}

impl MainMenuScene {
    pub fn new() -> MainMenuScene {
        MainMenuScene {
            menu: Menu::new([
                Box::new(Button {
                    text: "PLAY",
                    size: vec2(4.0, 1.0),
                    press_action: || Transition::Clear(Box::new(game::GameScene::new()))
                }),
                Box::new(Button {
                    text: "OPTIONS",
                    size: vec2(4.0, 1.0),
                    press_action: || Transition::Add(Box::new(options::OptionsScene::new()))
                }),
                Box::new(Button {
                    text: "QUIT",
                    size: vec2(4.0, 1.0),
                    press_action: || Transition::Exit
                }),
            ]),
            background: Background::new(),
        }
    }
}

impl Scene for MainMenuScene {
    fn update(&mut self, _delta: f32, _sounds: &crate::sounds::SoundCollection) -> Transition {
        return self.menu.update();
    }

    fn draw(&self) {
        let font_size = TITLE_FONT_SIZE * screen::pixels_per_unit();
        let dimensions = macroquad::text::measure_text(TITLE, None, font_size as u16, 1.0);
        let dimenions = vec2(-dimensions.width, dimensions.height);
        let position = screen::world_to_screen_offset(vec2(0.0, TITLE_HEIGHT)) + dimenions * 0.5;
        macroquad::text::draw_text(TITLE, position.x, position.y, font_size, TITLE_COLOR);
        self.background.draw();
        self.menu.draw(&PROPERTIES);
    }
}
