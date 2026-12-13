use macroquad::audio::{self, Sound};

pub struct SoundHandle {
    sound: Option<Sound>,
    volume: f32,
    has_started: bool,
}

struct SoundThreadWaker {
    thread: std::thread::Thread
}

impl std::task::Wake for SoundThreadWaker {
    fn wake(self: std::sync::Arc<Self>) {
        self.thread.unpark();
    }
}

impl SoundThreadWaker {
    fn new() -> SoundThreadWaker {
        SoundThreadWaker {
            thread: std::thread::current()
        }
    }
}

impl SoundHandle {
    pub fn new(path: &str, volume: f32) -> SoundHandle
    {
        println!("Loading sound {}", path);
        let mut future = std::pin::pin!(audio::load_sound(path));
        let waker = std::task::Waker::from(std::sync::Arc::new(SoundThreadWaker::new()));
        let mut context = std::task::Context::from_waker(&waker);
        let sound = loop {
            match future.as_mut().poll(&mut context) {
                std::task::Poll::Ready(output) => break output,
                std::task::Poll::Pending => std::thread::park()
            }
        }.ok();
        SoundHandle {
            sound: sound,
            volume: volume,
            has_started: false
        }
    }

    pub fn play(&self) {
        if !self.sound.is_some() {
            return
        }
        let sound = self.sound.as_ref().unwrap();
        let volume = self.volume;
        audio::play_sound(sound, audio::PlaySoundParams { looped: false, volume: volume });
    }

    pub fn start(&mut self) {
        if self.has_started {
            return
        }
        if !self.sound.is_some() {
            return
        }
        let sound = self.sound.as_ref().unwrap();
        let volume = self.volume;
        audio::play_sound(sound, audio::PlaySoundParams { looped: true, volume: volume });
        self.has_started = true;
    }

    pub fn stop(&mut self) {
        if !self.has_started {
            return
        }
        if !self.sound.is_some() {
            return
        }
        let sound = self.sound.as_ref().unwrap();
        audio::stop_sound(sound);
        self.has_started = false;
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume;
        if !self.sound.is_some() {
            return
        }
        let sound = self.sound.as_ref().unwrap();
        let volume = volume;
        audio::set_sound_volume(sound, volume);
    }

    pub fn get_volume(&self) -> f32 {
        self.volume
    }
}

impl Drop for SoundHandle {
    fn drop(&mut self) {
        self.stop()
    }
}
