use std::f32::consts::TAU;

use super::*;

const RATE: u32 = 48_000;

fn time(frame: u64, channels: usize) -> BlockTime {
    BlockTime {
        frame,
        sample_rate: RATE,
        channels,
        prefill: false,
    }
}

/// Sends mono audio through a worker in blocks of 256 and returns every message.
fn analyze(config: VisualsConfig, samples: &[f32]) -> Vec<VisualMessage> {
    let (mut tap, mut visuals) = Visuals::new(config).unwrap();
    for (index, block) in samples.chunks(256).enumerate() {
        tap.write(block, time(index as u64 * 256, 1));
    }
    // The worker finishes what is queued before it notices that the tap is gone.
    drop(tap);

    let mut messages = Vec::new();
    while let Some(message) = visuals.next_within(Duration::from_millis(500)) {
        messages.push(message);
    }
    messages
}

fn sine(hertz: f32, amplitude: f32, frames: usize) -> Vec<f32> {
    (0..frames)
        .map(|frame| (frame as f32 * hertz / RATE as f32 * TAU).sin() * amplitude)
        .collect()
}

fn mel_only(mel: MelConfig) -> VisualsConfig {
    VisualsConfig {
        waveform: None,
        mel: Some(mel),
        ..VisualsConfig::default()
    }
}

#[test]
fn waveform_chunks_hold_the_extents_of_their_frames() {
    let mut samples = vec![0.0; 1_024];
    samples[10] = 0.5;
    samples[511] = -0.75;
    samples[512] = 1.0;
    let config = VisualsConfig {
        mel: None,
        ..VisualsConfig::default()
    };

    let messages = analyze(config, &samples);

    let [
        VisualMessage::Waveform(first),
        VisualMessage::Waveform(second),
    ] = &messages[..]
    else {
        panic!("two chunks expected: {messages:?}");
    };
    assert_eq!((first.frame, second.frame), (0, 512));
    assert_eq!(
        first.linear(),
        [Extent {
            min: -0.75,
            max: 0.5
        }]
    );
    assert_eq!(second.linear(), [Extent { min: 0.0, max: 1.0 }]);
    let floor = Db::new(-90.0);
    assert!((first.db(floor).next().unwrap().get() + 2.4988).abs() < 1e-3);
}

#[test]
fn a_sine_shows_its_level_in_its_band() {
    let mel = MelConfig::default();
    for (hertz, amplitude) in [(100.0, 1.0), (1_000.0, 0.5), (8_000.0, 0.1)] {
        let messages = analyze(mel_only(mel), &sine(hertz, amplitude, 8_192));

        let Some(VisualMessage::Mel(column)) = messages.last() else {
            panic!("a column expected");
        };
        let (loudest, level) = column
            .linear()
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.get().total_cmp(&b.1.get()))
            .unwrap();
        // The band's middle is within one band of the tone.
        let mel_of = |hertz: f32| 2_595.0 * (1.0 + hertz / 700.0).log10();
        let step = (mel_of(mel.high) - mel_of(mel.low)) / 65.0;
        let expected = (mel_of(hertz) - mel_of(mel.low)) / step - 1.0;
        assert!(
            (loudest as f32 - expected).abs() < 1.0,
            "{hertz} Hz in band {loudest}"
        );
        // Between two bands the level is shared, so a single band reads up to 3 dB less.
        let level = level.get() / amplitude;
        assert!((0.68..1.05).contains(&level), "{hertz} Hz reads {level}");

        let far = column.db(Db::new(-80.0)).last().unwrap();
        assert!(
            far.get() < -50.0,
            "{hertz} Hz leaks into the last band: {far}"
        );
    }
}

#[test]
fn silence_reads_as_the_floor() {
    let messages = analyze(mel_only(MelConfig::default()), &[0.0; 4_096]);

    let Some(VisualMessage::Mel(column)) = messages.first() else {
        panic!("a column expected");
    };
    assert_eq!(column.linear().len(), 64);
    assert!(
        column
            .db(Db::new(-80.0))
            .all(|level| level == Db::new(-80.0))
    );
}

#[test]
fn columns_are_a_hop_apart_even_when_they_do_not_overlap() {
    for hop_frames in [512, 5_000] {
        let mel = MelConfig {
            hop_frames,
            ..MelConfig::default()
        };
        let messages = analyze(mel_only(mel), &vec![0.0; 20_000]);
        let frames: Vec<_> = messages.iter().map(VisualMessage::frame).collect();

        let expected: Vec<_> = (0..)
            .map(|column| column * hop_frames as u64 + 1_024)
            .take_while(|middle| middle + 1_024 <= 20_000)
            .collect();
        assert_eq!(frames, expected);
    }
}

#[test]
fn audio_after_a_gap_is_not_mixed_with_what_was_before() {
    let config = VisualsConfig {
        waveform: Some(512),
        mel: None,
        ..VisualsConfig::default()
    };
    let (mut tap, mut visuals) = Visuals::new(config).unwrap();

    tap.write(&[1.0; 256], time(0, 1));
    tap.write(&[0.25; 512], time(10_000, 1));

    let message = visuals.next_within(Duration::from_secs(5)).unwrap();
    assert_eq!(message.frame(), 10_000);
}

#[test]
fn messages_wait_until_they_are_heard() {
    let config = VisualsConfig {
        mel: None,
        ..VisualsConfig::default()
    };
    let (mut tap, mut visuals) = Visuals::new(config).unwrap();
    let clock = Arc::new(OutputClock::new());
    visuals.follow(Arc::clone(&clock));
    clock.attach(crate::clock::OutputEpoch {
        engine_frame: 0,
        dsp_rate: RATE,
        device_rate: RATE,
        bridge_delay_frames: 0,
    });
    // Heard two seconds from now.
    clock.record_callback(Instant::now(), 4_096, Duration::from_secs(2));

    tap.write(&[0.0; 1_024], time(100, 1));
    sleep(Duration::from_millis(100));

    assert_eq!(visuals.heard(), None);
    assert!(visuals.try_next().is_some());
}

#[test]
fn a_slow_reader_loses_the_oldest_messages() {
    let config = VisualsConfig {
        waveform: Some(16),
        mel: None,
        backlog: 4,
    };
    let (mut tap, mut visuals) = Visuals::new(config).unwrap();
    tap.write(&[0.0; 160], time(0, 1));
    sleep(Duration::from_millis(200));

    assert_eq!(visuals.dropped(), 6);
    assert_eq!(visuals.try_next().map(|message| message.frame()), Some(96));
}

#[test]
fn settings_that_cannot_work_are_refused() {
    let refused = |mel: MelConfig| Visuals::new(mel_only(mel)).is_err();
    let mel = MelConfig::default();

    assert!(refused(MelConfig { bands: 0, ..mel }));
    assert!(refused(MelConfig {
        fft_frames: 1,
        ..mel
    }));
    assert!(refused(MelConfig {
        hop_frames: 0,
        ..mel
    }));
    assert!(refused(MelConfig {
        low: 500.0,
        high: 100.0,
        ..mel
    }));
    assert!(refused(MelConfig {
        high: f32::NAN,
        ..mel
    }));
}
