pub mod game;
pub mod menus;

pub struct SceneManager {
    scenes: Vec<Box<dyn Scene>>
}

impl SceneManager {
    pub async fn run() -> Result<(), Box<dyn std::error::Error>> {
        let mut state = SceneManager::initialize()?;
        let mut is_quit_requested = false;
        while !macroquad::input::is_quit_requested() && !is_quit_requested {
            is_quit_requested = SceneManager::update(&mut state, macroquad::time::get_frame_time())?;
            SceneManager::draw(&mut state).await?;
        }
        SceneManager::terminate(&mut state)?;

        Ok(())
    }

    fn initialize() -> Result<SceneManager, Box<dyn std::error::Error>> {
        println!("Initializing Asteroids");

        //handle program termination manually
        println!("Disabling macroquad auto-termination");
        macroquad::input::prevent_quit();

        println!("Seeding RNG");
        let now = std::time::SystemTime::now();
        let time = now.duration_since(std::time::UNIX_EPOCH)?;
        let time = time.as_secs();
        macroquad::rand::srand(time);

        println!("Initializing game scene");
        let scenes: Vec<Box<dyn Scene>> = vec![Box::new(menus::main_menu::MainMenuScene::new())];

        Ok(SceneManager {
            scenes: scenes,
        })
    }

    fn update(state: &mut SceneManager, delta: f32) -> Result<bool, Box<dyn std::error::Error>>
    {
        let scene = state.scenes.last_mut();
        if scene.is_none() {
            return Ok(false)
        }
        let scene = scene.unwrap();
        match scene.update(delta) {
            Transition::None => {},
            Transition::Remove => {
                state.scenes.pop();
            },
            Transition::Add(s) => {
                state.scenes.push(s);
            },
            Transition::Clear(s) => {
                state.scenes = vec![s];
            },
            Transition::Exit => {
                return Ok(true)
            }
        };
        Ok(false)
    }

    async fn draw(state: &SceneManager) -> Result<(), Box<dyn std::error::Error>> {
        macroquad::window::clear_background(macroquad::color::BLACK);
        for scene in &state.scenes {
            scene.draw();
        }
        macroquad::window::next_frame().await;
        Ok(())
    }

    fn terminate(mut _state: &mut SceneManager) -> Result<(), Box<dyn std::error::Error>> {
        println!("Terminated game");

        Ok(())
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
