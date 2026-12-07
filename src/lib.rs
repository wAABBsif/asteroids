pub mod collections;
pub mod sounds;
pub mod menus;
pub mod screen;
pub mod scenes;
pub mod main_menu;
pub mod settings;
pub mod game;
pub mod pause;
pub mod game_over;
pub mod save_data;

fn move_toward<T>(curr: T, dest: T, delta: T) -> T
    where T: Copy + PartialOrd + std::ops::Add<Output = T> + std::ops::Sub<Output = T>
{
    if curr < dest {
        if curr + delta > dest {
            dest
        } else {
            curr + delta
        }
    } else {
        if curr - delta < dest {
            dest
        } else {
            curr - delta
        }
    }
}
