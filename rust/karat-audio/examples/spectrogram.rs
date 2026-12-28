//! Plays a file and draws its mel spectrogram in the terminal, in time with the sound:
//! `cargo run --example spectrogram -- song.flac`

use std::{env::args, error::Error, thread::sleep, time::Duration};

use karat_audio::{
    Db, Player, VisualMessage, VisualsConfig,
    analysis::{MelConfig, MelFrame},
};

const FLOOR: Db<f32> = Db::new(-72.0);
const SHADES: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];

fn main() -> Result<(), Box<dyn Error>> {
    let path = args().nth(1).ok_or("which file should be played?")?;
    let mut player = Player::builder()
        .visuals(VisualsConfig {
            waveform: None,
            mel: Some(MelConfig {
                hop_frames: 2_048,
                ..MelConfig::default()
            }),
            ..VisualsConfig::default()
        })
        .open(path)?;
    let mut visuals = player.take_visuals().ok_or("no visuals")?;
    player.play();

    while player.is_playing() {
        while let Some(message) = visuals.heard() {
            if let VisualMessage::Mel(column) = message {
                println!("{}", draw(&column));
            }
        }
        sleep(Duration::from_millis(10));
    }

    Ok(())
}

/// One character per band, from low to high.
#[allow(
    clippy::as_conversions,
    reason = "the few shades are exact in both types"
)]
fn draw(column: &MelFrame) -> String {
    column
        .db(FLOOR)
        .map(|level| {
            let share = 1.0 - level.get() / FLOOR.get();
            let steps = (SHADES.len() - 1) as f32;
            let index = (share * steps).round().clamp(0.0, steps) as usize;
            SHADES[index]
        })
        .collect()
}
