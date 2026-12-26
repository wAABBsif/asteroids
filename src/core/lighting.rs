use macroquad::{color::{BLACK, Color, WHITE}, math::Vec2};
use crate::core::collections::SwapArray;

const MAX_COUNT: usize = 64;

pub struct LightingManager {
    enabled: bool,
    lights: SwapArray<Light, MAX_COUNT>
}

impl LightingManager {
    pub fn new(enabled: bool) -> LightingManager {
        LightingManager {
            enabled: enabled,
            lights: SwapArray::default()
        }
    }

    pub fn create_light(&mut self, light: Light) {
        if !self.enabled {
            return
        }
        self.lights.add(light);
    }

    pub fn clear(&mut self) {
        if !self.enabled {
            return
        }
        self.lights.clear();
    }

    pub fn get_lighting_color(&self, color: Color, point: Vec2, normal: Option<Vec2>) -> Color {
        if !self.enabled {
            return color
        }
        let mut lighting_color = BLACK;
        for light in &self.lights {
            let intensity = match light {
                Light::Point { position, radius, color } => {
                    let dist_ratio = position.distance(point) / radius;
                    let offset = *position - point;
                    let normal = normal.unwrap_or(offset).normalize();
                    let cos = (normal.dot((*position - point).normalize())).max(1.0);
                    cos * color.a / dist_ratio.powi(2).max(1.0)
                },
                Light::Global { color } => color.a
            };
            let color = match light {
                Light::Point { position: _, radius: _, color } => color,
                Light::Global { color } => color
            };
            lighting_color.r += color.r * intensity;
            lighting_color.g += color.g * intensity;
            lighting_color.b += color.b * intensity;
        }
        Color {
            r: color.r * lighting_color.r.min(1.0),
            g: color.g * lighting_color.g.min(1.0),
            b: color.b * lighting_color.b.min(1.0),
            a: color.a
        }
    }
}

#[derive(Clone, Copy)]
pub enum Light {
    Point { position: Vec2, radius: f32, color: Color },
    Global { color: Color }
}

impl Light {
    pub fn point(position: Vec2, radius: f32, color: Color) -> Light {
        Light::Point {
            position: position,
            radius: radius,
            color: color
        }
    }

    pub fn global(color: Color) -> Light {
        Light::Global {
            color: color
        }
    }
}

impl Default for Light {
    fn default() -> Light {
        Light::Global {
            color: WHITE
        }
    }
}
