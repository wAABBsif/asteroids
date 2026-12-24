use macroquad::{math::*, *};

use crate::{collections::CircleArray, lighting::*, move_toward, screen, sounds::SoundHandle};
use crate::scenes::game::{asteroid::AsteroidManager, bullet::BulletManager};
use crate::scenes::game::world::{self, EdgeBehavior};

const WIDTH: f32 = 0.2;
const HEIGHT: f32 = 0.3;
pub const COLOR: color::Color = color::Color::new(0.9, 0.9, 0.9, 1.0);
const LIGHT_RADIUS: f32 = 1.0;
const LIGHT_INTENSITY: f32 = 0.4;

const TRAIL_LENGTH: usize = 256;
const TRAIL_INTERVAL: f32 = 0.005;
const TRAIL_MAX_RADIUS: f32 = 0.075;
const TRAIL_RADIUS_EXP: f32 = 0.5;
const TRAIL_COLOR: color::Color = color::ORANGE;
const TRAIL_ALPHA_EXP: f32 = 4.0;
const TRAIL_LIGHT_RADIUS: f32 = 0.3;
const TRAIL_LIGHT_INTENSITY: f32 = 1.0;
const TRAIL_LIGHT_INTERVAL: usize = 16;

const ACCELERATION: f32 = 8.0;
const TURN_SPEED: f32 = 6.0;
const DRAG: f32 = 0.8;

const INITIAL_LIVES: u16 = 2;
const RESPAWN_TIME: f32 = 2.0;
const DEATH_GRAVITY: f32 = 16.0;
const DEATH_ANGULAR_VELOCITY: f32 = 8.0;
const INVINCIBILITY_TIME: f32 = 1.0;
const INVINCIBILITY_DISAPPEAR_TIME: f32 = 0.2;
const INVINCIBILITY_SCALE_TIME_SCALE: f32 = 2.5;

const THRUST_VOLUME: f32 = 0.2;
const THRUST_FADE_IN_SPEED: f32 = 5.0;
const THRUST_FADE_OUT_SPEED: f32 = 2.0;
const SHOOT_VOLUME: f32 = 1.0;

pub struct Player {
    pub is_active: bool,
    pub lives: u16,
    pub position: Vec2,
    pub velocity: Vec2,
    pub angle: f32,
    pub angular_velocity: f32,
    pub volume: f32,
    scale: f32,
    is_visible: bool,
    is_accelerating: bool,
    timer: f32,
    trail: Trail,
    thrust_sound: SoundHandle,
    shoot_sound: SoundHandle,
}

impl Player {
    pub fn new(volume: f32) -> Player {
        Player {
            is_active: true,
            lives: INITIAL_LIVES,
            position: Vec2::ZERO,
            velocity: Vec2::ZERO,
            angle:  -std::f32::consts::PI / 2.0,
            angular_velocity: 0.0,
            volume: volume,
            scale: 0.0,
            is_visible: true,
            is_accelerating: false,
            timer: 0.0,
            trail: Trail {
                pts: CircleArray::new([Vec2::NAN; TRAIL_LENGTH]),
                timer: 0.0,
            },
            thrust_sound: SoundHandle::new("thrust.wav", 0.0),
            shoot_sound: SoundHandle::new("shoot.wav", SHOOT_VOLUME * volume)
        }
    }

    pub fn kill(&mut self) {
        self.timer = RESPAWN_TIME;
        self.is_active = false;
    }

    pub fn respawn(&mut self) {
        let lives = self.lives - 1;
        *self = Player::new(self.volume);
        self.timer = INVINCIBILITY_TIME;
        self.lives = lives;
    }

    pub fn update(&mut self, delta: f32, bullet_manager: &mut BulletManager,
        asteroid_manager: &mut AsteroidManager, lighting_manager: &mut LightingManager) -> bool
    {
        let result = if self.is_active {
            self.handle_active(delta, bullet_manager, asteroid_manager, lighting_manager)
        } else {
            self.handle_inactive(delta)
        };
        self.trail.update(delta, self.position - self.up_direction() * HEIGHT * self.scale,
            self.velocity, self.is_accelerating, lighting_manager);
        result
    }

    fn handle_active(&mut self, delta: f32, bullet_manager: &mut BulletManager,
        asteroid_manager: &mut AsteroidManager, lighting_manager: &mut LightingManager) -> bool
    {
        self.handle_rotation();
        self.handle_movement(delta);
        self.update_transform(delta);
        self.handle_shooting(bullet_manager);
        self.handle_collision(asteroid_manager);
        self.handle_respawning(delta); 
        self.handle_thrust_sound(delta);
        self.handle_lighting(lighting_manager);
        true
    }

    fn handle_inactive(&mut self, delta: f32) -> bool
    {
        self.timer -= delta;
        if self.timer <= 0.0 {
            if self.lives <= 0 {
                return false;
            }
            self.respawn();
        }
        self.angular_velocity = DEATH_ANGULAR_VELOCITY;
        self.velocity.y += DEATH_GRAVITY * delta;
        self.update_transform(delta);
        self.is_accelerating = false;
        let delta = THRUST_FADE_OUT_SPEED * delta;
        self.thrust_sound.set_volume(move_toward(self.thrust_sound.get_volume(), 0.0, delta));
        true
    }

    fn handle_rotation(&mut self) {
        self.angular_velocity = 0.0;
        if input::is_key_down(input::KeyCode::D) || input::is_key_down(input::KeyCode::Right) {
            self.angular_velocity += TURN_SPEED;
        }
        if input::is_key_down(input::KeyCode::A) || input::is_key_down(input::KeyCode::Left) {
            self.angular_velocity -= TURN_SPEED;
        }
    }

    fn handle_movement(&mut self, delta: f32) {
        if input::is_key_down(input::KeyCode::W) || input::is_key_down(input::KeyCode::Up) {
            self.is_accelerating = true;
            self.velocity += self.up_direction() * ACCELERATION * delta;
        } else {
            self.is_accelerating = false;
        }
        self.velocity *= (1.0 - DRAG).powf(delta);
    }

    fn update_transform(&mut self, delta: f32) {
        self.position += self.velocity * delta;
        self.angle += self.angular_velocity * delta;
        if self.is_active {
            world::handle_edge_behavior(self, self.position, HEIGHT.max(WIDTH));
        }
    }

    fn handle_shooting(&self, bullet_manager: &mut BulletManager) {
        if input::is_key_pressed(input::KeyCode::Space)
            || input::is_mouse_button_pressed(input::MouseButton::Left)
        {
            let fire_point = self.position + self.up_direction() * HEIGHT;
            self.shoot_sound.play();
            bullet_manager.create_bullet(fire_point, self.angle);
        }
    }

    fn handle_collision(&mut self, asteroid_manager: &mut AsteroidManager) {
        let colliding = asteroid_manager.get_asteroid_at_point(self.position);
        if colliding.is_some() && self.timer <= 0.0 {
            self.kill();
        }
    }

    fn handle_respawning(&mut self, delta: f32) {
        self.timer -= delta;
        if self.timer >= 0.0 && self.is_active {
            self.is_visible =
                self.timer % INVINCIBILITY_DISAPPEAR_TIME * 2.0 < INVINCIBILITY_DISAPPEAR_TIME;
            self.scale = clamp(INVINCIBILITY_SCALE_TIME_SCALE * 
                (1.0 - self.timer / INVINCIBILITY_TIME), 0.0, 1.0);
        } else {
            self.scale = 1.0;
            self.is_visible = true;
        }
    }

    fn handle_thrust_sound(&mut self, delta: f32) {
        self.thrust_sound.start();
        if self.is_accelerating {
            let delta = THRUST_FADE_IN_SPEED * delta;
            self.thrust_sound.set_volume(move_toward(self.thrust_sound.get_volume(),
                THRUST_VOLUME * self.volume, delta));
        } else {
            let delta = THRUST_FADE_OUT_SPEED * delta;
            self.thrust_sound.set_volume(move_toward(self.thrust_sound.get_volume(), 0.0, delta));
        }
    }

    fn handle_lighting(&self, lighting_manager: &mut LightingManager) {
        let light = Light::point(self.position, LIGHT_RADIUS, COLOR.with_alpha(LIGHT_INTENSITY));
        lighting_manager.create_light(light);
    }

    pub fn draw(&self, lighting_manager: &LightingManager) {
        self.trail.draw();
        if !self.is_visible {
            return;
        }
        let color = lighting_manager.get_lighting_color(COLOR, self.position, None);
        Player::draw_player(self.position, self.angle, self.scale, true, color);
    }

    pub fn draw_player(position: Vec2, angle: f32, scale: f32, offset: bool, color: color::Color) {
        let right = vec2(0.0, -1.0).rotate(Vec2::from_angle(angle));
        let up = vec2(1.0, 0.0).rotate(Vec2::from_angle(angle));
        let height = HEIGHT * scale;
        let width = WIDTH * scale;
        let points = [
            position + up * height,
            position - up * height + right * width,
            position - up * height - right * width,
        ];

        if offset {
            shapes::draw_triangle(
                screen::world_to_screen_offset(points[0]),
                screen::world_to_screen_offset(points[1]),
                screen::world_to_screen_offset(points[2]),
                color
            );
        } else {
            shapes::draw_triangle(
                screen::world_to_screen(points[0]),
                screen::world_to_screen(points[1]),
                screen::world_to_screen(points[2]),
                color
            );
        }
    }

    fn up_direction(&self) -> Vec2 {
        vec2(1.0, 0.0).rotate(Vec2::from_angle(self.angle))
    }
}

impl EdgeBehavior for Player {
    fn on_hit_screen_edge(&mut self, axis: world::Axis) {
        world::screen_wrap(axis, &mut self.position, HEIGHT.max(WIDTH));
    }
}

struct Trail {
    pts: CircleArray<Vec2, TRAIL_LENGTH>,
    timer: f32
}

impl Trail {
    fn update(&mut self, delta: f32, position: Vec2, velocity: Vec2, is_accelerating: bool,
        lighting_manager: &mut LightingManager)
    {
        self.timer -= delta;
        while self.timer <= 0.0 {
            self.pts.add(if is_accelerating {
                position + velocity * self.timer
            } else {
                Vec2::NAN
            });
            self.timer += TRAIL_INTERVAL;
        }
        for (i, pt) in (&self.pts).into_iter().enumerate() {
            if pt.is_nan() {
                continue
            }
            if i % TRAIL_LIGHT_INTERVAL == 0 {
                let point_frac = (i) as f32 / TRAIL_LENGTH as f32;
                let color = TRAIL_COLOR.with_alpha(TRAIL_LIGHT_INTENSITY * point_frac);
                let light = Light::point(*pt, TRAIL_LIGHT_RADIUS, color);
                lighting_manager.create_light(light);
            }
        }
    }

    fn draw(&self) {
        for (i, pt) in (&self.pts).into_iter().enumerate() {
            let point = screen::world_to_screen_offset(*pt);
            let point_frac = (i) as f32 / TRAIL_LENGTH as f32;
            let color = TRAIL_COLOR.with_alpha(point_frac.powf(TRAIL_ALPHA_EXP));
            let radius = TRAIL_MAX_RADIUS * point_frac.powf(TRAIL_RADIUS_EXP)
                * screen::pixels_per_unit();
            shapes::draw_circle(point.x, point.y, radius, color);
        }
    }
}
