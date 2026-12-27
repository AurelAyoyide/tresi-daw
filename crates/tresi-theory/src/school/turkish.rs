//! Le système turc d'Arel-Ezgi-Uzdilek (AEU) : l'octave en 53 commas de Holder, des intervalles nommés, des
//! tétracordes et pentacordes (*çeşni*), et des makams faits d'un çeşni du bas et d'un çeşni du haut.
//!
//! Sources lues (2026-12-27) :
//! - Wikipédia (en), « Turkish makam », sections « Commas and accidentals », « Intervals », « Accidentals »,
//!   « Tetrachords and pentachords » : un ton = 9 commas, les noms des intervalles, six altérations de plus que la
//!   théorie occidentale, six tétracordes et six pentacordes (le tétracorde suivi d'un ton) ;
//! - Wikipédia (en), « 53 equal temperament » : un pas = 2^(1/53), 22,6415 cents (le comma de Holder) ;
//! - Wikipédia (en), pages « Uşşak pitch class set », « Hicaz pitch class set », « Kürdî pitch class set »,
//!   « Buselik pitch class set », « Çârgâh pitch class set » : les pas de chaque çeşni en 53-TET ;
//! - Wikipédia (en), « Rast (Turkish makam) » et « Uşşak (Turkish makam) » : les échelles pas à pas, les cents
//!   depuis la tonique (*durak*) et la dominante (*güçlü*).
//!
//! L'AEU est une codification de théorie, pas un relevé du jeu : les sources disent que les joueurs jouent certains
//! degrés plus bas (voir `docs/THEORIE-AUDIT.md`). Le jeu réel n'est pas chiffré ici faute de mesure lue.

/// Le nombre de commas dans l'octave.
pub const OCTAVE: u8 = 53;
/// Le nombre de commas dans la quarte juste (deux çeşni de quarte et une quinte font l'octave : 22 + 31 = 53).
pub const FOURTH: u8 = 22;
/// Le nombre de commas dans la quinte juste.
pub const FIFTH: u8 = 31;

/// La taille d'un comma de Holder, en cents (1200 / 53).
#[must_use]
pub fn comma_cents() -> f64 {
    1200.0 / f64::from(OCTAVE)
}

/// Les intervalles nommés de l'AEU, en commas (« Turkish makam », tableau « Intervals »).
pub const INTERVALS: [(&str, u8); 7] = [
    ("koma (fazla)", 1),
    ("eksik bakiye", 3),
    ("bakiye", 4),
    ("küçük mücenneb", 5),
    ("büyük mücenneb", 8),
    ("tanini", 9),
    ("artık ikili", 12),
];

/// Les altérations de l'AEU, en commas : bémols de 8, 5, 4 et 1 comma, dièses de 1, 4, 5 et 8 (plus les bémol et
/// dièse d'un ton entier, 9). Le demi-bémol turc baisse d'un comma, pas d'un quart de ton.
pub const ACCIDENTALS: [i8; 8] = [-8, -5, -4, -1, 1, 4, 5, 8];

/// Un çeşni : son nom et ses pas en commas (trois pas pour un tétracorde, quatre pour un pentacorde).
pub type Cesni = (&'static str, &'static [u8]);

/// Les six tétracordes de l'AEU, en commas (une quarte, 22 commas).
pub const TETRACHORDS: [Cesni; 6] = [
    ("Çârgâh", &[9, 9, 4]),
    ("Bûselik", &[9, 4, 9]),
    ("Kürdî", &[4, 9, 9]),
    ("Uşşak", &[8, 5, 9]),
    ("Hicaz", &[5, 12, 5]),
    ("Rast", &[9, 8, 5]),
];

/// Le tétracorde nommé `name`, la casse ignorée.
#[must_use]
pub fn tetrachord(name: &str) -> Option<&'static [u8]> {
    TETRACHORDS.iter().find(|t| t.0.eq_ignore_ascii_case(name)).map(|t| t.1)
}

/// Le pentacorde du même nom : le tétracorde suivi d'un ton (9 commas), une quinte de 31 commas. Le pentacorde
/// Uşşak porte aussi le nom de Hüseynî.
#[must_use]
pub fn pentachord(name: &str) -> Option<[u8; 4]> {
    let t = tetrachord(name)?;
    Some([t[0], t[1], t[2], 9])
}

/// Un makam de l'AEU.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Makam {
    /// Son nom.
    pub name: &'static str,
    /// Les sept pas de l'échelle qui monte, en commas, de la tonique (*durak*) à l'octave.
    pub ascending: [u8; 7],
    /// Les sept pas de l'échelle jouée en descendant (lue de bas en haut), quand elle diffère.
    pub descending: Option<[u8; 7]>,
    /// Le degré de la dominante (*güçlü*), 0 étant la tonique ; `None` quand la source lue ne le donne pas.
    pub guclu: Option<u8>,
    /// Le çeşni du bas et celui du haut, comme la source les nomme.
    pub cesni: (&'static str, &'static str),
    /// La page lue.
    pub source: &'static str,
}

/// Des makams de l'AEU, pas à pas. Chacun est un pentacorde et un tétracorde (ou l'inverse), dans l'ordre que donne
/// sa source ; le Hicaz et l'Uzzal ont les mêmes pas et ne diffèrent que par leur dominante et leur parcours.
pub const MAKAMS: [Makam; 7] = [
    Makam {
        name: "Rast",
        ascending: [9, 8, 5, 9, 9, 8, 5],
        descending: Some([9, 8, 5, 9, 9, 4, 9]),
        guclu: Some(4),
        cesni: ("Rast pentacorde", "Rast tétracorde, Bûselik en descendant"),
        source: "Wikipédia, Rast (Turkish makam) : eviç en montant, acem en descendant",
    },
    Makam {
        name: "Uşşak",
        ascending: [8, 5, 9, 9, 4, 9, 9],
        descending: None,
        guclu: Some(3),
        cesni: ("Uşşak tétracorde", "Bûselik pentacorde"),
        source: "Wikipédia, Uşşak (Turkish makam)",
    },
    Makam {
        name: "Hüseynî",
        ascending: [8, 5, 9, 9, 4, 9, 9],
        descending: None,
        guclu: Some(4),
        cesni: ("Hüseynî pentacorde", "Kürdî tétracorde"),
        source: "Wikipédia, Uşşak pitch class set et Uşşak (Turkish makam) : notes de l'Uşşak, güçlü au 5e degré",
    },
    Makam {
        name: "Kürdî",
        ascending: [4, 9, 9, 9, 4, 9, 9],
        descending: None,
        guclu: None,
        cesni: ("Kürdî tétracorde", "Bûselik pentacorde"),
        source: "Wikipédia, Kürdî pitch class set",
    },
    Makam {
        name: "Hicaz",
        ascending: [5, 12, 5, 9, 8, 5, 9],
        descending: None,
        guclu: None,
        cesni: ("Hicaz tétracorde", "Rast pentacorde"),
        source: "Wikipédia, Hicaz pitch class set (introduction) ; en pratique seul le Hicaz 5-12-5 sert",
    },
    Makam {
        name: "Uzzal",
        ascending: [5, 12, 5, 9, 8, 5, 9],
        descending: None,
        guclu: None,
        cesni: ("Hicaz pentacorde", "Uşşak tétracorde"),
        source: "Wikipédia, Uşşak pitch class set (tableau des makams)",
    },
    Makam {
        name: "Bûselik",
        ascending: [9, 4, 9, 9, 4, 9, 9],
        descending: None,
        guclu: None,
        cesni: ("Bûselik pentacorde", "Kürdî tétracorde"),
        source: "Wikipédia, Buselik pitch class set : un des çeşni du haut qu'elle cite",
    },
];

/// Le makam nommé `name`, la casse ignorée.
#[must_use]
pub fn find(name: &str) -> Option<&'static Makam> {
    MAKAMS.iter().find(|m| m.name.eq_ignore_ascii_case(name))
}

/// Les degrés d'une échelle de pas `steps`, en commas depuis la tonique (huit valeurs, de 0 à l'octave).
#[must_use]
pub fn degrees(steps: &[u8; 7]) -> [u8; 8] {
    let mut out = [0; 8];
    for (i, s) in steps.iter().enumerate() {
        out[i + 1] = out[i] + s;
    }
    out
}

/// Les degrés d'une échelle de pas `steps`, en cents depuis la tonique.
#[must_use]
pub fn degrees_cents(steps: &[u8; 7]) -> [f64; 8] {
    degrees(steps).map(|c| f64::from(c) * comma_cents())
}

/// Vrai si `steps` se coupe en un çeşni de quarte et un de quinte de la liste (dans un ordre ou l'autre).
#[must_use]
pub fn is_built_from_cesni(steps: &[u8; 7]) -> bool {
    let fits = |part: &[u8]| {
        TETRACHORDS
            .iter()
            .any(|t| t.1 == part || pentachord(t.0).is_some_and(|p| p == part))
    };
    (fits(&steps[..3]) && fits(&steps[3..])) || (fits(&steps[..4]) && fits(&steps[4..]))
}
