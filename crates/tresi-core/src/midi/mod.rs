//! Écriture d'un fichier MIDI standard (SMF) de type 1.

mod event;
mod file;
mod track;
mod varlen;

pub use event::TimedEvent;
pub use file::smf_type1;
pub use track::TrackWriter;
pub use varlen::write_varlen;
