//! La façon dont la mélodie principale d'un style sonne et se construit : son ressenti et ses formes de boucle.

use crate::record::Provenance;

/// Le ressenti visé de la mélodie principale, à énergie moyenne.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MelodyFeel {
    /// Attaques par seconde (deux notes jouées ensemble comptent une fois).
    pub attacks_per_second: f64,
    /// La durée médiane d'une note, en secondes.
    pub median_seconds: f64,
    /// La part de notes d'une croche ou moins, en %.
    pub short_percent: u32,
    /// La part de notes de deux temps ou plus, en %.
    pub long_percent: u32,
    /// La part, en %, des phrases aux notes neuves qui enchaînent un trait : de 3 à 5 notes liées, à une croche
    /// l'une de l'autre.
    pub run_percent: u32,
    /// Sous ce tempo, une mélodie mi-vitesse se compose comme une mélodie normale (le style est déjà lent).
    pub half_time_from_bpm: Option<u32>,
    /// La part, en %, des boucles dont toutes les phrases aux notes neuves (réponse, phrase nouvelle, fin variée)
    /// gardent le rythme de l'accroche : le motif d'une boucle tient d'abord à son rythme, les notes suivent les
    /// accords.
    pub rhythm_loop_percent: u32,
    /// Dans les autres boucles, la part, en %, de ces phrases qui gardent ce rythme seules.
    pub kept_rhythm_percent: u32,
    /// La part, en %, des phrases reprises sur d'autres accords qui se rejouent telles quelles ; les autres recalent
    /// leurs appuis sur l'accord du moment. Sur les mêmes accords, une reprise se rejoue toujours telle quelle.
    pub literal_repeat_percent: u32,
    /// Parmi celles-ci, la part, en %, qui se rejouent transposées : toutes leurs notes décalées d'un même nombre de
    /// degrés, vers l'accord du moment.
    pub transposed_repeat_percent: u32,
    /// La part, en %, des notes d'appui tenues d'un temps ou plus qui prennent une neuvième, une onzième ou une
    /// treizième de l'accord (sans frotter) au lieu d'une de ses notes.
    pub held_tension_percent: u32,
    /// Comment la mélodie est jouée : ses forces et son placement.
    pub touch: Touch,
    /// D'où viennent ces valeurs.
    pub provenance: Provenance,
}

/// Comment la mélodie est jouée : l'écart de ses forces, l'appui des temps, et les mélodies jouées en arrière du
/// temps (un retard toujours, jamais une avance : 713 notes contre 21 dans le kit de trap).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    /// L'écart type visé des forces d'une mélodie.
    pub velocity_spread: f64,
    /// De combien une note posée sur un temps est plus forte.
    pub beat_accent: f64,
    /// La part, en %, des mélodies jouées en arrière du temps.
    pub laid_back_percent: u32,
    /// Dans celles-ci, la part, en %, des notes en retard.
    pub late_note_percent: u32,
    /// Le plus grand retard, en millièmes de temps (le plus petit en vaut 10).
    pub late_most: f64,
}

impl Touch {
    /// Le toucher d'avant la mesure : une force à cinq près, les temps appuyés de 6, tout sur la grille.
    pub const STEADY: Self = Self {
        velocity_spread: 2.9,
        beat_accent: 6.0,
        laid_back_percent: 0,
        late_note_percent: 0,
        late_most: 0.0,
    };
}

/// La forme d'une boucle de quatre phrases : la phrase d'accroche (A), sa réponse (B), une phrase nouvelle (C).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PhraseForm {
    /// A, B, A, puis B qui conclut.
    AbAbClose,
    /// A, A, B, puis A qui conclut.
    AabaClose,
    /// A trois fois, puis B qui conclut.
    AaabClose,
    /// A, A, B, puis une phrase nouvelle.
    Aabc,
    /// A, B, A, puis une phrase nouvelle.
    Abac,
    /// A, B, puis A et B reprises telles quelles (sur l'accord du moment).
    Abab,
    /// A, A, puis B, B.
    Aabb,
    /// A quatre fois.
    Aaaa,
    /// A, B, une phrase nouvelle, puis B reprise.
    Abcb,
    /// A, B, puis A et B variées : chacune garde sa première moitié et change la fin.
    AbAbVaried,
    /// A, B, puis deux phrases nouvelles, la dernière qui conclut.
    Abcd,
}

/// Où la mélodie pose ses attaques dans la mesure.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pulse {
    /// Les doubles croches comptent davantage (trap, drill).
    Sixteenth,
    /// En arrière du temps : moins de doubles croches, la croche du contretemps appuyée (boom bap).
    Laidback,
}

/// La façon de phraser la mélodie principale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Phrasing {
    /// Les formes de boucle et leur poids au tirage.
    pub forms: &'static [(PhraseForm, u32)],
    /// La pulsation des attaques.
    pub pulse: Pulse,
    /// La part, en %, des boucles dont la mélodie est rapide : une cellule de quatre hauteurs en croches, dans l'aigu,
    /// qui revient à chaque mesure (l'ostinato de UK drill).
    pub ostinato_percent: u32,
    /// D'où viennent ces valeurs.
    pub provenance: Provenance,
}
