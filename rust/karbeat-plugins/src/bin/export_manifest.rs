use karbeat_plugin_api::manifest::Manifestable;
use karbeat_plugins::{
    effect::{
        compressor::{DigidawCompressor, DigidawMultibandCompressor, DigidawOttCompressor},
        distortion::{DigidawDistortion, DigidawWaveShaper},
        limiter::DigidawLimiter,
        mid_side_eq::DigidawMidSideEQ,
        modulation::{DigidawChorus, DigidawFlanger, DigidawPhaser},
        noise_gate::DigidawNoiseGate,
        pitch_shifter::PitchShifter,
        reverb::{DigidawHallReverb, DigidawRoomReverb, DigidawSchroederReverb},
        sidechain::DigidawSidechainCompressor,
        stereo_shaper::DigidawStereoShaper,
    },
    generator::drum_pads::DrumPads,
    plugins::*,
};
use std::env::var;

/// A declarative macro to export manifests for a variadic list of plugins.
macro_rules! export_plugins {
    // Matches the directory expression, followed by a comma-separated list of types.
    ($dir:expr, $( $plugin:ty ),* $(,)?) => {
        $(
            <$plugin>::export_manifest(&$dir).unwrap();
        )*
    };
}

#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    reason = "the manifest export command must fail immediately when its inputs or writes are invalid"
)]
fn main() {
    println!("Starting Karbeat Manifest Extractor...");

    // HOW TO run script from root workspace:
    // PLUGIN_MANIFEST_DIR="../assets/manifests/audio-plugins/" cargo run --bin export_manifest
    let export_dir = var("PLUGIN_MANIFEST_DIR").expect("No PLUGIN_MANIFEST_DIR defined");

    // Call the export function on all plugins
    export_plugins!(
        export_dir,
        MyRetro,
        KarbeatzerV2,
        DigiParametricEQ,
        DigidawMidSideEQ,
        PitchShifter,
        DigidawSidechainCompressor,
        DigidawCompressor,
        DigidawMultibandCompressor,
        DigidawOttCompressor,
        DigidawLimiter,
        DigidawNoiseGate,
        DigidawDelay,
        DigidawSchroederReverb,
        DigidawRoomReverb,
        DigidawHallReverb,
        DigidawStereoShaper,
        DigidawChorus,
        DigidawFlanger,
        DigidawPhaser,
        DigidawDistortion,
        DigidawWaveShaper,
        Sampler,
        DrumPads,
        Wavi
    );

    println!("INFO: All manifests exported successfully to Flutter assets!");
}
