//! Les pistes de chaque style et de chaque version, dans l'ordre de l'export.

use crate::note::TrackKey;

/// Cinq pistes : UK drill et boom bap.
pub const FIVE_TRACKS: &[TrackKey] = &[
    TrackKey::Kick,
    TrackKey::Snare,
    TrackKey::Hat,
    TrackKey::Perc,
    TrackKey::Bass808,
];
/// Le hood trap 1. Le 2 ajoute un clap, le 3 ne garde que le rebond, le 4 ajoute une couche douce (sur le clap),
/// des charlestons et des effets (sur la perc).
pub const HOOD_TRACKS: &[TrackKey] = &[
    TrackKey::Kick,
    TrackKey::Snare,
    TrackKey::Hat,
    TrackKey::OpenHat,
    TrackKey::Bass808,
];
/// Le hood trap 2.
pub const HOOD2_TRACKS: &[TrackKey] = &[
    TrackKey::Kick,
    TrackKey::Clap,
    TrackKey::Snare,
    TrackKey::Hat,
    TrackKey::OpenHat,
    TrackKey::Bass808,
];
/// Le hood trap 3.
pub const HOOD3_TRACKS: &[TrackKey] = &[TrackKey::Kick, TrackKey::Snare, TrackKey::Clap, TrackKey::Bass808];
/// Le hood trap 4.
pub const HOOD4_TRACKS: &[TrackKey] = &[
    TrackKey::Kick,
    TrackKey::Snare,
    TrackKey::Clap,
    TrackKey::Hat,
    TrackKey::Perc,
    TrackKey::Bass808,
];
/// Le hood trap 5 ajoute une charleston ouverte.
pub const HOOD5_TRACKS: &[TrackKey] = &[
    TrackKey::Kick,
    TrackKey::Snare,
    TrackKey::Clap,
    TrackKey::Hat,
    TrackKey::OpenHat,
    TrackKey::Perc,
    TrackKey::Bass808,
];
/// Sept pistes : trap, rage et super trap.
pub const SEVEN_TRACKS: &[TrackKey] = &[
    TrackKey::Kick,
    TrackKey::Clap,
    TrackKey::Snare,
    TrackKey::Hat,
    TrackKey::OpenHat,
    TrackKey::Perc,
    TrackKey::Bass808,
];
