// karbeat-plugin-types/src/lib.rs

pub mod parameter;

// Re-export so it's easy to use
pub use karbeat_utils::audio::{Db, Linear};
pub use parameter::*;
