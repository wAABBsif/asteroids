pub mod game_over;
pub mod main_menu;
pub mod pause;
pub mod settings;

use std::any::Any;

use macroquad::{color, input::{self, KeyCode}, math::*, shapes, text};

use crate::{screen, scenes};

const BORDER: f32 = 0.25;

pub struct Menu<const N: usize> {
    selected_index: usize,
    pub items: [Box<dyn MenuItem>; N]
}

impl<const N: usize> Menu<N> {
    pub fn new(items: [Box<dyn MenuItem>; N]) -> Menu<N> {
        Menu {
            selected_index: 0,
            items: items
        }
    }

    pub fn update(&mut self) -> scenes::Transition {
        if input::is_key_pressed(KeyCode::W) || input::is_key_pressed(KeyCode::Up) {
            if self.selected_index == 0 {
                self.selected_index = self.items.len();
            }
            self.selected_index -= 1;
        } else if input::is_key_pressed(KeyCode::S) || input::is_key_pressed(KeyCode::Down) {
            self.selected_index += 1;
            self.selected_index %= self.items.len();
        }
        let action =
            if input::is_key_pressed(KeyCode::Space) || input::is_key_pressed(KeyCode::Enter) {
                Some(Action::Press)
            }
            else if input::is_key_pressed(KeyCode::Left) || input::is_key_pressed(KeyCode::A) {
                Some(Action::Left)
            }
            else if input::is_key_pressed(KeyCode::Right) || input::is_key_pressed(KeyCode::D) {
                Some(Action::Right)
            } else {
                None
            };
        if action.is_some() {
            return self.items[self.selected_index].on_action(action.unwrap());
        }
        scenes::Transition::None
    }

    pub fn draw(&self, properties: &DrawProperties) {
        let mut height = self.items.len() as f32 * properties.item_gap * -0.5;
        for i in 0..self.items.len() {
            self.items[i].draw(i == self.selected_index, properties, height);
            height += properties.item_gap;
        }
    }
}

pub enum Action {
    Press,
    Left,
    Right
}

pub struct DrawProperties {
    pub unselected_color: color::Color,
    pub selected_color: color::Color,
    pub accent_color: color::Color,
    pub position_offset: Vec2,
    pub item_gap: f32,
    pub font_size: f32,
}

pub trait MenuItem {
    fn on_action(&mut self, action: Action) -> scenes::Transition;
    fn draw(&self, is_selected: bool, properties: &DrawProperties, height: f32);
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

pub struct Button {
    pub text: &'static str,
    pub size: Vec2,
    pub press_action: fn() -> scenes::Transition
}

impl MenuItem for Button {
    fn on_action(&mut self, action: Action) -> scenes::Transition {
        if matches!(action, Action::Press) {
            return (self.press_action)()
        }
        scenes::Transition::None
    }

    fn draw(&self, is_selected: bool, properties: &DrawProperties, height: f32) {
        let position = vec2(self.size.x * -0.5, height + self.size.y * 0.5);
        let position = screen::world_to_screen_offset(position + properties.position_offset);
        let size = screen::world_to_screen(self.size);
        let color = if is_selected {
            properties.selected_color
        } else {
            properties.unselected_color
        };
        shapes::draw_rectangle(position.x, position.y, size.x, size.y, color);

        let font_size = properties.font_size * screen::pixels_per_unit();
        let dimensions = text::measure_text(self.text, None, font_size as u16, 1.0);
        let dimensions = vec2(-dimensions.width, dimensions.height);
        let position = position + size * 0.5 + dimensions * 0.5;
        text::draw_text(self.text, position.x, position.y, font_size, properties.accent_color);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

pub struct Checkbox {
    pub text: &'static str,
    pub size: f32,
    pub left: f32,
    pub text_offset: f32,
    pub is_enabled: bool
}

impl MenuItem for Checkbox {
    fn on_action(&mut self, action: Action) -> scenes::Transition {
        if matches!(action, Action::Press) {
            self.is_enabled = !self.is_enabled;
        }
        scenes::Transition::None
    }

    fn draw(&self, is_selected: bool, properties: &DrawProperties, height: f32) {
        let position = vec2(self.left, height + self.size * 0.5);
        let position = screen::world_to_screen_offset(position + properties.position_offset);
        let size = screen::pixels_per_unit() * self.size;
        let color = if is_selected {
            properties.selected_color
        } else {
            properties.unselected_color
        };
        shapes::draw_rectangle(position.x, position.y, size, size, color);

        if self.is_enabled {
            let border = screen::pixels_per_unit() * BORDER;
            let position = position + border / 2.0;
            let size = size - border;
            shapes::draw_rectangle(position.x, position.y, size, size, properties.accent_color);
        }

        let font_size = properties.font_size * screen::pixels_per_unit();
        let dimensions = text::measure_text(self.text, None, font_size as u16, 1.0);
        let position = position + vec2(
            self.text_offset * screen::pixels_per_unit(), size * 0.5 + dimensions.height * 0.5);
        text::draw_text(self.text, position.x, position.y, font_size, properties.unselected_color);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

pub struct Slider {
    pub text: &'static str,
    pub size: Vec2,
    pub left: f32,
    pub text_offset: f32,
    pub value: f32,
    pub step: f32,
}

impl MenuItem for Slider {
    fn on_action(&mut self, action: Action) -> scenes::Transition {
        if matches!(action, Action::Right) {
            self.value = (self.value + self.step).min(1.0);
        }
        if matches!(action, Action::Left) {
            self.value = (self.value - self.step).max(0.0);
        }
        scenes::Transition::None
    }

    fn draw(&self, is_selected: bool, properties: &DrawProperties, height: f32) {
        let position = vec2(self.left, height + self.size.y * 0.5);
        let position = screen::world_to_screen_offset(position + properties.position_offset);
        let size = screen::world_to_screen(self.size);
        let color = if is_selected {
            properties.selected_color
        } else {
            properties.unselected_color
        };
        shapes::draw_rectangle(position.x, position.y, size.x, size.y, color);
        let border = screen::pixels_per_unit() * BORDER;
        let filled_size = size - border;
        let filled_position = position + (size - filled_size) / 2.0;
        shapes::draw_rectangle(filled_position.x, filled_position.y,
            filled_size.x * self.value, filled_size.y, properties.accent_color);

        let font_size = properties.font_size * screen::pixels_per_unit();
        let dimensions = text::measure_text(self.text, None, font_size as u16, 1.0);
        let position = position + vec2(
            self.text_offset * screen::pixels_per_unit(), size.y * 0.5 + dimensions.height * 0.5);
        text::draw_text(self.text, position.x, position.y, font_size, properties.unselected_color);
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
