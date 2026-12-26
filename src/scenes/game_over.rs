use macroquad::{color, input::{self, KeyCode}, math::*, shapes};

use crate::{core::{menus::*, scenes::*}, scenes, screen};

const TEXT_FONT_SIZE: f32 = 1.0;
const TEXT_START_HEIGHT: f32 = -2.5;
const TEXT_GAP: f32 = 1.0;
const TEXT_COLOR: color::Color = macroquad::color::WHITE;

const BACKGROUND_COLOR: color::Color = color::BLACK.with_alpha(0.7);
const PROPERTIES: DrawProperties = DrawProperties {
    unselected_color: color::WHITE,
    selected_color: color::YELLOW,
    accent_color: color::BLACK,
    position_offset: vec2(0.0, 2.0),
    item_gap: 1.5,
    font_size: 0.75,
};

pub struct GameOverScene {
    menu: Menu<2>,
    score: u64,
    highscore: u64
}

impl GameOverScene {
    pub fn new(score: u64, highscore: u64) -> GameOverScene {
        GameOverScene {
            menu: Menu::new([
                Box::new(Button {
                    text: "PLAY AGAIN",
                    size: vec2(4.0, 1.0),
                    press_action: || Transition::Clear(Box::new(
                            scenes::game::GameScene::new()))
                }),
                Box::new(Button {
                    text: "MAIN MENU",
                    size: vec2(4.0, 1.0),
                    press_action: || Transition::Clear(Box::new(
                            scenes::main_menu::MainMenuScene::new()))
                }),
            ]),
            score: score,
            highscore: highscore
        }
    }
}

impl Scene for GameOverScene {
    fn update(&mut self, _delta: f32) -> Transition {
        if input::is_key_pressed(KeyCode::Escape) {
            return Transition::Remove
        }
        return self.menu.update();
    }

    fn draw(&self) {
        let size = crate::screen::screen_size();
        shapes::draw_rectangle(0.0, 0.0, size.x, size.y, BACKGROUND_COLOR);

        let font_size = TEXT_FONT_SIZE * screen::pixels_per_unit();
        let lines = [
            "GAME OVER!",
            &format!("SCORE: {}", self.score),
            &format!("HIGH SCORE: {}", self.highscore)];
        let mut height = TEXT_START_HEIGHT;
        for line in lines {
            let dimensions = macroquad::text::measure_text(line, None, font_size as u16, 1.0);
            let dimensions = vec2(-dimensions.width, dimensions.height);
            let position = screen::world_to_screen_offset(vec2(0.0, height)) + dimensions * 0.5;
            macroquad::text::draw_text(line, position.x, position.y, font_size, TEXT_COLOR);
            height += TEXT_GAP;
        }


        self.menu.draw(&PROPERTIES)
    }
}
