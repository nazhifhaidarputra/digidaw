//! The MCP side: one method for each tool.

use parking_lot::Mutex;
use rmcp::{
    ServerHandler,
    handler::server::wrapper::Parameters,
    model::{ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};
use serde_json::Value;
use std::sync::Arc;
use tokio::task::spawn_blocking;

use crate::{
    session::Session,
    tools::{
        automation::{self, RemoveAutomation, WriteAutomation},
        clips::{self, PatternName, PlaceClips, RemoveClips, WritePattern},
        inspect::{self, Inspect},
        mixer::{
            self, AddBus, AddEffect, AddTrack, ChangeEffect, ChannelName, SetChannel, SetSend,
            SetSidechain,
        },
        plugins::{self, GetParameters, SetParameters},
        project::{self, MoveInHistory, NewProject, OpenProject, ProjectSettings, SaveProject},
        render::{self, Render},
        sources::{self, ImportSource, ReplaceSource, SetSamplerSource},
        wavi::{self, AddWaviEffect, DrawWavi, LoadPreset, Modulate},
    },
};

const INSTRUCTIONS: &str = "Edits DigiDAW project files (.dgdaw) with the app's own engine and no \
sound card. One project is open at a time, and nothing is on disk until project_save. Positions \
and lengths are in beats of a quarter note, counted from 0. Tracks, buses, patterns, and sources \
go by name. A plugin is the name of its track, or channel/effect, such as Lead/Delay or master/1. \
plugin_list, parameters_get with details, and wavi_catalog show what there is to set. render \
measures the result.";

/// Serves one project to one client.
#[derive(Clone)]
pub struct ProjectServer {
    session: Arc<Mutex<Session>>,
}

/// What a tool gives back: JSON, or the reason it did nothing.
type Answer = Result<String, String>;

impl ProjectServer {
    pub fn new() -> anyhow::Result<Self> {
        Ok(Self {
            session: Arc::new(Mutex::new(Session::new()?)),
        })
    }

    /// Runs a tool away from the protocol, since saves and renders take a while.
    async fn run(
        &self,
        tool: impl FnOnce(&mut Session) -> anyhow::Result<Value> + Send + 'static,
    ) -> Answer {
        let session = Arc::clone(&self.session);
        spawn_blocking(move || {
            let mut session = session.lock();
            let answer = tool(&mut session);
            session.clear_feedback();
            answer
                .map(|answer| answer.to_string())
                .map_err(|error| format!("{error:#}"))
        })
        .await
        .unwrap_or_else(|error| Err(format!("The tool stopped: {error}")))
    }
}

#[tool_handler]
impl ServerHandler for ProjectServer {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions(INSTRUCTIONS)
    }
}

#[tool_router]
impl ProjectServer {
    // =====================================
    // Projects
    // =====================================

    #[tool(description = "Starts an empty project with the given settings.")]
    async fn project_new(&self, Parameters(request): Parameters<NewProject>) -> Answer {
        self.run(move |session| project::create(session, request))
            .await
    }

    #[tool(description = "Opens a .dgdaw file. Projects with external plugins are refused.")]
    async fn project_open(&self, Parameters(request): Parameters<OpenProject>) -> Answer {
        self.run(move |session| project::open(session, request))
            .await
    }

    #[tool(
        description = "Saves the project, then reads the file back and compares it. An existing file is only replaced with `overwrite`."
    )]
    async fn project_save(&self, Parameters(request): Parameters<SaveProject>) -> Answer {
        self.run(move |session| project::save(session, request))
            .await
    }

    #[tool(
        description = "Changes the name, author, genre, description, tempo, loop region, or cue markers."
    )]
    async fn project_set(&self, Parameters(request): Parameters<ProjectSettings>) -> Answer {
        self.run(move |session| project::update(session, request))
            .await
    }

    #[tool(
        description = "Shows the tracks, buses, effects, routing, patterns, sources, markers, and automation, or the clips and instrument settings of one track."
    )]
    async fn project_inspect(&self, Parameters(request): Parameters<Inspect>) -> Answer {
        self.run(move |session| inspect::inspect(session, &request))
            .await
    }

    #[tool(description = "Undoes or redoes. Every tool call that changes the project is one step.")]
    async fn history_move(&self, Parameters(request): Parameters<MoveInHistory>) -> Answer {
        self.run(move |session| project::move_in_history(session, &request))
            .await
    }

    // =====================================
    // Plugins
    // =====================================

    #[tool(description = "Lists the built-in instruments and effects.")]
    async fn plugin_list(&self) -> Answer {
        self.run(|session| Ok(plugins::list(session))).await
    }

    #[tool(
        description = "Shows parameters of an instrument or effect, with limits and choices when `details` is set."
    )]
    async fn parameters_get(&self, Parameters(request): Parameters<GetParameters>) -> Answer {
        self.run(move |session| plugins::get(session, &request))
            .await
    }

    #[tool(
        description = "Sets any number of parameters of one plugin. Nothing changes if one of them is wrong."
    )]
    async fn parameters_set(&self, Parameters(request): Parameters<SetParameters>) -> Answer {
        self.run(move |session| plugins::set_values(session, &request))
            .await
    }

    // =====================================
    // Tracks and mixer
    // =====================================

    #[tool(
        description = "Adds a track with an instrument, or an audio track for clips of audio files."
    )]
    async fn track_add(&self, Parameters(request): Parameters<AddTrack>) -> Answer {
        self.run(move |session| mixer::add_track(session, &request))
            .await
    }

    #[tool(
        description = "Adds a bus that plays into the master, or into the `output` in its settings."
    )]
    async fn bus_add(&self, Parameters(request): Parameters<AddBus>) -> Answer {
        self.run(move |session| mixer::add_bus(session, &request))
            .await
    }

    #[tool(description = "Removes a track with its clips, or a bus.")]
    async fn channel_remove(&self, Parameters(request): Parameters<ChannelName>) -> Answer {
        self.run(move |session| mixer::remove_channel(session, &request))
            .await
    }

    #[tool(
        description = "Changes the name, color, fader, pan, mute, solo, polarity, or output of a channel."
    )]
    async fn channel_set(&self, Parameters(request): Parameters<SetChannel>) -> Answer {
        self.run(move |session| mixer::set_channel(session, &request))
            .await
    }

    #[tool(
        description = "Sends a copy of a channel to a bus, changes the level of that send, or removes it."
    )]
    async fn send_set(&self, Parameters(request): Parameters<SetSend>) -> Answer {
        self.run(move |session| mixer::set_send(session, &request))
            .await
    }

    #[tool(description = "Adds an effect to a channel, with its parameters, mix, and sidechain.")]
    async fn effect_add(&self, Parameters(request): Parameters<AddEffect>) -> Answer {
        self.run(move |session| mixer::add_effect(session, &request))
            .await
    }

    #[tool(description = "Moves, bypasses, mixes, or removes an effect.")]
    async fn effect_change(&self, Parameters(request): Parameters<ChangeEffect>) -> Answer {
        self.run(move |session| mixer::change_effect(session, &request))
            .await
    }

    #[tool(description = "Lets an effect listen to another channel, or stops that.")]
    async fn sidechain_set(&self, Parameters(request): Parameters<SetSidechain>) -> Answer {
        self.run(move |session| mixer::set_sidechain(session, &request))
            .await
    }

    // =====================================
    // Notes, clips, and automation
    // =====================================

    #[tool(
        description = "Writes notes into a new or existing pattern and places clips of it on a track. Times are in beats of a quarter note."
    )]
    async fn pattern_write(&self, Parameters(request): Parameters<WritePattern>) -> Answer {
        self.run(move |session| clips::write_pattern(session, &request))
            .await
    }

    #[tool(description = "Lists the notes of a pattern.")]
    async fn pattern_read(&self, Parameters(request): Parameters<PatternName>) -> Answer {
        self.run(move |session| clips::read_pattern(session, &request))
            .await
    }

    #[tool(description = "Places clips of a pattern or an audio source on a track.")]
    async fn clips_place(&self, Parameters(request): Parameters<PlaceClips>) -> Answer {
        self.run(move |session| clips::place_clips(session, &request))
            .await
    }

    #[tool(description = "Removes the clips of a track that start in a range of beats.")]
    async fn clips_remove(&self, Parameters(request): Parameters<RemoveClips>) -> Answer {
        self.run(move |session| clips::remove_clips(session, &request))
            .await
    }

    #[tool(
        description = "Writes automation points for a fader, pan, effect mix, plugin parameter, or the tempo."
    )]
    async fn automation_write(&self, Parameters(request): Parameters<WriteAutomation>) -> Answer {
        self.run(move |session| automation::write(session, &request))
            .await
    }

    #[tool(description = "Removes the automation of a target.")]
    async fn automation_remove(&self, Parameters(request): Parameters<RemoveAutomation>) -> Answer {
        self.run(move |session| automation::remove(session, &request))
            .await
    }

    // =====================================
    // Audio files
    // =====================================

    #[tool(description = "Adds an audio file to the project, for audio clips or the Sampler.")]
    async fn source_import(&self, Parameters(request): Parameters<ImportSource>) -> Answer {
        self.run(move |session| sources::import(session, &request))
            .await
    }

    #[tool(
        description = "Swaps the audio of a source for another file. Everything that plays the source plays the new audio."
    )]
    async fn source_replace(&self, Parameters(request): Parameters<ReplaceSource>) -> Answer {
        self.run(move |session| sources::replace(session, &request))
            .await
    }

    #[tool(description = "Loads an audio source into the Sampler of a track.")]
    async fn sampler_set(&self, Parameters(request): Parameters<SetSamplerSource>) -> Answer {
        self.run(move |session| sources::set_sampler(session, &request))
            .await
    }

    // =====================================
    // Wavi
    // =====================================

    #[tool(
        description = "Lists Wavi's presets, effects with their knobs, impulses, and modulation sources and destinations."
    )]
    async fn wavi_catalog(&self) -> Answer {
        self.run(|_| Ok(wavi::catalog())).await
    }

    #[tool(description = "Loads a factory preset into a Wavi.")]
    async fn wavi_preset(&self, Parameters(request): Parameters<LoadPreset>) -> Answer {
        self.run(move |session| wavi::load_preset(session, &request))
            .await
    }

    #[tool(
        description = "Connects a modulation source to a parameter of a Wavi, or changes the amount."
    )]
    async fn wavi_modulate(&self, Parameters(request): Parameters<Modulate>) -> Answer {
        self.run(move |session| wavi::modulate(session, &request))
            .await
    }

    #[tool(description = "Adds an effect to the rack inside a Wavi.")]
    async fn wavi_effect_add(&self, Parameters(request): Parameters<AddWaviEffect>) -> Answer {
        self.run(move |session| wavi::add_effect(session, &request))
            .await
    }

    #[tool(description = "Draws LFO shapes, arpeggiator steps, clips, and wavetables of a Wavi.")]
    async fn wavi_draw(&self, Parameters(request): Parameters<DrawWavi>) -> Answer {
        self.run(move |session| wavi::draw(session, &request)).await
    }

    // =====================================
    // Render
    // =====================================

    #[tool(
        description = "Renders the song or a part of it to a WAV file, and measures loudness, peaks, stereo correlation, and the level of seven frequency bands."
    )]
    async fn render(&self, Parameters(request): Parameters<Render>) -> Answer {
        self.run(move |session| render::render(session, &request))
            .await
    }
}
