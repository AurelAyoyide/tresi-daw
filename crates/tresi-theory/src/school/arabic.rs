//! La théorie arabe en 24 quarts de ton, les tierces neutres de la théorie médiévale, et les écarts régionaux que
//! les sources décrivent.
//!
//! Sources lues (2026-12-27) :
//! - Wikipédia (en), « Cairo Congress of Arab Music » : congrès tenu au Caire du 14 mars au 3 avril 1932 ; une
//!   proposition d'accorder la musique arabe en 24 pas égaux par octave y a été présentée (la page ne dit pas
//!   qu'elle fut adoptée) ;
//! - Wikipédia (en), « Arabic maqam » : les 24 quarts de ton sont une convention de notation ; l'intonation change
//!   selon l'époque et la région ;
//! - Wikipédia (en), « Neutral third » : la tierce de Zalzal selon al-Farabi, 27:22 (354,5 cents), celle
//!   d'Avicenne, 39:32 (342,5 cents), d'après Liberty Manik, *Das Arabische Tonsystem im Mittelalter* (1969) ;
//! - Sami Abu Shumays, « The Fuzzy Boundaries of Intonation in Maqam: Cognitive and Linguistic Approaches »,
//!   congrès de la Society for Ethnomusicology, Mexico, 22 novembre 2009 (maqamlessons.com) : l'ordre de ses douze
//!   « mi » égyptiens, le mi demi-bémol plus haut en Syrie qu'en Égypte, la tierce turque du rast presque juste, la
//!   tierce égyptienne descendue au cours du vingtième siècle. Aucun chiffre en cents : l'ordre seulement.
//!
//! Les chiffres en cents par pays trouvés ailleurs (Égypte 342, Syrie 356) ne citent aucune mesure : ils ne sont
//! pas dans le code (voir `docs/THEORIE-AUDIT.md`).

use crate::maqam::Maqam;

/// Un quart de ton de la théorie à 24 pas, en cents.
pub const QUARTER_TONE: u16 = 50;

/// Les degrés d'un maqam de [`crate::maqam::MAQAMAT`] comptés en quarts de ton (24 par octave) ; `None` si un degré
/// ne tombe pas sur un quart de ton.
#[must_use]
pub fn quarters(maqam: &Maqam) -> Option<Vec<u8>> {
    maqam
        .cents
        .iter()
        .map(|&c| {
            if c % QUARTER_TONE == 0 {
                u8::try_from(c / QUARTER_TONE).ok()
            } else {
                None
            }
        })
        .collect()
}

/// Une tierce neutre de la théorie arabe médiévale : son auteur, son rapport, sa source.
pub type HistoricalThird = (&'static str, (u32, u32), &'static str);

/// Les tierces neutres historiques (Wikipédia, « Neutral third », d'après Manik 1969, p. 46-49).
pub const HISTORICAL_THIRDS: [HistoricalThird; 2] = [
    ("Zalzal, selon al-Farabi", (27, 22), "Manik 1969"),
    ("Avicenne", (39, 32), "Manik 1969"),
];

/// Une tradition régionale du maqam.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Region {
    /// L'Égypte d'aujourd'hui.
    Egypt,
    /// La Syrie.
    Syria,
    /// La Turquie.
    Turkey,
}

/// La tierce du rast, de la plus basse à la plus haute, selon Abu Shumays (2009) : le mi demi-bémol syrien est
/// « un peu plus haut » que l'égyptien ; en Turquie la tierce du rast est « montée presque au naturel ». L'écart
/// en cents n'est pas donné ; la valeur de l'AEU (17 commas, 384,9 cents) est dans [`super::turkish`].
pub const RAST_THIRD_ORDER: [Region; 3] = [Region::Egypt, Region::Syria, Region::Turkey];

/// Vrai si la tierce du rast se joue plus haut dans `a` que dans `b`, selon [`RAST_THIRD_ORDER`].
#[must_use]
pub fn rast_third_higher(a: Region, b: Region) -> bool {
    let rank = |r| RAST_THIRD_ORDER.iter().position(|&x| x == r);
    rank(a) > rank(b)
}

/// Un « mi » du jeu égyptien : le maqam et sa tonique, et la note telle qu'Abu Shumays la nomme.
pub type EgyptianE = (&'static str, &'static str, &'static str);

/// Les douze « mi » qu'Abu Shumays (2009) distingue dans son jeu égyptien, rangés comme il les liste, du plus bas au
/// plus haut. Un même nom (mi demi-bémol) se joue à cinq hauteurs selon le maqam. Aucun écart en cents n'est donné :
/// seul l'ordre est sûr.
pub const EGYPTIAN_E: [EgyptianE; 12] = [
    ("Bayati", "sol", "mi bémol bas"),
    ("Nahawand", "do", "mi bémol"),
    ("Kurd", "ré", "mi bémol"),
    ("Hijaz", "ré", "mi bémol"),
    ("Saba", "ré", "mi demi-bémol"),
    ("Bayati", "ré", "mi demi-bémol"),
    ("Rast", "do", "mi demi-bémol"),
    ("Sikah", "mi demi-bémol", "mi demi-bémol"),
    ("Sikah Beladi", "do", "mi demi-bémol"),
    ("Jiharkah", "do", "mi naturel bas"),
    ("Hijaz", "do", "mi naturel"),
    ("Ajam", "do", "mi naturel"),
];

/// Le rang (0 = le plus bas) du « mi » du maqam `maqam` sur la tonique `tonic` dans [`EGYPTIAN_E`].
#[must_use]
pub fn egyptian_e_rank(maqam: &str, tonic: &str) -> Option<usize> {
    EGYPTIAN_E
        .iter()
        .position(|e| e.0.eq_ignore_ascii_case(maqam) && e.1 == tonic)
}

/// Les écarts décrits sans chiffre, à garder en tête quand on joue une école : chaque ligne dit ce que dit sa source.
pub const QUALITATIVE: [(&str, &str); 4] = [
    (
        "La tierce du rast égyptien est descendue au cours du vingtième siècle, d'une intonation plus turque vers sa place actuelle",
        "Abu Shumays 2009",
    ),
    (
        "En Égypte, beaucoup de musiciens (pas tous) jouent leurs micro-intervalles un peu autrement selon le maqam",
        "Marcus, cité par Abu Shumays 2009",
    ),
    (
        "Dans le jins hijaz, l'intervalle entre 2e et 3e degrés se joue plus petit qu'écrit : 2e un peu monté, 3e un peu baissé",
        "maqamworld.com, jins Hijaz",
    ),
    (
        "Les quarts de ton du bayati ne sont pas fixes : moins bas dans une phrase qui monte, différents d'une région à l'autre",
        "Wikipédia, Bayati (maqam)",
    ),
];
