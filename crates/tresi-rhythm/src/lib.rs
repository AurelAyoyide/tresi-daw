//! Moteur de rythme de Tresi, portage exact du moteur JavaScript gelé (`src/rhythm/`).
//!
//! Un code de rythme (`style-version-graine-tempo-énergie-tonalité`) donne toujours la même boucle de 8 mesures et le
//! même fichier MIDI, octet par octet, que le JavaScript.
//!
//! ```
//! let code = tresi_rhythm::parse_code("drill-2-118743-140-50-0")?;
//! let rhythm = tresi_rhythm::generate(&code);
//! let midi = tresi_rhythm::rhythm_midi(&rhythm, None)?;
//! assert_eq!(&midi[..4], b"MThd");
//! # Ok::<(), tresi_rhythm::RhythmError>(())
//! ```

mod code;
mod draft;
mod error;
mod json;
mod maturity;
mod midi;
mod names;
mod note;
mod settings;
mod style;
mod styles;
mod ticks;

pub use code::{RhythmCode, format_code, parse_code};
pub use error::RhythmError;
pub use json::rhythm_json;
pub use maturity::Maturity;
pub use midi::rhythm_midi;
pub use names::{rhythm_file_name, track_name};
pub use note::{Extras, Note, Rhythm, TrackKey};
pub use settings::Settings;
pub use style::Style;

/// La boucle d'un code de rythme valide.
#[must_use]
pub fn generate(code: &RhythmCode) -> Rhythm {
    styles::generate(code.style, &code.settings)
}
