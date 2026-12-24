//! La forme d'une fiche de style.

use tresi_session::groove::Feel;
use tresi_session::layer::Role;
use tresi_theory::chord::ChordKind;
use tresi_theory::scale::ScaleId;

/// D'où vient une valeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Provenance {
    /// Mesurée (boucles MIDI, ou moteur 47 validé) ; la source est en commentaire dans la fiche.
    Measured,
    /// Usage de production, pas encore confirmé à l'écoute.
    Convention,
}

/// Où en est la mélodie d'un style.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Maturity {
    /// Pas encore écoutée et validée par l'utilisateur.
    Unfinished,
    /// Validée à l'écoute par l'utilisateur.
    Finished,
}

/// La famille d'un style : le genre que l'on choisit d'abord, avant le sous-genre.
///
/// Une famille réunit des fiches qui partagent leur base ; chaque sous-genre a sa propre fiche, qui dit seulement en
/// quoi il diffère. Une fiche n'entre dans une famille que sur une source sûre : un fichier « drill » sans autre
/// précision ne fonde pas un sous-genre.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    /// Drill (UK, puis NY quand ses mesures suffiront).
    Drill,
    /// Boom bap.
    BoomBap,
    /// Trap et ses descendants (hood trap, super trap, plugg, rage).
    Trap,
}

impl Family {
    /// Toutes les familles, dans l'ordre d'affichage.
    pub const ALL: [Self; 3] = [Self::Drill, Self::BoomBap, Self::Trap];

    /// Son nom affiché.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Drill => "Drill",
            Self::BoomBap => "Boom bap",
            Self::Trap => "Trap",
        }
    }
}

/// Une plage de valeurs, bornes comprises.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Span<T> {
    /// La plus petite valeur.
    pub min: T,
    /// La plus grande valeur.
    pub max: T,
}

/// Le groove du style.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GrooveSpec {
    /// Les tempos écrits possibles, en BPM.
    pub tempo: Span<u32>,
    /// Le tempo proposé par défaut.
    pub default_tempo: u32,
    /// Le ressenti.
    pub feel: Feel,
    /// Le swing des croches, en % (50 est droit).
    pub swing: Span<u32>,
}

/// Un accord d'une suite : son degré dans la gamme, son altération, sa sorte.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChordStep {
    /// Le degré de la fondamentale (0 pour la tonique).
    pub degree: u8,
    /// La fondamentale montée (+1) ou baissée (−1) d'un demi-ton, ou laissée (0).
    pub alter: i8,
    /// La sorte d'accord.
    pub kind: ChordKind,
    /// Vrai pour un accord emprunté hors de la gamme (sa fondamentale ou sa sorte en sort, voulu).
    pub borrowed: bool,
}

/// Une suite d'accords, dans la gamme où elle se lit, avec son poids au tirage.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Progression {
    /// Son nom stable.
    pub name: &'static str,
    /// La gamme dans laquelle ses degrés se lisent.
    pub scale: ScaleId,
    /// Ses accords, un par mesure de mélodie.
    pub chords: &'static [ChordStep],
    /// Son poids au tirage.
    pub weight: u32,
}

/// Combien de temps dure chaque accord de la suite.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChordPace {
    /// Une mesure de mélodie : une mesure de batterie, deux en mi-vitesse.
    MelodyBar,
    /// Une mesure de batterie, même en mi-vitesse : une suite de quatre accords revient toutes les quatre mesures.
    DrumBar,
    /// Le premier accord de la suite, tenu toute la boucle.
    Held,
}

/// La disposition des accords.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoicingSpec {
    /// Le nombre de voix.
    pub voices: Span<u32>,
    /// La chance d'ajouter une septième ou une neuvième.
    pub extension_chance: f64,
    /// La chance d'omettre une note (souvent la quinte).
    pub omit_chance: f64,
    /// La chance de ne jouer que deux notes.
    pub dyad_chance: f64,
    /// La note MIDI autour de laquelle l'accord se place.
    pub center: u8,
    /// L'étendue la plus large, en demi-tons, de la note grave à la plus aiguë.
    pub max_spread: u8,
    /// Vrai si l'accord est tenu (une attaque par accord), faux s'il est rejoué selon le rythme du style.
    pub held: bool,
    /// D'où viennent ces valeurs.
    pub provenance: Provenance,
}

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
    /// Sous ce tempo, une mélodie mi-vitesse se compose comme une mélodie normale (le style est déjà lent).
    pub half_time_from_bpm: Option<u32>,
    /// D'où viennent ces valeurs.
    pub provenance: Provenance,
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
    /// D'où viennent ces valeurs.
    pub provenance: Provenance,
}

/// Le rôle d'une couche dans ce style.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RoleSpec {
    /// Le rôle.
    pub role: Role,
    /// La chance que la couche joue, à énergie moyenne (1 : toujours).
    pub presence: f64,
    /// Son registre, en notes MIDI.
    pub register: Span<u8>,
    /// Ses attaques par mesure de batterie.
    pub attacks_per_bar: Span<f64>,
    /// D'où viennent ces valeurs.
    pub provenance: Provenance,
}

/// Une fiche de style.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Style {
    /// Son nom stable (« ukdrill »).
    pub name: &'static str,
    /// Son nom affiché.
    pub label: &'static str,
    /// Sa famille.
    pub family: Family,
    /// Où en est sa mélodie.
    pub maturity: Maturity,
    /// Son groove.
    pub groove: GrooveSpec,
    /// Ses gammes et leur poids au tirage.
    pub scales: &'static [(ScaleId, u32)],
    /// Ses suites d'accords.
    pub progressions: &'static [Progression],
    /// La durée de ses accords et son poids au tirage.
    pub chord_pace: &'static [(ChordPace, u32)],
    /// La disposition de ses accords.
    pub voicing: VoicingSpec,
    /// Le ressenti de sa mélodie.
    pub melody: MelodyFeel,
    /// La façon de phraser sa mélodie.
    pub phrasing: Phrasing,
    /// Le jeu de ses instruments.
    pub play: crate::play::Play,
    /// Ses couches, la mélodie principale en premier ; la batterie n'y est pas.
    pub roles: &'static [RoleSpec],
    /// Le document qui décrit le style et ses sources.
    pub doc: &'static str,
}
