pub mod game;
pub mod menus;

pub struct SceneManager {
    scenes: Vec<Box<dyn Scene>>
}

impl SceneManager {
    pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
        let mut state = SceneManager::new()?;
        let mut is_quit_requested = false;
        while !macroquad::input::is_quit_requested() && !is_quit_requested {
            let delta = macroquad::time::get_frame_time();
            state.update(delta, &mut is_quit_requested)?;
            state.draw()?;
            macroquad::window::next_frame().await;
        }

        Ok(())
    }

    fn new() -> Result<SceneManager, Box<dyn std::error::Error>> {
        println!("Initializing Asteroids");

        println!("Disabling macroquad auto-termination");
        macroquad::input::prevent_quit();

        println!("Seeding RNG");
        let now = std::time::SystemTime::now();
        let time = now.duration_since(std::time::UNIX_EPOCH)?;
        let time = time.as_secs();
        macroquad::rand::srand(time);

        println!("Initializing starting scene");
        let scenes: Vec<Box<dyn Scene>> = vec![Box::new(menus::main_menu::MainMenuScene::new())];

        Ok(SceneManager {
            scenes: scenes,
        })
    }

    fn update(&mut self, delta: f32, is_quit_requested: &mut bool) -> Result<(), Box<dyn std::error::Error>> {
        let scene = self.scenes.last_mut();
        if scene.is_none() {
            return Ok(())
        }
        let scene = scene.unwrap();
        match scene.update(delta) {
            Transition::None => {},
            Transition::Remove => {
                self.scenes.pop();
            },
            Transition::Add(s) => {
                self.scenes.push(s);
            },
            Transition::Clear(s) => {
                self.scenes = vec![s];
            },
            Transition::Exit => {
                *is_quit_requested = true;
                return Ok(())
            }
        };
        Ok(())
    }

    fn draw(&self) -> Result<(), Box<dyn std::error::Error>> {
        macroquad::window::clear_background(macroquad::color::BLACK);
        for scene in &self.scenes {
            scene.draw();
        }
        Ok(())
    }

}

impl Drop for SceneManager {
    fn drop(&mut self) {
        println!("Terminated scene manager");
    }
}

pub enum Transition {
    None,
    Remove,
    Add(Box<dyn Scene>),
    Clear(Box<dyn Scene>),
    Exit
}

pub trait Scene {
    fn update(&mut self, delta: f32) -> Transition;
    fn draw(&self);
}
