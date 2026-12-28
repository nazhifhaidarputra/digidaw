use super::*;
use crate::{
    backend::fake::{FakeDevice, FakeSystem},
    source::Samples,
};

const RATE: u32 = 48_000;

/// A mono source whose samples tell their own frame number.
fn counting(frames: u32) -> Box<dyn AudioSource> {
    let samples = (0..frames).map(|frame| frame as f32 / 1.0e6).collect();
    Box::new(Samples::new(samples, RATE, 1).unwrap())
}

fn player(frames: u32) -> (Player, FakeSystem) {
    let system = FakeSystem::new([FakeDevice::new("speakers", RATE, 1)]);
    let player = Player::builder()
        .start_on(system.clone(), counting(frames))
        .unwrap();
    while system.playing().is_none() {
        sleep(Duration::from_millis(1));
    }
    (player, system)
}

/// Runs the device and returns the frame numbers it played, without silence.
fn run(system: &FakeSystem, frames: usize) -> Vec<u32> {
    let mut played = Vec::new();
    for _ in 0..frames.div_ceil(256) {
        played.extend(system.play(256));
        sleep(Duration::from_millis(3));
    }
    played
        .into_iter()
        .map(|sample| (sample * 1.0e6).round() as u32)
        .filter(|frame| *frame > 0)
        .collect()
}

fn is_continuous(frames: &[u32]) -> bool {
    frames.windows(2).all(|pair| pair[1] == pair[0] + 1)
}

#[test]
fn a_source_plays_from_start_to_end_without_a_gap() {
    let (player, system) = player(30_000);
    assert_eq!(player.duration(), Some(Duration::from_millis(625)));
    assert!(run(&system, 8_192).is_empty(), "it waits for `play`");

    player.play();
    let played = run(&system, 40_000);

    // The first block fades in, so its numbers are not what they were.
    let settled = &played[512..];
    assert!(is_continuous(settled));
    assert_eq!(settled.last(), Some(&29_999));
    assert!(player.is_finished());
    assert!(!player.is_playing());
    assert_eq!(player.error(), None);
}

#[test]
fn pausing_stops_and_playing_carries_on_there() {
    let (player, system) = player(200_000);
    player.play();
    run(&system, 10_000);

    player.pause();
    run(&system, 10_000);
    assert!(run(&system, 2_000).is_empty());
    let paused_at = player.position();
    run(&system, 2_000);
    assert_eq!(player.position(), paused_at);

    player.play();
    let resumed = run(&system, 10_000);
    let settled = &resumed[512..];
    assert!(is_continuous(settled));
    let expected = player.frame_at(paused_at) as u32 + 512;
    assert!(
        settled[0].abs_diff(expected) < 1_024,
        "{} {expected}",
        settled[0]
    );
}

#[test]
fn seeking_is_shown_at_once_and_plays_from_there() {
    let (player, system) = player(200_000);
    player.play();
    run(&system, 10_000);

    player.seek(Duration::from_millis(3_000));
    assert_eq!(player.position(), Duration::from_millis(3_000));
    run(&system, 10_000);
    let played = run(&system, 4_096);

    assert!(is_continuous(&played));
    assert!((144_000..165_000).contains(&played[0]), "{}", played[0]);
    let position = player.position().as_millis();
    assert!((3_000..3_600).contains(&position), "{position} ms");
}

#[test]
fn a_repeated_part_has_no_gap() {
    let (player, system) = player(200_000);
    let part = Duration::from_millis(100)..Duration::from_millis(200);
    player.set_loop(Some(part.clone())).unwrap();
    player.play();
    run(&system, 24_000);
    let played = run(&system, 24_000);

    assert!(played.iter().all(|frame| (4_800..9_600).contains(frame)));
    let jumps: Vec<_> = played
        .windows(2)
        .filter(|pair| pair[1] != pair[0] + 1)
        .collect();
    assert!(jumps.len() >= 4);
    assert!(jumps.iter().all(|jump| **jump == [9_599, 4_800]));
    assert!(part.contains(&player.position()), "{:?}", player.position());
    assert_eq!(system.play(0).len(), 0);
}

#[test]
fn changing_the_repeated_part_while_playing_is_not_heard() {
    let (player, system) = player(200_000);
    player.play();
    run(&system, 10_000);

    // Far behind what was read ahead.
    player.repeat(true);
    let played = run(&system, 4_096);
    player
        .set_loop(Some(Duration::ZERO..Duration::from_millis(700)))
        .unwrap();
    let after = run(&system, 30_000);

    assert!(is_continuous(&played));
    let jumps: Vec<_> = after
        .windows(2)
        .filter(|pair| pair[1] != pair[0] + 1)
        .collect();
    // Frame 0 is silent, so the numbers go on with 1.
    assert_eq!(jumps, [[33_599, 1]]);
}

#[test]
fn the_end_starts_over_when_asked_to() {
    let (player, system) = player(20_000);
    player.repeat(true);
    player.play();
    run(&system, 30_000);
    assert!(!player.is_finished());

    player.repeat(false);
    // Not even what was read ahead repeats any more.
    run(&system, 32_000);
    assert!(player.is_finished());

    player.play();
    assert!(
        !run(&system, 10_000).is_empty(),
        "it plays again from the start"
    );
}

#[test]
fn the_volume_applies_to_what_plays() {
    let (player, system) = player(200_000);
    player.set_gain(Linear::new(0.5));
    player.set_gain(Linear::new(f32::NAN));
    assert_eq!(player.gain(), Linear::new(0.5));
    player.play();
    run(&system, 20_000);

    let played = run(&system, 2_048);
    let steps = played.last().unwrap() - played.first().unwrap();
    assert!(steps.abs_diff(1_024) < 4, "half as fast: {steps}");
}

#[test]
fn an_empty_part_cannot_repeat() {
    let (player, _system) = player(1_000);
    let moment = Duration::from_millis(5);

    assert!(player.set_loop(Some(moment..moment)).is_err());
}
