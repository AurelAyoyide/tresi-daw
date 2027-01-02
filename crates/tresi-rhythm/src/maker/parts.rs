//! Les pièces d'une fiche : familles de grosses caisses, basse, contretemps, charleston, couleurs, forces, réponses.

use tresi_core::weights::Weights;

use crate::maker::proof::Proof;
use crate::note::{Rhythm, TrackKey};

/// Les chances, en %, de chaque double croche d'une cellule de deux mesures ; 0 après la fin d'une mesure plus courte que 4/4.
pub type Chances = [u8; 32];

/// Un son du style, et la preuve qu'il lui appartient.
#[derive(Clone, Copy, Debug)]
pub struct Sound {
    /// La piste.
    pub key: TrackKey,
    /// La preuve : jamais `Unverified` (`faults`).
    pub proof: Proof,
}

/// Une famille de grosses caisses : ses places et son poids.
#[derive(Clone, Copy, Debug)]
pub struct Family {
    /// Son poids dans le tirage.
    pub weight: f64,
    /// Les chances de chaque pas (100 : toujours) ; que des 0 : une boucle sans grosse caisse.
    pub kick: Chances,
    /// La ligne de basse qui va avec elle, dans [`Low::lines`].
    pub line: usize,
}

impl Family {
    /// Vrai si cette famille ne joue aucune grosse caisse.
    #[must_use]
    pub fn silent(&self) -> bool {
        self.kick == [0; 32]
    }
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
    /// Vrai si la grosse caisse part toujours sur le 1.
    pub downbeat: bool,
}

/// Une ligne de basse.
#[derive(Clone, Copy, Debug)]
pub struct Line {
    /// Chance d'une note de basse sous un kick.
    pub with: Chances,
    /// Chance d'une note de basse sans kick.
    pub alone: Chances,
    /// Sa plus longue note, en pas ; sans elle, celle de la basse ([`Low::longest`]).
    pub longest: Option<u32>,
}

/// La basse, écrite avec la grosse caisse.
#[derive(Clone, Copy, Debug)]
pub struct Low {
    /// Ses lignes ; chaque famille de grosses caisses dit la sienne. Aucune si la fiche n'a pas de basse.
    pub lines: &'static [Line],
    /// Vrai si elle a sa propre ligne : ses notes peuvent alors toucher un kick ou se suivre en doubles croches.
    pub near: bool,
    /// La plus longue note, en pas.
    pub longest: u32,
}

/// Les hauteurs de la basse, et celles de la charleston.
#[derive(Clone, Copy, Debug)]
pub struct Pitch {
    /// Les hauteurs depuis la fondamentale.
    pub degrees: &'static Weights,
    /// Chance d'un glissé à l'énergie 0, et ce que l'énergie y ajoute.
    pub glide: (f64, f64),
    /// Les hauteurs de la charleston, en demi-tons autour de la sienne ; aucune si elle ne bouge pas.
    pub hats: &'static Weights,
}

/// Le contretemps et ses coups d'appel.
#[derive(Clone, Copy, Debug)]
pub struct Backbeat {
    /// La piste du contretemps.
    pub key: TrackKey,
    /// Ses places dans une cellule de deux mesures, et leurs poids.
    pub ways: &'static [(f64, &'static [u8])],
    /// Vrai si la grosse caisse peut tomber avec lui ou avec un appel (un kick sur tous les temps).
    pub over_kick: bool,
    /// La percussion qui le remplace dans les cellules où il se tait, et qui se tait dans les autres.
    pub relay: Option<TrackKey>,
    /// La piste des coups d'appel, s'il y en a.
    pub calls_on: Option<TrackKey>,
    /// Les groupes de coups d'appel d'une cellule, et leurs poids.
    pub calls: &'static [(f64, &'static [u8])],
}

/// Les petits décalages d'une piste : elle joue un peu en avance ou en retard, toujours pareil.
#[derive(Clone, Copy, Debug)]
pub struct Push {
    /// La piste.
    pub key: TrackKey,
    /// Les ticks ajoutés à chaque double croche d'un temps, dans l'ordre.
    pub ticks: &'static [i8],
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
    /// Une percussion qui joue tout au long : une manière pour la boucle, tirée pas par pas. Une ouverte fait taire la fermée.
    Groove {
        /// La piste.
        key: TrackKey,
        /// Chance que la boucle en joue, en %.
        presence: u8,
        /// Les manières et leurs poids.
        ways: &'static [(f64, Chances)],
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
    /// La part permise dans une boucle, de 0 à 1. À 0 au plus, les deux pistes ne tombent jamais ensemble ;
    /// à 1 au moins, la première suit la seconde, sauf le kick et la basse, écrits avant.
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
    /// Les pistes qui peuvent changer de manière en B et en C, ou n'entrer que là ; les autres gardent la leur toute la boucle.
    pub moving: &'static [TrackKey],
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
