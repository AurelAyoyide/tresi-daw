//! Les noms des pistes et des fichiers exportés (`trackName`, `rhythmFileName`).

use crate::note::{Rhythm, TrackKey};
use crate::style::Style;

/// Nom affiché d'une piste dans ce style.
#[must_use]
pub const fn track_name(style: Style, key: TrackKey) -> &'static str {
    match key {
        TrackKey::Kick => "Kick",
        TrackKey::Clap => "Clap",
        TrackKey::Snare => "Snare",
        TrackKey::Hat => "Hi-hat",
        TrackKey::OpenHat => "Open hat",
        TrackKey::Perc => style.perc_name(),
        TrackKey::Bass808 => style.bass_name(),
        TrackKey::Rim => "Rim",
        TrackKey::Shaker => "Shaker",
        TrackKey::Conga => "Conga",
        TrackKey::Tom => "Tom",
        TrackKey::Cowbell => "Cowbell",
    }
}

/// Nom du fichier MIDI : `tresi-<style>-<graine>-<tempo>bpm[-<piste>].mid`.
#[must_use]
pub fn rhythm_file_name(rhythm: &Rhythm, key: Option<TrackKey>) -> String {
    let part = key.map_or_else(String::new, |k| {
        let name: String = track_name(rhythm.style, k)
            .to_lowercase()
            .chars()
            .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
            .collect();
        format!("-{name}")
    });
    format!(
        "tresi-{}-{}-{}bpm{part}.mid",
        rhythm.style.file(),
        rhythm.seed,
        rhythm.tempo
    )
}
