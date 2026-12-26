use macroquad::prelude::*;

fn window_conf() -> Conf {
    Conf {
        window_title: String::from("Asteroids"),
        platform: miniquad::conf::Platform {
            swap_interval: Some(1),
            ..Default::default()
        },
        sample_count: 4,
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
pub async fn main() -> Result<(), Box<dyn std::error::Error>> {
    asteroids::core::scenes::SceneManager::run().await?;
    Ok(())
}
