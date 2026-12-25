use karbeat_audio::commands::AudioCommand;
use karbeat_audio::context::DawContext;
use karbeat_audio::engine::PlaybackMode;
use karbeat_core::core::history::actions::TempoChanged;
use karbeat_core::shared::{GeneratorId, PatternId};
use std::mem::replace;

/// Set is playing for song mode
pub fn set_playing(ctx: &mut DawContext, val: bool) -> anyhow::Result<()> {
    ctx.try_send_audio_command_chain(vec![
        AudioCommand::SetPlaybackMode(PlaybackMode::Song),
        AudioCommand::SetPlaying(val),
    ])?;

    Ok(())
}

/// Updates the project playhead and queues the same absolute sample position to the audio thread.
pub fn set_playhead(ctx: &mut DawContext, val: u32) {
    let _ = ctx.send_audio_command(AudioCommand::SetPlayhead(val));
}

/// Updates project loop enablement and queues the new state to the audio thread.
pub fn set_looping(ctx: &mut DawContext, val: bool) {
    let _ = ctx.send_audio_command(AudioCommand::SetLooping(val));
}

/// Sets how many bars are counted in before playback that records; 0 starts at once.
pub fn set_count_in(ctx: &mut DawContext, bars: u8) -> anyhow::Result<()> {
    ctx.send_audio_command(AudioCommand::SetCountIn(bars))
}

/// Limits recording to the project's punch region, or lets takes record from where playback
/// starts.
pub fn set_punching(ctx: &mut DawContext, active: bool) -> anyhow::Result<()> {
    ctx.send_audio_command(AudioCommand::SetPunching(active))
}

/// Updates tempo, rebuilds timing-dependent graph state, and queues the tempo change.
///
/// Clips of sources that follow the tempo count their content in subticks, so they keep ending
/// where their audio ends without changing. Returns whether any clip was rescaled. Rejects NaN and infinity, which a
/// project file cannot store.
pub fn set_bpm(ctx: &mut DawContext, val: f32) -> anyhow::Result<bool> {
    anyhow::ensure!(val.is_finite(), "Tempo must be a finite number");
    let durations = ctx.app_state.source_duration_scales();
    let previous = replace(&mut ctx.app_state.transport.bpm, val);
    let clips = ctx.app_state.follow_source_durations(previous, &durations);
    let rescaled = !clips.is_empty();
    ctx.push_history(TempoChanged::new(previous).with_clips(clips));
    let _ = ctx.send_audio_command(AudioCommand::SetBPM(val));
    if rescaled {
        ctx.broadcast_track_graph();
    }
    Ok(rescaled)
}

/// Stops transport playback and resets the audio-thread playhead to zero.
pub fn stop_song_playback(ctx: &mut DawContext) {
    let _ = ctx.send_audio_command(AudioCommand::StopAndReset);
}

/// Toggles isolated playback of a pattern through a specific generator.
pub fn toggle_pattern_playback(
    ctx: &mut DawContext,
    pattern_id: PatternId,
    generator_id: GeneratorId,
) {
    let _ = ctx.send_audio_command(AudioCommand::TogglePatternPlayback {
        pattern_id,
        generator_id,
    });
}

/// Toggles playback while selecting the mode to use when transport starts.
pub fn toggle_playing_with_playback(ctx: &mut DawContext, playback_mode: PlaybackMode) {
    let _ = ctx.send_audio_command(AudioCommand::TogglePlayingWithPlaybackMode(playback_mode));
}

/// Stops pattern playback and rewinds the pattern playhead without touching song position.
pub fn stop_pattern_playback(ctx: &mut DawContext) {
    let _ = ctx.send_audio_command(AudioCommand::StopPatternPlayback);
}

/// Moves the pattern playhead to `samples`, whether or not the pattern is playing.
pub fn set_pattern_playhead(ctx: &mut DawContext, samples: u32) {
    let _ = ctx.send_audio_command(AudioCommand::SetPatternPlayhead(samples));
}

/// Loops pattern playback between `start_tick` and `end_tick`, or clears the loop region so
/// the whole pattern loops.
pub fn set_pattern_loop(ctx: &mut DawContext, region: Option<(u64, u64)>) -> anyhow::Result<()> {
    if let Some((start, end)) = region {
        anyhow::ensure!(end > start, "Loop region must end after it starts");
    }
    let _ = ctx.send_audio_command(AudioCommand::SetPatternLoop(region));
    Ok(())
}

/// Hot-swaps the generator used by active pattern preview playback.
pub fn switch_pattern_generator(ctx: &mut DawContext, generator_id: GeneratorId) {
    let _ = ctx.send_audio_command(AudioCommand::SwitchPatternGenerator(generator_id));
}

/// Retargets pattern playback at another pattern, keeping its play state.
///
/// The new pattern starts from its beginning. Nothing happens outside pattern mode, so the song
/// transport is never interrupted by opening a pattern for editing.
pub fn switch_pattern(ctx: &mut DawContext, pattern_id: PatternId) {
    let _ = ctx.send_audio_command(AudioCommand::SwitchPattern(pattern_id));
}
