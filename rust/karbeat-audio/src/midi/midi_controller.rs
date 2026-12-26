//! Hardware MIDI controllers.
//!
//! The system reports no plugged or unplugged controllers through `midir`, so whoever watches
//! them calls [`MidiControllers::scan`] from time to time. Every controller is connected unless
//! the user turned it off.

use std::collections::HashSet;

use parking_lot::Mutex;

use super::midi::MidiInputPort;

/// A hardware controller as the settings show it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MidiControllerInfo {
    /// Name of the controller, which it is remembered by.
    pub name: String,
    /// Whether the user lets it play.
    pub enabled: bool,
    /// Whether it is connected and plays now.
    pub connected: bool,
}

/// The connected hardware controllers.
#[derive(Default)]
pub struct MidiControllers {
    state: Mutex<ControllersState>,
}

#[derive(Default)]
struct ControllersState {
    disabled: HashSet<String>,
    list: Vec<MidiControllerInfo>,
    system: system::Connections,
}

impl MidiControllers {
    /// The controllers found by the last scan.
    pub fn list(&self) -> Vec<MidiControllerInfo> {
        self.state.lock().list.clone()
    }

    /// Turns off the controllers called `names` and turns on every other one. Takes effect at
    /// the next scan.
    pub fn set_disabled(&self, names: impl IntoIterator<Item = String>) {
        self.state.lock().disabled = names.into_iter().collect();
    }

    /// Brings the connections in line with what is plugged in and turned on. `port` gives the
    /// input of a new connection by its number. Returns whether the list changed.
    pub(super) fn scan(&self, port: impl Fn(u32) -> MidiInputPort) -> bool {
        let mut state = self.state.lock();
        let ControllersState {
            disabled,
            list,
            system,
        } = &mut *state;
        let found = system.update(disabled, port);
        let changed = *list != found;
        *list = found;
        changed
    }
}

#[cfg(any(target_os = "linux", target_os = "windows"))]
mod system {
    use std::collections::HashSet;

    use midir::{Ignore, MidiInput, MidiInputConnection, MidiInputPort as SystemPort};

    use super::{MidiControllerInfo, MidiInputPort};
    use crate::midi::{MidiDestination, MidiInputMessage};

    /// Name other programs see on our connections.
    const CLIENT_NAME: &str = "DigiDAW";

    /// Open connections to controllers.
    #[derive(Default)]
    pub(super) struct Connections {
        /// Lists the ports; made at the first scan.
        client: Option<MidiInput>,
        open: Vec<Connection>,
        /// Ports that refused a connection, so each is logged once.
        refused: HashSet<String>,
        next_number: u32,
    }

    struct Connection {
        port_id: String,
        port: MidiInputPort,
        /// Closes the connection when dropped.
        link: Option<MidiInputConnection<()>>,
    }

    impl Drop for Connection {
        fn drop(&mut self) {
            // Closed first, so nothing it plays arrives after the release.
            self.link.take();
            self.port
                .send(MidiDestination::Follow, MidiInputMessage::ReleaseAll);
        }
    }

    impl Connections {
        /// Connects the enabled controllers, closes the others, and lists them all.
        pub(super) fn update(
            &mut self,
            disabled: &HashSet<String>,
            port: impl Fn(u32) -> MidiInputPort,
        ) -> Vec<MidiControllerInfo> {
            if self.client.is_none() {
                match MidiInput::new(CLIENT_NAME) {
                    Ok(client) => self.client = Some(client),
                    Err(error) => {
                        tracing::debug!("MIDI controllers are unavailable: {error}");
                        return Vec::new();
                    }
                }
            }
            let Some(client) = &self.client else {
                return Vec::new();
            };
            let plugged: Vec<(String, String, SystemPort)> = client
                .ports()
                .into_iter()
                .filter_map(|port| {
                    let id = port.id();
                    let name = display_name(&client.port_name(&port).ok()?, &id);
                    (!is_loopback(&name)).then_some((id, name, port))
                })
                .collect();

            let is_wanted = |id: &str| {
                plugged
                    .iter()
                    .any(|(plugged, name, _)| plugged == id && !disabled.contains(name))
            };
            self.open.retain(|open| is_wanted(&open.port_id));
            self.refused.retain(|id| is_wanted(id));

            plugged
                .into_iter()
                .map(|(id, name, system_port)| {
                    let enabled = !disabled.contains(&name);
                    let connected = enabled
                        && (self.open.iter().any(|open| open.port_id == id)
                            || self.connect(&id, &name, &system_port, &port));
                    MidiControllerInfo {
                        name,
                        enabled,
                        connected,
                    }
                })
                .collect()
        }

        fn connect(
            &mut self,
            id: &str,
            name: &str,
            system_port: &SystemPort,
            port: &impl Fn(u32) -> MidiInputPort,
        ) -> bool {
            self.next_number = self.next_number.wrapping_add(1);
            let port = port(self.next_number);
            let input = port.clone();
            let link = MidiInput::new(CLIENT_NAME)
                .map_err(|error| error.to_string())
                .and_then(|mut client| {
                    client.ignore(Ignore::All);
                    client
                        .connect(
                            system_port,
                            "input",
                            move |_, bytes, ()| {
                                if let Some(message) = MidiInputMessage::parse(bytes) {
                                    input.send(MidiDestination::Follow, message);
                                }
                            },
                            (),
                        )
                        .map_err(|error| error.to_string())
                });
            match link {
                Ok(link) => {
                    tracing::info!("Connected the MIDI controller {name}");
                    self.refused.remove(id);
                    self.open.push(Connection {
                        port_id: id.to_owned(),
                        port,
                        link: Some(link),
                    });
                    true
                }
                Err(error) => {
                    // Tried again at every scan: another program may let go of it.
                    if self.refused.insert(id.to_owned()) {
                        tracing::warn!("Could not connect the MIDI controller {name}: {error}");
                    }
                    false
                }
            }
        }
    }

    /// `name` without the port numbers ALSA adds, which change each time it is plugged in.
    fn display_name(name: &str, id: &str) -> String {
        name.strip_suffix(id).unwrap_or(name).trim_end().to_owned()
    }

    /// Whether `name` is the port ALSA offers for wiring programs together, which nobody plays.
    fn is_loopback(name: &str) -> bool {
        name.starts_with("Midi Through")
    }

    #[cfg(test)]
    #[allow(clippy::unwrap_used, reason = "tests fail when a port cannot be made")]
    mod tests {
        #[cfg(target_os = "linux")]
        use std::{iter::from_fn, sync::Arc, thread::sleep, time::Duration};

        #[cfg(target_os = "linux")]
        use midir::{MidiOutput, os::unix::VirtualOutput};

        use super::*;
        #[cfg(target_os = "linux")]
        use crate::{
            midi::{MidiInputManager, SevenBit},
            playback_sync::OutputClock,
        };

        #[test]
        fn controllers_keep_their_name_when_plugged_in_again() {
            for id in ["24:0", "28:0"] {
                let name = format!("Keystation:Keystation MIDI 1 {id}");
                assert_eq!(display_name(&name, id), "Keystation:Keystation MIDI 1");
            }
            assert_eq!(display_name("Keystation 49", "port"), "Keystation 49");
        }

        /// Plugs a virtual controller into the system and plays it.
        #[cfg(target_os = "linux")]
        #[test]
        #[ignore = "needs an ALSA sequencer"]
        fn a_controller_plays_from_when_it_is_plugged_in_until_it_is_gone() {
            let manager = MidiInputManager::new(Arc::new(OutputClock::new()));
            let receiver = manager.take_receiver().unwrap();
            let heard = || {
                sleep(Duration::from_millis(100));
                from_fn(|| receiver.try_next())
                    .map(|event| event.message)
                    .collect::<Vec<_>>()
            };
            let listed = || {
                manager.scan_controllers();
                manager
                    .controllers()
                    .list()
                    .into_iter()
                    .find(|controller| controller.name.contains("Test Keys"))
                    .map(|controller| (controller.name, controller.enabled, controller.connected))
            };
            assert_eq!(listed(), None);

            let output = MidiOutput::new("Test Keys").unwrap();
            let mut keys = output.create_virtual("Test Keys").unwrap();
            let (name, enabled, connected) = listed().unwrap();
            assert!(enabled && connected);
            let note_on = MidiInputMessage::NoteOn {
                key: SevenBit::new(60),
                velocity: SevenBit::new(90),
            };
            keys.send(&[0x93, 60, 90]).unwrap();
            assert_eq!(heard(), [note_on]);

            // Turning it off lets go of what it holds.
            manager.controllers().set_disabled([name.clone()]);
            assert_eq!(listed(), Some((name.clone(), false, false)));
            keys.send(&[0x93, 62, 90]).unwrap();
            assert_eq!(heard(), [MidiInputMessage::ReleaseAll]);

            manager.controllers().set_disabled([]);
            assert_eq!(listed(), Some((name, true, true)));
            drop(keys);
            assert_eq!(listed(), None);
            assert_eq!(heard(), [MidiInputMessage::ReleaseAll]);
        }
    }
}

/// Hardware controllers are supported on Linux and Windows only.
#[cfg(not(any(target_os = "linux", target_os = "windows")))]
mod system {
    use std::collections::HashSet;

    use super::{MidiControllerInfo, MidiInputPort};

    #[derive(Default)]
    pub(super) struct Connections;

    impl Connections {
        pub(super) fn update(
            &mut self,
            _disabled: &HashSet<String>,
            _port: impl Fn(u32) -> MidiInputPort,
        ) -> Vec<MidiControllerInfo> {
            Vec::new()
        }
    }
}
