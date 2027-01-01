//! Names of a plugin's choices as the interface shows them.

use karbeat_plugin_api::prelude::*;

/// Readable name of an enum variant, such as `Basic Shapes` for `BasicShapes`.
pub fn label(variant: &str) -> String {
    let short = match variant {
        "Lp12" => "Low 12",
        "Lp24" => "Low 24",
        "Hp12" => "High 12",
        "Hp24" => "High 24",
        "Bp12" => "Band 12",
        "Bp24" => "Band 24",
        "SampleAndHold" => "Sample & Hold",
        "FormantWarp" => "Formant",
        "X2" => "2x",
        "X4" => "4x",
        "X8" => "8x",
        "UpDown" => "Up-Down",
        "Filter1" => "1",
        "Filter2" => "2",
        "EightBars" => "8 bars",
        "FourBars" => "4 bars",
        "TwoBars" => "2 bars",
        "Bar" => "1 bar",
        "Half" => "1/2",
        "HalfTriplet" => "1/2T",
        "DottedQuarter" => "1/4.",
        "Quarter" => "1/4",
        "QuarterTriplet" => "1/4T",
        "DottedEighth" => "1/8.",
        "Eighth" => "1/8",
        "EighthTriplet" => "1/8T",
        "DottedSixteenth" => "1/16.",
        "Sixteenth" => "1/16",
        "SixteenthTriplet" => "1/16T",
        "ThirtySecond" => "1/32",
        "SixtyFourth" => "1/64",
        _ => return spaced(variant),
    };
    short.to_owned()
}

/// Gives the choices of every parameter their readable names.
pub fn with_labels(mut specs: Vec<ParameterSpec>) -> Vec<ParameterSpec> {
    for choice in specs.iter_mut().flat_map(|spec| &mut spec.choices) {
        *choice = label(choice);
    }
    specs
}

/// Puts spaces before the capitals and numbers inside a name.
fn spaced(variant: &str) -> String {
    let mut text = String::with_capacity(variant.len().saturating_add(4));
    let mut last = None;
    for character in variant.chars() {
        let starts_word = last.is_some_and(|last: char| {
            character.is_uppercase() || character.is_ascii_digit() != last.is_ascii_digit()
        });
        if starts_word {
            text.push(' ');
        }
        text.push(character);
        last = Some(character);
    }
    text.replace("Lfo", "LFO")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variants_become_words() {
        assert_eq!(label("BasicShapes"), "Basic Shapes");
        assert_eq!(label("Lfo2Y"), "LFO 2 Y");
        assert_eq!(label("Envelope1"), "Envelope 1");
        assert_eq!(label("Saw"), "Saw");
        assert_eq!(label("Hp24"), "High 24");
        assert_eq!(label("DottedEighth"), "1/8.");
    }
}
