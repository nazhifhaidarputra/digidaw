#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    reason = "tests fail on the first unexpected answer"
)]

use karbeat_core::core::{
    file_manager::project_loader::save_daw_project,
    project::{ApplicationState, ExternalPluginInstance, GeneratorInstanceType, PluginInstance},
};
use karbeat_host::{PluginDescriptor, PluginFormat, PluginIdentity, PluginKind};
use serde::de::DeserializeOwned;
use serde_json::{Value, from_value, json};
use tempfile::tempdir;

use crate::{
    session::Session,
    tools::{automation, clips, inspect, mixer, plugins, project, render, sources, wavi},
};

fn ask<T: DeserializeOwned>(request: Value) -> T {
    from_value(request).unwrap()
}

/// A short song with every kind of content.
fn song(session: &mut Session) {
    project::create(
        session,
        ask(json!({
            "name": "Test", "bpm": 120.0,
            "markers": [{ "beat": 0.0, "name": "Tone" }, { "beat": 4.0, "name": "Rest" }],
        })),
    )
    .unwrap();
    mixer::add_bus(session, &ask(json!({ "name": "Room" }))).unwrap();
    mixer::add_track(
        session,
        &ask(json!({
            "name": "Lead", "instrument": "wavi",
            "channel": { "volume_db": -6.0, "pan": 0.25 },
            "parameters": { "filter0/on": true, "filter0/type": "Low 24", "filter0/cutoff": 90 },
        })),
    )
    .unwrap();
    mixer::add_effect(
        session,
        &ask(json!({
            "channel": "Lead", "effect": "delay", "mix": 0.5,
            "parameters": { "delay/delay_ms": 250, "delay/type": "PingPong" },
        })),
    )
    .unwrap();
    mixer::set_send(
        session,
        &ask(json!({ "from": "Lead", "to": "Room", "level_db": -12.0 })),
    )
    .unwrap();
    clips::write_pattern(
        session,
        &ask(json!({
            "pattern": "Hook", "track": "Lead", "at": [0.0], "length": 4.0,
            "notes": [
                { "beat": 0.0, "length": 2.0, "key": "F2" },
                { "beat": 2.0, "length": 2.0, "key": 44, "velocity": 80 },
            ],
        })),
    )
    .unwrap();
    automation::write(
        session,
        &ask(json!({
            "target": "Lead:filter0/cutoff",
            "points": [{ "beat": 0.0, "value": 60.0 }, { "beat": 4.0, "value": 120.0 }],
        })),
    )
    .unwrap();
}

fn values(session: &Session, plugin: &str, filter: &str) -> Value {
    plugins::get(session, &ask(json!({ "plugin": plugin, "filter": filter }))).unwrap()
}

#[test]
fn a_saved_song_opens_again_with_everything() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("song.dgdaw");
    let save = json!({ "path": path });

    let mut session = Session::new().unwrap();
    song(&mut session);
    wavi::modulate(
        &mut session,
        &ask(json!({
            "track": "Lead", "source": "LFO 1", "destination": "osc0/wt_pos", "amount": 0.5,
        })),
    )
    .unwrap();
    let added = wavi::add_effect(
        &mut session,
        &ask(json!({ "track": "Lead", "effect": "Distortion", "mix": 0.5 })),
    )
    .unwrap();
    assert_eq!(added["parameters"], "fx0/");
    project::save(&mut session, ask(save.clone())).unwrap();
    assert!(
        project::save(&mut session, ask(save)).is_err(),
        "an existing file needs overwrite"
    );
    let before = inspect::inspect(&session, &ask(json!({}))).unwrap();

    let mut other = Session::new().unwrap();
    project::open(&mut other, ask(json!({ "path": path }))).unwrap();
    let after = inspect::inspect(&other, &ask(json!({}))).unwrap();
    for part in [
        "bpm",
        "beats",
        "markers",
        "tracks",
        "buses",
        "patterns",
        "automation",
    ] {
        assert_eq!(before[part], after[part], "{part}");
    }
    let delay = values(&other, "Lead/Delay", "");
    assert_eq!(delay["delay/type"], "PingPong");
    assert_eq!(delay["delay/delay_ms"], 250.0);
    let wavi = values(&other, "Lead", "");
    assert_eq!(wavi["filter0/type"], "Low 24");
    assert_eq!(wavi["mod0/source"], "LFO 1");
    assert_eq!(wavi["fx0/mix"], 0.5);

    let notes = clips::read_pattern(&other, &ask(json!({ "pattern": "Hook" }))).unwrap();
    assert_eq!(notes["notes"][1]["key"], "G#2");
    assert_eq!(notes["notes"][1]["velocity"], 80);
}

#[test]
fn a_wrong_value_changes_nothing() {
    let mut session = Session::new().unwrap();
    song(&mut session);
    let before = values(&session, "Lead", "");
    for wrong in [
        json!({ "filter0/cutoff": 100, "filter0/resonance": 7 }),
        json!({ "filter0/cutoff": 100, "filter0/type": "Low 99" }),
        json!({ "filter0/cutoff": 100, "cutoff": 50 }),
    ] {
        let request = ask(json!({ "plugin": "Lead", "values": wrong }));
        assert!(plugins::set_values(&mut session, &request).is_err());
    }
    assert_eq!(values(&session, "Lead", ""), before);
}

#[test]
fn one_call_is_one_step_of_undo() {
    let mut session = Session::new().unwrap();
    song(&mut session);
    let before = inspect::inspect(&session, &ask(json!({}))).unwrap();
    let request = ask(json!({
        "pattern": "Fill", "track": "Lead", "at": [4.0, 8.0],
        "notes": [{ "beat": 0.0, "length": 1.0, "key": "C3" }],
    }));
    clips::write_pattern(&mut session, &request).unwrap();
    let request = ask(json!({ "direction": "undo" }));
    project::move_in_history(&mut session, &request).unwrap();

    let after = inspect::inspect(&session, &ask(json!({}))).unwrap();
    assert_eq!(before["patterns"], after["patterns"]);
    assert_eq!(before["tracks"], after["tracks"]);
}

#[test]
fn renders_are_measured_by_section_and_play_in_the_sampler() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("tone.wav");
    let mut session = Session::new().unwrap();
    song(&mut session);
    mixer::change_effect(
        &mut session,
        &ask(json!({ "plugin": "Lead/1", "remove": true })),
    )
    .unwrap();
    let request = ask(json!({ "path": path, "to": 8.0, "cut_tail": true, "sections": true }));
    let measured = render::render(&mut session, &request).unwrap();
    assert_eq!(measured["seconds"], 4.0);
    let tone = &measured["sections"]["01 Tone"];
    let rest = &measured["sections"]["02 Rest"];
    assert!(tone["lufs"].as_f64().unwrap() > -40.0, "{tone}");
    assert!(
        rest["lufs"].as_f64().unwrap() < tone["lufs"].as_f64().unwrap() - 10.0,
        "{rest}"
    );
    assert!(
        tone["bands_db"]["bass_60_150"].as_f64() > tone["bands_db"]["air_10k_20k"].as_f64(),
        "{tone}"
    );

    let source = sources::import(&mut session, &ask(json!({ "path": path }))).unwrap();
    mixer::add_track(
        &mut session,
        &ask(json!({ "name": "Shot", "instrument": "Sampler" })),
    )
    .unwrap();
    sources::set_sampler(
        &mut session,
        &ask(json!({ "track": "Shot", "source": source["source"] })),
    )
    .unwrap();
    mixer::add_track(&mut session, &ask(json!({ "name": "Audio" }))).unwrap();
    let request = ask(json!({
        "track": "Audio", "source": source["source"], "at": [0.0, 16.0], "length": 2.0,
    }));
    clips::place_clips(&mut session, &request).unwrap();

    let short = folder.path().join("short.wav");
    let request = ask(json!({ "path": short, "to": 2.0, "cut_tail": true }));
    render::render(&mut session, &request).unwrap();
    let request = ask(json!({ "source": source["source"], "path": short }));
    let replaced = sources::replace(&mut session, &request).unwrap();
    assert_eq!(replaced["seconds"], 1.0);

    let saved = folder.path().join("sampled.dgdaw");
    project::save(&mut session, ask(json!({ "path": saved }))).unwrap();
}

#[test]
fn projects_with_external_plugins_are_refused() {
    let folder = tempdir().unwrap();
    let path = folder.path().join("external.dgdaw");
    let identity = PluginIdentity {
        format: PluginFormat::Vst3,
        native_id: "0123456789ABCDEF0123456789ABCDEF".to_owned(),
    };
    let mut app = ApplicationState::default();
    app.add_generator(GeneratorInstanceType::Plugin(PluginInstance {
        name: "Outsider".to_owned(),
        external: Some(ExternalPluginInstance {
            descriptor: PluginDescriptor {
                identity,
                name: "Outsider".to_owned(),
                vendor: String::new(),
                version: String::new(),
                kind: PluginKind::Instrument,
                path: folder.path().join("Outsider.vst3"),
            },
            state: None,
        }),
        ..PluginInstance::default()
    }));
    save_daw_project(&path, &app).unwrap();

    let mut session = Session::new().unwrap();
    let refused = project::open(&mut session, ask(json!({ "path": path }))).unwrap_err();
    assert!(refused.to_string().contains("Outsider"), "{refused}");
}
