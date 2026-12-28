mod policy;

#[cfg(desktop)]
mod desktop;
#[cfg(desktop)]
mod desktop_app;
#[cfg(desktop)]
mod downloads;
#[cfg(desktop)]
mod voice;
#[cfg(desktop)]
mod voice_audio;
#[cfg(desktop)]
mod voice_protocol;
#[cfg(desktop)]
mod voice_wake;
#[cfg(desktop)]
mod workspace;

#[cfg(desktop)]
use desktop_app::show_message;

#[cfg(desktop)]
#[derive(Clone)]
struct Environment {
    origin: String,
    channel: String,
    scheme: String,
}

#[cfg(desktop)]
pub use desktop_app::run;

#[cfg(any(mobile, test))]
mod mobile;
#[cfg(mobile)]
pub use mobile::run;
