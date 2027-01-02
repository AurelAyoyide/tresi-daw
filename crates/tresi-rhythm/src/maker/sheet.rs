//! La fiche complète d'un style : chaque dimension d'une boucle y est un champ obligatoire, avec sa preuve. Rien n'a de
//! valeur par défaut : oublier une dimension ne compile pas, et une valeur non prouvée se déclare `Proof::Unverified`.

use tresi_core::weights::Weights;
use tresi_session::groove::Meter;

use crate::maker::form::{Ending, Form, Touch};
use crate::maker::pattern::STEP;
pub use crate::maker::proof::{Known, Proof, Sound, known};
use crate::note::{Rhythm, TrackKey};
use crate::style::TempoRange;

/// Les chances, en %, de chaque double croche d'une cellule de deux mesures ; 0 après la fin d'une mesure plus courte que 4/4.
pub type Chances = [u8; 32];

/// Une famille de grosses caisses : ses places et son poids.
#[derive(Clone, Copy, Debug)]
pub struct Family {
    /// Son poids dans le tirage.
    pub weight: f64,
    /// Les chances de chaque pas (100 : toujours).
    pub kick: Chances,
}

/// La grosse caisse d'une cellule.
#[derive(Clone, Copy, Debug)]
pub struct Skeleton {
    /// Les familles.
    pub families: &'static [Family],
    /// Le poids de chaque écart entre deux kicks, face au hasard ; 1 pour les écarts absents de la liste.
    pub gaps: &'static [(u8, f64)],
    /// Kicks par cellule, au moins et au plus.
    pub count: (usize, usize),
}

/// La basse, écrite avec la grosse caisse.
#[derive(Clone, Copy, Debug)]
pub struct Low {
    /// Chance d'une note de basse sous un kick.
    pub with: Chances,
    /// Chance d'une note de basse sans kick.
    pub alone: Chances,
    /// La plus longue note, en pas.
    pub longest: u32,
}

/// Les hauteurs de la basse.
#[derive(Clone, Copy, Debug)]
pub struct Pitch {
    /// Les hauteurs depuis la fondamentale.
    pub degrees: &'static Weights,
    /// Chance d'un glissé à l'énergie 0, et ce que l'énergie y ajoute.
    pub glide: (f64, f64),
}

/// Le contretemps et ses coups d'appel.
#[derive(Clone, Copy, Debug)]
pub struct Backbeat {
    /// La piste du contretemps.
    pub key: TrackKey,
    /// Son pas dans chaque mesure.
    pub step: u32,
    /// La piste des coups d'appel, s'il y en a.
    pub calls_on: Option<TrackKey>,
    /// Les groupes de coups d'appel d'une cellule, et leurs poids.
    pub calls: &'static [(f64, &'static [u8])],
}

/// Une manière de jouer la charleston.
#[derive(Clone, Copy, Debug)]
pub struct Manner {
    /// Son poids à l'énergie 0 et à l'énergie 1.
    pub weight: (f64, f64),
    /// Les chances de chaque pas.
    pub steps: Chances,
    /// Chance d'un roulement par cellule.
    pub roll: f64,
}

/// Les roulements de charleston.
#[derive(Clone, Copy, Debug)]
pub struct Rolls {
    /// Ticks entre deux coups, pas couverts, poids. Un roulement part d'une croche et finit sur une croche.
    pub kinds: &'static [(u32, u32, f64)],
    /// Le pas de départ dans la mesure.
    pub starts: &'static Weights,
    /// Le plus de roulements en 8 mesures.
    pub most: usize,
}

/// Un son de couleur.
#[derive(Clone, Copy, Debug)]
pub enum Colour {
    /// Une phrase de deux mesures, qui suit l'histoire de la boucle.
    Motif {
        /// La piste.
        key: TrackKey,
        /// Les phrases et leurs poids.
        ways: &'static [(f64, &'static [u8])],
    },
    /// Un coup rare, à une seule place pour toute la boucle, dans les trous des autres pistes.
    Spot {
        /// La piste.
        key: TrackKey,
        /// Chance que la boucle en joue, en %.
        presence: u8,
        /// Les places possibles dans la mesure.
        places: &'static Weights,
        /// Les mesures (0 à 7) qui le jouent, et leurs poids.
        figures: &'static [(f64, &'static [u8])],
        /// Les pistes à éviter.
        avoid: &'static [TrackKey],
    },
}

/// Un lien entre deux pistes, en part des coups de la première qui tombent avec la seconde.
#[derive(Clone, Copy, Debug)]
pub struct Link {
    /// La piste comptée.
    pub of: TrackKey,
    /// La piste qu'elle suit ou qu'elle évite.
    pub with: TrackKey,
    /// La part permise dans une boucle, de 0 à 1.
    pub share: (f64, f64),
}

/// Les forces d'une piste : sur les temps forts, sur les croches, sur les doubles croches.
#[derive(Clone, Copy, Debug)]
pub struct Forces {
    /// La piste.
    pub key: TrackKey,
    /// Du plus fort au plus doux, chacune de .. à.
    pub levels: [(i32, i32); 3],
}

/// Ce qui change dans une section B ou C, en chances sur 100.
#[derive(Clone, Copy, Debug)]
pub struct Answer {
    /// La grosse caisse, et la basse avec elle.
    pub kick: u8,
    /// La basse seule, quand la grosse caisse ne change pas.
    pub low: u8,
    /// Les coups d'appel.
    pub calls: u8,
    /// La charleston.
    pub hats: u8,
    /// La phrase de couleur.
    pub motif: u8,
    /// Quand la grosse caisse change, chance de garder la première mesure de A.
    pub keeps_first_bar: u8,
}

/// Les bornes de densité d'une piste, en coups par mesure.
#[derive(Clone, Copy, Debug)]
pub struct Band {
    /// La piste.
    pub key: TrackKey,
    /// Le moins et le plus.
    pub hits: (f64, f64),
}

/// Une règle propre au style.
#[derive(Clone, Copy, Debug)]
pub struct Rule {
    /// La règle, en clair.
    pub name: &'static str,
    /// Vrai si la boucle la tient.
    pub holds: fn(&Rhythm) -> bool,
}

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
        let by_three = self.meter.value.unit() == 8 && self.meter.value.beats().is_multiple_of(3);
        if by_three { 6 * STEP } else { 4 * STEP }
    }

    /// Sa piste grave : 808, basse ou log drum. Sans piste grave, celle de la 808, que rien n'écrit alors (`faults`).
    #[must_use]
    pub fn low_key(&self) -> TrackKey {
        let low = self.tracks.iter().copied().find(|k| k.is_low());
        low.unwrap_or(TrackKey::Bass808)
    }
}
