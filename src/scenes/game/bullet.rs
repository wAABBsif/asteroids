use std::f32::consts::PI;

use macroquad::{math::*, *};

use crate::{core::{collections::SwapArray, lighting::*}, screen};
use crate::scenes::game::{asteroid::AsteroidManager, score::ScoreManager};
use crate::scenes::game::world::{self, EdgeBehavior};

const RADIUS: f32 = 0.05;
const LENGTH: f32 = 0.5;
const FADE_START_TIME: f32 = 1.6;
const COLOR: color::Color = color::BLUE;
const LIGHT_RADIUS: f32 = 0.5;
const LIGHT_INTENSITY: f32 = 1.0;

const SPEED: f32 = 12.0;
const LIFETIME: f32 = 2.0;

const MAX_COUNT: usize = 30;

pub struct BulletManager {
    bullets: SwapArray<Bullet, MAX_COUNT>,
}

impl BulletManager {
    pub fn new() -> BulletManager {
        BulletManager {
            bullets: SwapArray::default()
        }
    }

    pub fn create_bullet(&mut self, position: Vec2, angle: f32) {
        if self.bullets.is_full() {
            return;
        }
        self.bullets.add(Bullet::new(position, angle));
    }

    pub fn update(&mut self, delta: f32, asteroid_manager: &mut AsteroidManager,
        score_manager: &mut ScoreManager, lighting_manager: &mut LightingManager)
    {
        for b in &mut self.bullets {
            b.update(delta, asteroid_manager, score_manager, lighting_manager);
        }

        self.bullets.retain(|&b| b.time_left > 0.0);
    }

    pub fn draw(&self) {
        for b in &self.bullets {
            b.draw();
        }
    }
}

#[derive(Copy, Clone, Default)]
pub struct Bullet {
    pub position: Vec2,
    pub angle: f32,
    pub time_left: f32,
}

impl Bullet {
    pub fn new(position: Vec2, angle: f32) -> Bullet {
        Bullet {
            position: position,
            angle: angle,
            time_left: LIFETIME,
        }
    }

    pub fn update(&mut self, delta: f32, asteroid_manager: &mut AsteroidManager,
        score_manager: &mut ScoreManager, lighting_manager: &mut LightingManager)
    {
        self.position += Vec2::from_angle(self.angle) * SPEED * delta;
        world::handle_edge_behavior(self, self.position, LENGTH);
        self.handle_collision(asteroid_manager, score_manager);
        self.handle_lighting(lighting_manager);

        self.time_left -= delta; 
    }

    fn handle_collision(&mut self, asteroid_manager: &mut AsteroidManager,
        score_manager: &mut ScoreManager)
    {
        let colliding = asteroid_manager.get_asteroid_at_point(self.position);
        if colliding.is_some() {
            let colliding = colliding.unwrap();
            asteroid_manager.destroy_asteroid(colliding, score_manager);
            self.time_left = -1.0;
        }
    }

    fn handle_lighting(&mut self, lighting_manager: &mut LightingManager) {
        let light = Light::point(self.position, LIGHT_RADIUS, COLOR.with_alpha(LIGHT_INTENSITY));
        lighting_manager.create_light(light);
    }

    pub fn draw(&self) {
        let alpha = clamp(self.time_left / (LIFETIME - FADE_START_TIME), 0.0, 1.0);
        let color = COLOR.with_alpha(alpha);

        let point = screen::world_to_screen_offset(self.position);
        let vertices = [
            screen::world_to_screen_offset(self.position + self.right_direction() * RADIUS),
            screen::world_to_screen_offset(self.position - self.right_direction() * RADIUS),
            screen::world_to_screen_offset(self.position - self.up_direction() * LENGTH)
        ];

        shapes::draw_triangle(vertices[0], vertices[1], vertices[2], color);
        shapes::draw_circle(point.x, point.y, RADIUS * screen::pixels_per_unit(), color);
    }

    pub fn right_direction(&self) -> Vec2 {
        Vec2::from_angle(self.angle + PI * 0.5)
    }

    pub fn up_direction(&self) -> Vec2 {
        Vec2::from_angle(self.angle)
    }
}

impl EdgeBehavior for Bullet {
    fn on_hit_screen_edge(&mut self, axis: world::Axis) {
        world::screen_wrap(axis, &mut self.position, RADIUS);
    }
}
