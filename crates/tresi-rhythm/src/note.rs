//! Les notes et la boucle finale.

use crate::style::Style;
use tresi_session::drums::Drums;
use tresi_session::groove::Groove;

/// Une piste de rythme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TrackKey {
    /// Grosse caisse.
    Kick,
    /// Clap (trap et rage).
    Clap,
    /// Caisse claire.
    Snare,
    /// Charleston fermée.
    Hat,
    /// Charleston ouverte (trap et rage).
    OpenHat,
    /// Percussion dont aucune source ne dit le nom (les anciens moteurs y mettent aussi shakers, voix et effets :
    /// `docs/rythmes/PERCUSSIONS.md`).
    Perc,
    /// 808 (les styles de `world` y mettent aussi leur basse et leur log drum : `Style::bass_name` dit laquelle).
    Bass808,
    /// Rim (cercle de la caisse claire).
    Rim,
    /// Shaker.
    Shaker,
    /// Congas, bongos ou tambours aigus.
    Conga,
    /// Toms ou tambours graves (tambora, dhol grave).
    Tom,
    /// Cloche (cowbell, güira, cloche du kompa).
    Cowbell,
    /// Basse jouée ou de synthé, qui n'est pas une 808 (moteur unique).
    Bass,
    /// Log drum de l'amapiano (moteur unique).
    LogDrum,
    /// Claquement de doigts (snap).
    Snap,
    /// Timbales (timbal).
    Timbal,
    /// Bongos.
    Bongo,
    /// Triangle.
    Triangle,
    /// Tambourin.
    Tambourine,
    /// Cymbale frappée (crash).
    Crash,
    /// Coup de pied sourd (stomp).
    Stomp,
    /// Voix courte jouée comme une percussion.
    Voice,
    /// Effet (impact).
    Fx,
}

impl TrackKey {
    /// Toutes les pistes.
    pub const ALL: [Self; 23] = [
        Self::Kick,
        Self::Clap,
        Self::Snare,
        Self::Hat,
        Self::OpenHat,
        Self::Perc,
        Self::Bass808,
        Self::Rim,
        Self::Shaker,
        Self::Conga,
        Self::Tom,
        Self::Cowbell,
        Self::Bass,
        Self::LogDrum,
        Self::Snap,
        Self::Timbal,
        Self::Bongo,
        Self::Triangle,
        Self::Tambourine,
        Self::Crash,
        Self::Stomp,
        Self::Voice,
        Self::Fx,
    ];

    /// Clé de la piste dans les codes et les fichiers (`kick`, `openhat`, `bass808`…).
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Kick => "kick",
            Self::Clap => "clap",
            Self::Snare => "snare",
            Self::Hat => "hat",
            Self::OpenHat => "openhat",
            Self::Perc => "perc",
            Self::Bass808 => "bass808",
            Self::Rim => "rim",
            Self::Shaker => "shaker",
            Self::Conga => "conga",
            Self::Tom => "tom",
            Self::Cowbell => "cowbell",
            Self::Bass => "bass",
            Self::LogDrum => "logdrum",
            Self::Snap => "snap",
            Self::Timbal => "timbal",
            Self::Bongo => "bongo",
            Self::Triangle => "triangle",
            Self::Tambourine => "tambourine",
            Self::Crash => "crash",
            Self::Stomp => "stomp",
            Self::Voice => "voice",
            Self::Fx => "fx",
        }
    }

    /// Vrai pour une piste grave : 808, basse ou log drum. Une boucle en a une au plus.
    #[must_use]
    pub const fn is_low(self) -> bool {
        matches!(self, Self::Bass808 | Self::Bass | Self::LogDrum)
    }

    /// La piste d'une clé.
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.id() == id)
    }
}

/// Une note de la boucle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    /// Départ, en ticks (480 par noire).
    pub start_tick: u32,
    /// Durée, en ticks (au moins 10).
    pub duration_ticks: u32,
    /// Hauteur MIDI (60 pour un son de batterie).
    pub midi: i32,
    /// Vélocité, de 1 à 127.
    pub velocity: u8,
    /// Charleston ouverte (boom bap et trap).
    pub open: bool,
    /// 808 : la hauteur d'où la note glisse jusqu'à la sienne.
    pub glide_from: Option<i32>,
}

/// Champs propres à un style dans la boucle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extras {
    /// Drill : la snare de la 2e mesure tombe sur le 4.
    Drill {
        /// Mesures où la caisse claire saute un temps (`snareSkip`).
        snare_skip: bool,
    },
    /// Boom bap : le swing des croches, en %.
    BoomBap {
        /// Swing des doubles croches, de 0 à 1 (`swing`).
        swing: u32,
    },
    /// Trap : rien de plus.
    Trap,
    /// Hood trap : rien de plus.
    HoodTrap,
    /// Super trap : rien de plus.
    SuperTrap,
    /// Un style du moteur commun, ou d'une fiche du moteur unique : rien de plus.
    World,
    /// Rage : la manière de jouer la charleston (0, 1 ou 2).
    Rage {
        /// Façon de jouer le charleston (`hatMode`).
        hat_mode: i32,
    },
}

/// Une boucle de 8 mesures.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rhythm {
    /// Le style.
    pub style: Style,
    /// La version du moteur qui a joué la boucle.
    pub engine_version: u32,
    /// La graine.
    pub seed: u64,
    /// Le tempo, en BPM.
    pub tempo: u32,
    /// L'énergie, de 0 à 100.
    pub energy: u32,
    /// La tonalité, de 0 (do) à 11.
    pub key: u32,
    /// Le groove commun que la mélodie lira aussi (tempo, ressenti, swing, longueur).
    pub groove: Groove,
    /// Le nombre de mesures (8).
    pub bars: u32,
    /// Ticks par noire (480).
    pub ppq: u32,
    /// Longueur de la boucle, en ticks.
    pub loop_ticks: u32,
    /// Les champs propres au style.
    pub extras: Extras,
    /// Les pistes, dans l'ordre du style.
    pub tracks: Vec<(TrackKey, Vec<Note>)>,
}

impl Rhythm {
    /// Les notes d'une piste, si le style l'a.
    #[must_use]
    pub fn track(&self, key: TrackKey) -> Option<&[Note]> {
        self.tracks
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, notes)| notes.as_slice())
    }

    /// Les notes de la piste grave, 808, basse ou log drum ; vide si la boucle n'en a pas.
    #[must_use]
    pub fn low(&self) -> &[Note] {
        let low = self.tracks.iter().find(|(k, _)| k.is_low());
        low.map_or(&[], |(_, notes)| notes)
    }

    /// Ce que la mélodie entend de la boucle : ses kicks, et ses coups de snare et de clap.
    #[must_use]
    pub fn drums(&self) -> Drums {
        let starts = |keys: &[TrackKey]| -> Vec<u32> {
            keys.iter()
                .filter_map(|&k| self.track(k))
                .flatten()
                .map(|n| n.start_tick)
                .collect()
        };
        Drums::from_ticks(starts(&[TrackKey::Kick]), starts(&[TrackKey::Snare, TrackKey::Clap]))
    }
}

#[cfg(test)]
mod tests {
    use super::TrackKey::{self, Bass, Bass808, LogDrum};

    #[test]
    fn three_tracks_are_low_and_every_track_has_its_own_id() {
        let low: Vec<TrackKey> = TrackKey::ALL.into_iter().filter(|k| k.is_low()).collect();
        assert_eq!(low, [Bass808, Bass, LogDrum]);
        for key in TrackKey::ALL {
            assert_eq!(TrackKey::from_id(key.id()), Some(key));
        }
    }
}
