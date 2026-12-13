/// Semitones in an octave.
pub const SEMITONES_PER_OCTAVE: u8 = 12;

/// Represent Base Note Key: one of the twelve pitch classes, from C to B.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum NoteKey {
    #[default]
    C,
    CSharp,
    D,
    DSharp,
    E,
    F,
    FSharp,
    G,
    GSharp,
    A,
    ASharp,
    B,
}

impl NoteKey {
    /// Every key, in pitch-class order from C to B.
    pub const ALL: [Self; 12] = [
        Self::C,
        Self::CSharp,
        Self::D,
        Self::DSharp,
        Self::E,
        Self::F,
        Self::FSharp,
        Self::G,
        Self::GSharp,
        Self::A,
        Self::ASharp,
        Self::B,
    ];

    /// Pitch class of the key: `0` for C through `11` for B.
    pub const fn pitch_class(self) -> u8 {
        match self {
            Self::C => 0,
            Self::CSharp => 1,
            Self::D => 2,
            Self::DSharp => 3,
            Self::E => 4,
            Self::F => 5,
            Self::FSharp => 6,
            Self::G => 7,
            Self::GSharp => 8,
            Self::A => 9,
            Self::ASharp => 10,
            Self::B => 11,
        }
    }

    /// The key of pitch class `pitch_class`, or `None` when it is not below 12.
    pub const fn from_pitch_class(pitch_class: u8) -> Option<Self> {
        Some(match pitch_class {
            0 => Self::C,
            1 => Self::CSharp,
            2 => Self::D,
            3 => Self::DSharp,
            4 => Self::E,
            5 => Self::F,
            6 => Self::FSharp,
            7 => Self::G,
            8 => Self::GSharp,
            9 => Self::A,
            10 => Self::ASharp,
            11 => Self::B,
            _ => return None,
        })
    }

    /// The key a MIDI note sounds, ignoring its octave.
    pub const fn from_midi_key(midi_key: u8) -> Self {
        match Self::from_pitch_class(midi_key % SEMITONES_PER_OCTAVE) {
            Some(key) => key,
            None => Self::C,
        }
    }

    /// The key `semitones` above this one, wrapping around the octave.
    pub const fn transposed(self, semitones: u8) -> Self {
        // Both terms are below 12, so the sum cannot wrap.
        let pitch_class = self
            .pitch_class()
            .wrapping_add(semitones % SEMITONES_PER_OCTAVE)
            % SEMITONES_PER_OCTAVE;
        match Self::from_pitch_class(pitch_class) {
            Some(key) => key,
            None => self,
        }
    }

    /// Semitones from this key up to `other`, from 0 to 11.
    pub const fn semitones_up_to(self, other: Self) -> u8 {
        // other + 12 - self stays within 1..=23.
        other
            .pitch_class()
            .wrapping_add(SEMITONES_PER_OCTAVE)
            .wrapping_sub(self.pitch_class())
            % SEMITONES_PER_OCTAVE
    }

    /// MIDI key of this key in scientific pitch `octave`, where C4 is 60 and C-1 is 0, or `None`
    /// outside the MIDI range.
    pub fn to_value(self, octave: i8) -> Option<u8> {
        let octave_start = i16::from(octave)
            .checked_add(1)?
            .checked_mul(i16::from(SEMITONES_PER_OCTAVE))?;
        let key = octave_start.checked_add(i16::from(self.pitch_class()))?;
        u8::try_from(key).ok().filter(|key| *key <= 127)
    }
}

/// A set of pitch classes, one bit per pitch class from C (bit 0) to B (bit 11).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct PitchClassSet(u16);

impl PitchClassSet {
    /// The set without any pitch class.
    pub const EMPTY: Self = Self(0);

    /// This set with `key` added.
    pub const fn with(self, key: NoteKey) -> Self {
        Self(self.0 | (1 << key.pitch_class()))
    }

    /// Whether `key` is in the set.
    pub const fn contains(self, key: NoteKey) -> bool {
        self.0 & (1 << key.pitch_class()) != 0
    }

    /// Whether the pitch class of `midi_key` is in the set.
    pub const fn contains_midi_key(self, midi_key: u8) -> bool {
        self.contains(NoteKey::from_midi_key(midi_key))
    }

    /// Number of pitch classes in the set.
    pub const fn len(self) -> u32 {
        self.0.count_ones()
    }

    /// Whether the set has no pitch class.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The set as a bit mask: bit `n` is pitch class `n`.
    pub const fn bits(self) -> u16 {
        self.0
    }
}

/// The steps of a scale: semitone offsets from its root within one octave.
///
/// The offsets start at 0 (the root), rise strictly, and stay below 12, so a scale has from 1 to
/// 12 notes. [`ScaleIntervals::new`] checks this; scales build their intervals in a `const` item,
/// so a malformed scale fails to compile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ScaleIntervals(&'static [u8]);

impl ScaleIntervals {
    /// Intervals from `offsets`. Use it in a `const` item, where invalid offsets stop the build.
    pub const fn new(offsets: &'static [u8]) -> Self {
        assert!(
            Self::is_valid(offsets),
            "scale offsets must start at 0, rise strictly, and stay below 12"
        );
        Self(offsets)
    }

    const fn is_valid(offsets: &[u8]) -> bool {
        let [0, rest @ ..] = offsets else {
            return false;
        };
        let mut previous = 0;
        let mut rest = rest;
        while let [next, tail @ ..] = rest {
            if *next <= previous || *next >= SEMITONES_PER_OCTAVE {
                return false;
            }
            previous = *next;
            rest = tail;
        }
        true
    }

    /// The offsets, root first.
    pub const fn offsets(self) -> &'static [u8] {
        self.0
    }

    /// Number of notes in one octave of the scale.
    pub const fn note_count(self) -> usize {
        self.0.len()
    }
}

/// Define how musical scales are arranged.
///
/// A scale is a set of steps above a root within one octave, with any number of notes: five for
/// a pentatonic scale, seven for the church modes, twelve for the chromatic scale. Each scale is
/// a unit type in its own file under `scales/`, listed in [`super::scales::ALL`].
pub trait MusicalScale: std::fmt::Debug + Send + Sync {
    /// Stable identifier, used to choose the scale across the FFI.
    fn id(&self) -> &'static str;

    /// Id of the message that names the scale in the user interface.
    fn message_id(&self) -> &'static str;

    /// Semitone offsets of the scale's notes above its root.
    fn intervals(&self) -> ScaleIntervals;

    /// Number of notes in one octave of the scale.
    fn note_count(&self) -> usize {
        self.intervals().note_count()
    }

    /// Pitch classes of the scale built on `root`.
    fn pitch_classes(&self, root: NoteKey) -> PitchClassSet {
        self.intervals()
            .offsets()
            .iter()
            .fold(PitchClassSet::EMPTY, |set, offset| {
                set.with(root.transposed(*offset))
            })
    }

    /// Scale degree of `midi_key` in the scale built on `root`, `0` for the root, or `None` when
    /// the note is outside the scale.
    fn degree_of(&self, root: NoteKey, midi_key: u8) -> Option<usize> {
        let offset = root.semitones_up_to(NoteKey::from_midi_key(midi_key));
        self.intervals()
            .offsets()
            .iter()
            .position(|step| *step == offset)
    }
}
