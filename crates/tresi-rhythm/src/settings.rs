//! Les réglages d'une boucle et leur validation.

use tresi_core::rng::Seed;

use crate::error::RhythmError;
use crate::style::Style;

/// Réglages validés : graine, tempo, énergie, tonalité et version du moteur qui joue la boucle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Settings {
    /// La graine (0 à 2^53 − 1).
    pub seed: Seed,
    /// Le tempo, dans la plage du style.
    pub tempo: u32,
    /// L'énergie, de 0 à 100.
    pub energy: u32,
    /// La tonalité, de 0 (do) à 11.
    pub key: u32,
    /// La version du moteur (une drill 1 joue comme la drill 2 : même batterie, seul le glissé avait changé).
    pub version: u32,
}

/// Les nombres d'un code, avant validation (graine et version déjà lues en entiers).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RawSettings {
    /// Version écrite dans le code (`None` si elle ne tient pas sur 32 bits).
    pub version: Option<u32>,
    /// Graine écrite dans le code.
    pub seed: u64,
    /// Tempo.
    pub tempo: u32,
    /// Énergie.
    pub energy: u32,
    /// Tonalité.
    pub key: u32,
}

impl Settings {
    /// Valide les réglages pour ce style, dans cet ordre (il fixe l'erreur rendue) : version, graine, tempo, énergie, tonalité.
    ///
    /// # Errors
    ///
    /// La première règle que les réglages ne respectent pas.
    pub fn validate(style: Style, raw: RawSettings) -> Result<Self, RhythmError> {
        let version = raw
            .version
            .filter(|v| style.accepted_versions().contains(v))
            .ok_or(RhythmError::UnknownVersion)?;
        let seed = Seed::new(raw.seed).ok_or(RhythmError::InvalidSeed)?;
        let range = style.tempo();
        if !(range.min..=range.max).contains(&raw.tempo) {
            return Err(RhythmError::InvalidTempo {
                style: style.label(),
                min: range.min,
                max: range.max,
            });
        }
        if raw.energy > 100 {
            return Err(RhythmError::InvalidEnergy);
        }
        if raw.key > 11 {
            return Err(RhythmError::InvalidKey);
        }
        // Une drill 1 se joue et se réécrit en drill 2 (elles ne diffèrent que par le glissé, refait en drill 2).
        let version = if style == Style::UkDrill && version == 1 {
            2
        } else {
            version
        };
        Ok(Self {
            seed,
            tempo: raw.tempo,
            energy: raw.energy,
            key: raw.key,
            version,
        })
    }

    /// L'énergie de 0 à 1 (`energy / 100`).
    #[must_use]
    pub fn e(&self) -> f64 {
        f64::from(self.energy) / 100.0
    }

    /// La fondamentale de la basse : C5 décalé de la tonalité, vers le bas au-delà de fa (`60 + key` ou `48 + key`).
    #[must_use]
    pub fn root(&self) -> i32 {
        let key: i32 = tresi_core::convert::narrow(self.key);
        tresi_core::time::ONE_SHOT_NOTE + if key <= 5 { key } else { key - 12 }
    }
}

#[cfg(test)]
mod tests {
    use super::{RawSettings, Settings};
    use crate::{error::RhythmError, style::Style};

    const RAW: RawSettings = RawSettings {
        version: Some(2),
        seed: 1,
        tempo: 140,
        energy: 50,
        key: 0,
    };

    #[test]
    fn order_of_checks() {
        let bad = RawSettings {
            version: Some(9),
            seed: u64::MAX,
            ..RAW
        };
        assert_eq!(
            Settings::validate(Style::UkDrill, bad),
            Err(RhythmError::UnknownVersion)
        );
        let bad = RawSettings {
            seed: u64::MAX,
            tempo: 1,
            ..RAW
        };
        assert_eq!(Settings::validate(Style::UkDrill, bad), Err(RhythmError::InvalidSeed));
    }

    #[test]
    fn drill_one_plays_as_drill_two_and_the_others_keep_their_version() {
        let one = RawSettings {
            version: Some(1),
            ..RAW
        };
        assert_eq!(Settings::validate(Style::UkDrill, one).map(|s| s.version), Ok(2));
        for kept in [2, 3] {
            let raw = RawSettings {
                version: Some(kept),
                ..RAW
            };
            assert_eq!(Settings::validate(Style::UkDrill, raw).map(|s| s.version), Ok(kept));
        }
        assert_eq!(
            Settings::validate(Style::BoomBap, RawSettings { tempo: 90, ..one }).map(|s| s.version),
            Ok(1)
        );
    }

    #[test]
    fn root_follows_key() {
        let s = |key| Settings::validate(Style::UkDrill, RawSettings { key, ..RAW }).map(|s| s.root());
        assert_eq!(s(0), Ok(60));
        assert_eq!(s(5), Ok(65));
        assert_eq!(s(6), Ok(54));
    }
}
