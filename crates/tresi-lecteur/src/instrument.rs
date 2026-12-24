//! Les instruments de FL Studio (`Packs/Instruments`) : un dossier d'échantillons d'un même instrument, chacun sur sa
//! note, mesurée sur le son (les fichiers ne la disent pas). Une note jouée prend l'échantillon le plus proche.

use std::path::Path;
use std::sync::Arc;

use crate::kind::Timbre;
use crate::library::{self, Sample};

/// Les instruments qu'on peut choisir, sous `Packs/Instruments` : ceux qui se lisent et dont les notes se mesurent
/// (vérifié le 2026-12-24 ; `Keyboard/Electric`, `Keyboard/Rhodes` et les chœurs ne se décodent pas). Le premier
/// piano se charge en 1,5 s ; les deux suivants, plus fournis, en 7 s.
pub const CHOICES: &[&str] = &[
    "Keyboard/Grand",
    "Keyboard/Stage Grand",
    "Keyboard/Close Grand",
    "Orchestral/Strings Section",
    "Orchestral/Strings Solo",
    "Orchestral/Brass Section",
    "Orchestral/Woodwind Section",
    "Guitar/Jazz",
    "Guitar/Classical Acoustic",
    "Guitar/Strat Mute",
    "Guitar/Picked Humb",
    "Bass/Acoustic",
    "Bass/Classic 80",
];

/// L'instrument d'office d'un timbre : son rang dans [`CHOICES`].
pub const fn default_for(timbre: Timbre) -> usize {
    match timbre {
        Timbre::Keys => 0,
        Timbre::Pluck => 9,
        Timbre::Pad => 3,
        Timbre::Bass => 11,
    }
}

/// Un instrument chargé : ses échantillons et leur note, triés par note.
#[derive(Debug)]
pub struct Instrument {
    pub name: String,
    zones: Vec<(u8, Arc<Sample>)>,
}

impl Instrument {
    /// Charge le dossier `folder` de `Packs/Instruments` ; rien si aucun échantillon n'a de note mesurable.
    pub fn load(packs: &Path, folder: &str) -> Option<Self> {
        let mut files = Vec::new();
        library::wavs(&packs.join("Instruments").join(folder), &mut files);
        let mut zones: Vec<(u8, Arc<Sample>)> = files
            .iter()
            .filter_map(|f| library::load(f).ok())
            .filter_map(|s| crate::pitch::key(&s.data, s.rate).map(|k| (k, Arc::new(s))))
            .collect();
        zones.sort_by_key(|z| z.0);
        zones.dedup_by_key(|z| z.0);
        (!zones.is_empty()).then(|| Self {
            name: folder.replace('/', " · "),
            zones,
        })
    }

    /// L'échantillon le plus proche de `key`, et sa note.
    pub fn zone(&self, key: u8) -> Option<(u8, &Sample)> {
        self.zones
            .iter()
            .min_by_key(|z| z.0.abs_diff(key))
            .map(|(k, s)| (*k, s.as_ref()))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::{CHOICES, Instrument, default_for};
    use crate::kind::Timbre;
    use crate::library::Sample;

    #[test]
    fn a_note_takes_the_nearest_sample() {
        let s = |root| {
            Arc::new(Sample {
                name: String::new(),
                data: vec![0.0],
                rate: 1,
                root,
            })
        };
        let piano = Instrument {
            name: "piano".into(),
            zones: vec![(48, s(48)), (60, s(60)), (72, s(72))],
        };
        assert_eq!(piano.zone(62).map(|z| z.0), Some(60));
        assert_eq!(piano.zone(70).map(|z| z.0), Some(72));
        assert_eq!(piano.zone(20).map(|z| z.0), Some(48));
    }

    #[test]
    fn every_timbre_has_an_instrument() {
        for t in [Timbre::Keys, Timbre::Pluck, Timbre::Pad, Timbre::Bass] {
            assert!(default_for(t) < CHOICES.len());
        }
    }
}
