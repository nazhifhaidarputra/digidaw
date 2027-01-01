//! Runs an effect in tests the way the engine does.

use hashbrown::HashSet;
use karbeat_plugin_api::{
    prelude::*,
    types::{AudioBusBuffer, ProcessingMode},
};

pub(crate) const SAMPLE_RATE: f32 = 48_000.0;

pub(crate) fn context() -> ProcessContext<'static> {
    ProcessContext {
        bpm: 120.0,
        time_sig_numerator: 4,
        time_sig_denominator: 4,
        is_playing: true,
        is_recording: false,
        mode: ProcessingMode::Realtime,
        project_time_seconds: 0.0,
        project_time_samples: 0,
        beat_position: 0.0,
        bar_position: 0.0,
        loop_start_beat: None,
        loop_end_beat: None,
        midi_events: &[],
        param_changes: &[],
        audio_sources: Default::default(),
    }
}

/// Plays `input`, one list of samples per channel, in blocks of `block` frames.
pub(crate) fn play(
    plugin: &mut dyn AudioPlugin,
    input: &[Vec<f32>],
    block: usize,
) -> Vec<Vec<f32>> {
    let mut inputs = input.to_vec();
    let mut outputs: Vec<Vec<f32>> = input.iter().map(|it| vec![0.0; it.len()]).collect();
    let mut start = 0;

    while start < input[0].len() {
        let end = (start + block).min(input[0].len());
        let mut sources: Vec<&mut [f32]> =
            inputs.iter_mut().map(|it| &mut it[start..end]).collect();
        let mut destinations: Vec<&mut [f32]> =
            outputs.iter_mut().map(|it| &mut it[start..end]).collect();

        plugin.process(
            &mut AudioBuffers {
                main_inputs: &mut [AudioBusBuffer {
                    channel_data: &mut sources,
                    is_silent: false,
                }],
                main_outputs: &mut [AudioBusBuffer {
                    channel_data: &mut destinations,
                    is_silent: false,
                }],
                aux_inputs: &mut [],
                aux_outputs: &mut [],
            },
            &context(),
        );
        start = end;
    }
    outputs
}

/// Repeatable noise. Each `seed` gives another one.
pub(crate) fn noise(mut seed: u32, frames: usize) -> Vec<f32> {
    (0..frames)
        .map(|_| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as f32 / 8_388_608.0 - 1.0
        })
        .collect()
}

/// Sets the parameter at `path`, such as `band0/gain`.
pub(crate) fn set(plugin: &mut dyn AudioPlugin, path: &str, value: f32) {
    let spec = plugin
        .get_parameter_specs()
        .into_iter()
        .find(|spec| spec.path == path);

    match spec {
        Some(spec) => plugin.set_parameter(spec.id, value),
        None => panic!("no parameter at {path}"),
    }
}

/// The numbers that the UI gets under `name`.
pub(crate) fn telemetry(plugin: &dyn AudioPlugin, name: &str) -> Vec<f32> {
    match plugin.get_zero_copy_buffer(name) {
        Some(SharedBuffer::Float32(numbers)) => numbers.to_vec(),
        _ => panic!("no buffer named {name}"),
    }
}

/// Checks that no two parameters share an id, and that a saved state brings each value back.
pub(crate) fn assert_parameters_are_saved(plugin: &mut dyn AudioPlugin, new: &mut dyn AudioPlugin) {
    let specs = plugin.get_parameter_specs();
    let ids: HashSet<u32> = specs.iter().map(|spec| spec.id).collect();
    assert_eq!(ids.len(), specs.len());

    for spec in &specs {
        plugin.set_parameter(spec.id, spec.min as f32);
    }
    new.set_state(&plugin.get_state());
    for spec in &specs {
        assert_eq!(
            new.get_parameter(spec.id),
            plugin.get_parameter(spec.id),
            "{}",
            spec.path
        );
    }
}
