mod player;
mod bullet;
mod asteroid;
mod world;
mod score;
mod hud;

use macroquad::color::*;
use macroquad::math::*;

use crate::lighting::Light;
use crate::lighting::LightingManager;
use crate::{save_data::Data, screen::Background};
use crate::scenes::{menus::self, Scene, Transition};

use player::Player;
use bullet::BulletManager;
use asteroid::AsteroidManager;
use score::ScoreManager;
use hud::HUD;

const LIGHT_COLOR: Color = Color::new(1.0, 1.0, 1.0, 0.5);

pub struct GameScene {
    pub background: Background,
    pub lighting_manager: LightingManager,
    pub player: Player,
    pub bullet_manager: BulletManager,
    pub asteroid_manager: AsteroidManager,
    pub score_manager: ScoreManager,
    pub hud: HUD,
    pub save_data: Data
}

impl GameScene {
    pub fn new() -> GameScene {
        let save_data = Data::load().unwrap_or_default();
        let background = Background::new();
        let lighting_manager = LightingManager::new(save_data.settings.lighting);
        let player = Player::new(save_data.settings.volume);
        let bullet_manager = BulletManager::new();
        let asteroid_manager = AsteroidManager::new(save_data.settings.volume,
            save_data.settings.particles);
        let score_manager = ScoreManager::new();
        let hud = HUD::new();
        GameScene {
            background, lighting_manager, player, bullet_manager,
            asteroid_manager, score_manager, hud, save_data
        }
    }

    fn handle_lighting(&mut self) {
        self.lighting_manager.clear();
        let light = Light::global(LIGHT_COLOR);
        self.lighting_manager.create_light(light);
    }
}

impl Scene for GameScene {
    fn update(&mut self, delta: f32) -> Transition {
        self.handle_lighting();
        let is_player_alive = self.player.update(delta, &mut self.bullet_manager,
            &mut self.asteroid_manager, &mut self.lighting_manager);
        if !is_player_alive {
            if self.save_data.highscore < self.score_manager.score {
                self.save_data.highscore = self.score_manager.score
            }
            match self.save_data.save() {
                Ok(_v) => {}
                Err(_e) => println!("Failed to save data")
            }
            return Transition::Add(Box::new(menus::game_over::GameOverScene::new(
                        self.score_manager.score, self.save_data.highscore)))
        }
        self.bullet_manager.update(delta, &mut self.asteroid_manager, &mut self.score_manager,
            &mut self.lighting_manager);
        self.asteroid_manager.update(delta);
        self.score_manager.update(delta);
        if macroquad::input::is_key_pressed(macroquad::input::KeyCode::Escape) {
            return Transition::Add(Box::new(menus::pause::PauseScene::new()))
        }
        Transition::None
    }

    fn draw(&self) {
        self.background.draw();
        self.bullet_manager.draw();
        self.asteroid_manager.draw(&self.lighting_manager);
        self.player.draw(&self.lighting_manager);
        self.hud.draw(&self.score_manager, &self.player);
    }
}
