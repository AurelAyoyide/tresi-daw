//! Le moteur commun des styles du catalogue (`docs/rythmes/CATALOGUE.md`) : chaque style est une fiche (`Spec`) de
//! poids par double croche, de remplissages et de basse, jouée par le même moteur. Un style s'ajoute en écrivant sa
//! fiche et sa ligne dans `TABLE`, sans toucher aux six premiers moteurs. Une version peut tenir plusieurs modèles
//! (`model.rs`), chacun calé sur un vrai morceau ; chaque boucle en tire un.
//!
//! Un style est PAS FINI tant que l'utilisateur ne l'a pas validé à l'écoute (`Meta::validated_on`) ; le bouyon, le shatta et les dancehalls écoutés le sont.

mod bass;
mod data;
mod fill;
pub mod form;
mod meta;
pub mod mix;
pub mod model;
mod phrase;
mod play;
pub mod recipe;
pub mod recipes;
pub mod shaped;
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
pub(crate) use meta::is_retired;

use crate::names::same_text;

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

    /// Le style de préfixe `id`, connu à la compilation.
    ///
    /// # Panics
    ///
    /// Si aucun style n'a ce préfixe.
    #[must_use]
    pub const fn named(id: &str) -> Self {
        let mut i = 0;
        while !same_text(table::TABLE[i].id, id) {
            i += 1;
        }
        Self(i)
    }

    /// Sa fiche d'identité.
    #[must_use]
    pub const fn meta(self) -> &'static Meta {
        table::TABLE[self.0]
    }
}

/// Les coups d'une piste.
fn steps_of(tracks: &[(TrackKey, Vec<Draft>)], key: TrackKey) -> Vec<f64> {
    tracks
        .iter()
        .filter(|(k, _)| *k == key)
        .flat_map(|(_, notes)| notes.iter().map(|d| d.step))
        .collect()
}

/// Une charleston ne joue pas fermée et ouverte à la fois : la fermée se tait là où l'ouverte joue, sauf si un
/// roulement part de là (des coups hors de la grille dans la double croche qui suit) ; l'ouverte cède alors.
fn choke(tracks: &mut [(TrackKey, Vec<Draft>)]) {
    let hats = steps_of(tracks, TrackKey::Hat);
    let rolls = |o: f64| hats.iter().any(|&h| h > o && h < o + 1.0 && h.fract() != 0.0);
    let open: Vec<f64> = steps_of(tracks, TrackKey::OpenHat)
        .into_iter()
        .filter(|&o| !rolls(o))
        .collect();
    for (key, notes) in tracks.iter_mut() {
        match key {
            TrackKey::Hat => notes.retain(|d| !open.iter().any(|&o| (o - d.step).abs() < 0.5)),
            TrackKey::OpenHat => notes.retain(|d| open.iter().any(|&o| (o - d.step).abs() < 0.5)),
            _ => {}
        }
    }
}

/// La batterie d'une boucle avant d'être jouée : les pistes d'une fiche ou d'une recette, ou une boucle en sections.
enum Kit {
    /// Les mêmes pistes d'un bout à l'autre, variées cellule par cellule.
    Parts(Vec<spec::Part>),
    /// Des sections (`form.rs`) déjà jouées, et leur ordre.
    Shaped(Vec<(TrackKey, Vec<Draft>)>, play::Order),
}

/// Les pistes en pas : la batterie, puis la basse posée sur ses kicks.
fn drafts(spec: &spec::Spec, kit: &Kit, settings: &Settings) -> Vec<(TrackKey, Vec<Draft>)> {
    let e = settings.e();
    let (mut tracks, order, tune) = match kit {
        Kit::Shaped(tracks, order) => (tracks.clone(), *order, bass::Form::Answered(*order)),
        Kit::Parts(parts) => {
            let order = play::order(&mut stream(settings, 0x570f));
            let played = parts.iter().enumerate().map(|(i, part)| {
                let mut rng = stream(settings, 0x5700 + u32::try_from(i).unwrap_or_default());
                (part.key, play::track(&mut rng, part, e, order))
            });
            (played.collect(), order, bass::Form::Repeated)
        }
    };
    choke(&mut tracks);
    if spec.bass != spec::Bass::None {
        let kicks = tracks
            .iter()
            .find(|(k, _)| *k == TrackKey::Kick)
            .map_or_default(|(_, n)| n.clone());
        let mut rng = stream(settings, 0x57ba);
        let line = bass::line(&mut rng, spec, &kicks, settings.root(), e, order, tune);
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
    let picked = model::pick(meta, settings);
    let mixed = mix::mix(mix::sources(meta, settings.version), settings);
    let (kit, spec) = match (recipe::of(meta, settings.version), mixed) {
        (Some(recipe), _) => {
            let (kit, low) = if let Some(moving) = shaped::of(meta, settings.version) {
                let made = phrase::compose(recipe, moving, settings);
                (Kit::Shaped(made.tracks, made.order), made.low)
            } else {
                let (parts, low) = recipe.compose(settings);
                (Kit::Parts(parts), low)
            };
            (kit, spec::Spec { bass: low, ..*picked })
        }
        (None, Some((parts, source))) => (Kit::Parts(parts), *source),
        (None, None) => (Kit::Parts(picked.parts.to_vec()), *picked),
    };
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
    let tracks = drafts(&spec, &kit, settings)
        .into_iter()
        .map(|(k, n)| (k, tick(n)))
        .collect();
    rhythm(Style::World(world), settings, groove, Extras::World, tracks)
}
