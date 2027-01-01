pub mod persistence;
pub mod settings;

pub use persistence::{get_config_file_path, load_settings, save_settings};
pub use settings::{AppSettings, CollisionStrategy};
