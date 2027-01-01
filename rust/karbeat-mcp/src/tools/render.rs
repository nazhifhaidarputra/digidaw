//! Renders the song to a WAV file and measures it.

use anyhow::{Context, ensure};
use karbeat_audio::{
    exporter::{ExportRange, RenderOptions, RenderPurpose, TailHandling},
    writer::{AudioExportConfig, BitDepth, BitPerSample, wav::WavAudioWriterConfig},
};
use karbeat_core_api::project_api;
use rmcp::schemars::{self, JsonSchema};
use serde::Deserialize;
use serde_json::{Map, Value, json};
use std::{
    path::{Path, absolute},
    time::Instant,
};

use crate::{
    analysis::{Rendered, Section},
    session::Session,
    time::{beats, ticks},
    tools::project::song_beats,
};

#[derive(Debug, Deserialize, JsonSchema)]
pub struct Render {
    /// Path of the WAV file to write. An existing file is replaced.
    pub path: String,
    /// First beat. The start of the song if left out.
    pub from: Option<f64>,
    /// Beat to stop at. The end of the song if left out.
    pub to: Option<f64>,
    /// Stops at the last beat instead of letting reverbs and delays ring out.
    #[serde(default)]
    pub cut_tail: bool,
    /// Measures each part between two cue markers too. Only right at a constant tempo.
    #[serde(default)]
    pub sections: bool,
}

pub fn render(session: &mut Session, request: &Render) -> anyhow::Result<Value> {
    let path = absolute(&request.path)?;
    ensure!(
        path.extension().is_some_and(|extension| extension == "wav"),
        "Renders are WAV files, so the name ends in .wav"
    );
    ensure!(
        path.parent().is_some_and(Path::is_dir),
        "The folder of {} does not exist",
        path.display()
    );
    let from = request.from.unwrap_or(0.0);
    let to = request.to.unwrap_or_else(|| song_beats(session));
    ensure!(to > from, "There is nothing to render from {from} to {to}");

    session.make_room(1_024)?;
    session.clear_feedback();
    let config = AudioExportConfig::Wav(WavAudioWriterConfig {
        sample_rate: session.ctx.app_state.audio_config.sample_rate,
        channels: 2,
        // 32-bit samples keep what goes over 0 dB, so that it can be measured.
        bit_depth: BitDepth::BitPerSample(BitPerSample::B32),
    });
    let options = RenderOptions {
        tail_handling: if request.cut_tail {
            TailHandling::CutRemainder
        } else {
            TailHandling::LeaveRemainder
        },
        range: ExportRange::Ticks {
            start_tick: u64::from(ticks(from)?),
            end_tick: u64::from(ticks(to)?),
        },
        purpose: RenderPurpose::Export,
    };
    let path_name = path.to_str().context("The path is not valid UTF-8")?;
    let started = Instant::now();
    project_api::export_project(&mut session.ctx, path_name, config, options, |_| true)?;
    let took = started.elapsed().as_secs_f64();

    let audio = Rendered::read(&path)?;
    let mut sections = Map::new();
    if request.sections {
        for section in parts(session, from, to) {
            sections.insert(section.name.clone(), audio.measure(Some(&section))?);
        }
    }
    Ok(json!({
        "path": path.display().to_string(),
        "seconds": (audio.seconds() * 100.0).round() / 100.0,
        "times_real_time": (audio.seconds() / took * 10.0).round() / 10.0,
        "whole": audio.measure(None)?,
        "sections": sections,
    }))
}

/// The parts of the render between the cue markers.
fn parts(session: &Session, from: f64, to: f64) -> Vec<Section> {
    let app = &session.ctx.app_state;
    let seconds = |beat: f64| (beat - from) * 60.0 / f64::from(app.transport.bpm);
    let mut markers: Vec<_> = app
        .timeline
        .markers
        .values()
        .map(|marker| (beats(marker.tick), marker.name.as_str()))
        .collect();
    markers.sort_by(|a, b| a.0.total_cmp(&b.0));
    let ends = markers.iter().skip(1).map(|(beat, _)| *beat).chain([to]);
    markers
        .iter()
        .zip(ends)
        .map(|((start, name), end)| (*name, start.max(from), end.min(to)))
        .filter(|(_, start, end)| end > start)
        .enumerate()
        .map(|(index, (name, start, end))| Section {
            name: format!("{:02} {name}", index.saturating_add(1)),
            from: seconds(start),
            to: seconds(end),
        })
        .collect()
}
