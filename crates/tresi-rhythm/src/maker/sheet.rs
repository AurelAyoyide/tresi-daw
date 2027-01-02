//! La fiche complète d'un style : chaque dimension d'une boucle y est un champ obligatoire, avec sa preuve. Rien n'a de
//! valeur par défaut : oublier une dimension ne compile pas, et une valeur non prouvée se déclare `Proof::Unverified`.

use tresi_session::groove::Meter;

use crate::maker::form::{Ending, Form, Touch};
pub use crate::maker::parts::{
    Answer, Backbeat, Band, Chances, Colour, Family, Forces, Line, Link, Low, Manner, Pitch, Push, Rolls, Rule,
    Skeleton, Sound,
};
use crate::maker::pattern::STEP;
pub use crate::maker::proof::{Known, Proof, known};
use crate::note::TrackKey;
use crate::style::TempoRange;

/// La fiche d'un style.
#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    /// Le préfixe de ses codes.
    pub id: &'static str,
    /// La version que cette fiche joue.
    pub version: u32,
    /// Le jour où l'utilisateur l'a validée à l'écoute. Sans lui, la fiche s'écoute mais n'est pas la version par défaut.
    pub validated_on: Option<&'static str>,
    /// Ses pistes, dans l'ordre de l'export.
    pub tracks: &'static [TrackKey],
    /// Ses sons et leurs preuves.
    pub sounds: &'static [Sound],
    /// Les tempos.
    pub tempo: Known<TempoRange>,
    /// La mesure : 4/4, 6/8…
    pub meter: Known<Meter>,
    /// Le swing, en % (50 : droit).
    pub swing: Known<u32>,
    /// Les petits décalages, en plus du swing ; aucun si tout tombe sur la grille.
    pub push: Known<&'static [Push]>,
    /// La densité de chaque piste.
    pub density: Known<&'static [Band]>,
    /// La grosse caisse.
    pub skeleton: Known<Skeleton>,
    /// La basse.
    pub low: Known<Low>,
    /// Les hauteurs de la basse.
    pub pitch: Known<Pitch>,
    /// Le contretemps.
    pub backbeat: Known<Backbeat>,
    /// Les manières de la charleston.
    pub hats: Known<&'static [Manner]>,
    /// Les roulements.
    pub rolls: Known<Rolls>,
    /// Les sons de couleur.
    pub colours: Known<&'static [Colour]>,
    /// Les liens entre pistes.
    pub links: Known<&'static [Link]>,
    /// Les forces.
    pub forces: Known<&'static [Forces]>,
    /// Les formes permises et leurs poids.
    pub forms: Known<&'static [(Form, f64)]>,
    /// Ce qui change en B et en C.
    pub answer: Known<Answer>,
    /// Les retouches d'une section qui revient.
    pub touches: Known<&'static [(Touch, f64)]>,
    /// Les fins de phrase.
    pub endings: Known<&'static [(Ending, f64)]>,
    /// Ce que l'énergie fait aux chances : le facteur à 0 et à 1.
    pub energy: Known<(f64, f64)>,
    /// La part de batteries différentes exigée sur 1 000 boucles.
    pub variety: Known<f64>,
    /// Les règles propres au style.
    pub rules: Known<&'static [Rule]>,
}

impl Sheet {
    /// Ticks d'une mesure.
    #[must_use]
    pub const fn bar(&self) -> u32 {
        self.meter.value.steps_per_bar() * STEP
    }

    /// Ticks d'un temps : la noire, ou la noire pointée quand les croches vont par trois (6/8, 12/8).
    #[must_use]
    pub const fn beat(&self) -> u32 {
        let meter = self.meter.value;
        let by_three = meter.unit() == 8 && meter.beats().is_multiple_of(3);
        if by_three { 6 * STEP } else { 4 * STEP }
    }

    /// Sa piste grave : 808, basse ou log drum. Sans piste grave, celle de la 808, que rien n'écrit alors (`faults`).
    #[must_use]
    pub fn low_key(&self) -> TrackKey {
        let low = self.tracks.iter().copied().find(|k| k.is_low());
        low.unwrap_or(TrackKey::Bass808)
    }
}
