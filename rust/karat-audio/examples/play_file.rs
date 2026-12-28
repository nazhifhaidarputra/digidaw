//! Plays a file: `cargo run --example play_file -- song.mp3 [HOST]`

use std::{
    env::args,
    error::Error,
    io::{Write, stdout},
    thread::sleep,
    time::Duration,
};

use karat_audio::{DeviceChoice, Player};

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = args().skip(1);
    let path = arguments.next().ok_or("which file should be played?")?;

    let mut builder = Player::builder();
    if let Some(host) = arguments.next() {
        builder = builder
            .output(DeviceChoice::on_host(host))
            .output(DeviceChoice::system_default());
    }
    let player = builder
        .on_state(|info| {
            let device = info.output.as_ref().map(|device| &device.name);
            println!("\n{:?} on {device:?}", info.state);
        })
        .open(path)?;
    player.play();

    while player.is_playing() {
        let length = player.duration().unwrap_or_default().as_secs_f64();
        print!(
            "\r{:7.1} s of {length:.1} s",
            player.position().as_secs_f64()
        );
        stdout().flush()?;
        sleep(Duration::from_millis(100));
    }
    println!();

    match player.error() {
        Some(error) => Err(error.into()),
        None => Ok(()),
    }
}
