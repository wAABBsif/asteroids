use macroquad::{color, math::*};

use crate::{save_data, screen::{self, Background}};
use crate::core::{menus::*, scenes::*};
use crate::scenes::{game, settings};

const TITLE: &str = "Asteroids";
const TITLE_FONT_SIZE: f32 = 1.5;
const TITLE_HEIGHT: f32 = -3.0;

const SCORE_FONT_SIZE: f32 = 0.75;
const SCORE_HEIGHT: f32 = -1.5;

const TEXT_COLOR: color::Color = macroquad::color::WHITE;

const PROPERTIES: DrawProperties = DrawProperties {
    unselected_color: color::WHITE,
    selected_color: color::YELLOW,
    accent_color: color::BLACK,
    position_offset: vec2(0.0, 1.5),
    item_gap: 1.5,
    font_size: 0.75,
};


pub struct MainMenuScene {
    menu: Menu<3>,
    background: Background,
    save_data: save_data::Data,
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
                    text: "SETTINGS",
                    size: vec2(4.0, 1.0),
                    press_action: || Transition::Add(Box::new(settings::SettingsScene::new()))
                }),
                Box::new(Button {
                    text: "QUIT",
                    size: vec2(4.0, 1.0),
                    press_action: || Transition::Exit
                }),
            ]),
            background: Background::new(),
            save_data: save_data::Data::load().unwrap_or_default()
        }
    }
}

impl Scene for MainMenuScene {
    fn update(&mut self, _delta: f32) -> Transition {
        return self.menu.update();
    }

    fn draw(&self) {
        self.background.draw();

        let font_size = TITLE_FONT_SIZE * screen::pixels_per_unit();
        let dimensions = macroquad::text::measure_text(TITLE, None, font_size as u16, 1.0);
        let dimensions = vec2(-dimensions.width, dimensions.height);
        let position = screen::world_to_screen_offset(vec2(0.0, TITLE_HEIGHT)) + dimensions * 0.5;
        macroquad::text::draw_text(TITLE, position.x, position.y, font_size, TEXT_COLOR);

        let text = &format!("HIGH SCORE: {}", self.save_data.highscore);
        let font_size = SCORE_FONT_SIZE * screen::pixels_per_unit();
        let dimensions = macroquad::text::measure_text(text, None, font_size as u16, 1.0);
        let dimensions = vec2(-dimensions.width, dimensions.height);
        let position = screen::world_to_screen_offset(vec2(0.0, SCORE_HEIGHT)) + dimensions * 0.5;
        macroquad::text::draw_text(text, position.x, position.y, font_size, TEXT_COLOR);

        self.menu.draw(&PROPERTIES);
    }
}
