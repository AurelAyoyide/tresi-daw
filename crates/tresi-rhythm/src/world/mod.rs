//! Le moteur commun des styles du catalogue (`docs/rythmes/CATALOGUE.md`) : chaque style est une fiche (`Spec`) de
//! poids par double croche, de remplissages et de basse, jouée par le même moteur. Un style s'ajoute en écrivant sa
//! fiche et sa ligne dans `TABLE`, sans toucher aux six premiers moteurs.
//!
//! Aucun de ces styles n'est validé à l'écoute : tous sont PAS FINIS.

mod bass;
mod data;
mod fill;
mod meta;
mod play;
pub mod spec;
mod table;

use tresi_session::groove::{Groove, Meter, Swing, Tempo};

use crate::draft::Draft;
use crate::note::{Extras, Rhythm, TrackKey};
use crate::settings::Settings;
use crate::style::Style;
use crate::styles::common::{BARS, rhythm, stream};
use crate::ticks::{straight, swung};

pub use meta::Meta;

/// Un style du moteur commun : sa place dans la table des fiches.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct World(usize);

impl World {
    /// Le nombre de styles du moteur commun.
    pub const COUNT: usize = table::TABLE.len();

    /// Le style numéro `i` de la table.
    ///
    /// # Panics
    ///
    /// Si `i` est hors de la table.
    #[must_use]
    pub const fn nth(i: usize) -> Self {
        assert!(i < Self::COUNT, "style hors de la table");
        Self(i)
    }

    /// Sa fiche d'identité.
    #[must_use]
    pub const fn meta(self) -> &'static Meta {
        table::TABLE[self.0]
    }
}

/// Les pistes en pas : la batterie de la fiche, puis la basse posée sur ses kicks.
fn drafts(spec: &spec::Spec, settings: &Settings) -> Vec<(TrackKey, Vec<Draft>)> {
    let e = settings.e();
    let mut tracks: Vec<(TrackKey, Vec<Draft>)> = Vec::new();
    for (i, part) in spec.parts.iter().enumerate() {
        let mut rng = stream(settings, 0x5700 + u32::try_from(i).unwrap_or_default());
        tracks.push((part.key, play::track(&mut rng, part, e)));
    }
    if spec.bass != spec::Bass::None {
        let kicks = tracks
            .iter()
            .find(|(k, _)| *k == TrackKey::Kick)
            .map_or_default(|(_, n)| n.clone());
        let mut rng = stream(settings, 0x57ba);
        let line = bass::line(&mut rng, spec, &kicks, settings.root(), e);
        tracks.push((TrackKey::Bass808, line));
    }
    tracks
}

/// La boucle d'un style du moteur commun.
///
/// # Panics
///
/// Jamais : le tempo est validé dans la plage du style, et le swing des fiches est entre 50 et 75 (test).
#[must_use]
pub fn generate(world: World, settings: &Settings) -> Rhythm {
    let meta = world.meta();
    let spec = meta.spec(settings.version);
    let swing = Swing::new(spec.swing).expect("swing de la fiche entre 50 et 75");
    let tempo = Tempo::new(settings.tempo).expect("tempo validé");
    let bars = tresi_core::convert::narrow(BARS);
    let groove = Groove::new(tempo, Meter::FOUR_FOUR, meta.feel, swing, bars).expect("8 mesures");
    let tick = |n| {
        if spec.swing == 50 {
            straight(n)
        } else {
            swung(n, groove)
        }
    };
    let tracks = drafts(spec, settings).into_iter().map(|(k, n)| (k, tick(n))).collect();
    rhythm(Style::World(world), settings, groove, Extras::World, tracks)
}
