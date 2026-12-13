use std::{pin::pin, sync::Arc, task::{Context, Poll, Wake, Waker}, thread::Thread};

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

pub fn move_toward<T>(curr: T, dest: T, delta: T) -> T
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

pub fn run_async<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let waker = Waker::from(std::sync::Arc::new(AsyncWaker(std::thread::current())));
    let mut context = Context::from_waker(&waker);
    loop {
        match future.as_mut().poll(&mut context) {
            Poll::Ready(output) => return output,
            Poll::Pending => std::thread::park(),
        }
    }
}

struct AsyncWaker(Thread);

impl Wake for AsyncWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}
