//! Les ragas de l'Inde : les dix *thaat* de l'Inde du Nord (Bhatkhande), des ragas d'usage avec leur montée
//! (*aroha*), leur descente (*avaroha*), leurs notes maîtresses (*vadi*, *samvadi*) et leur heure, et les 72
//! *melakarta* de l'Inde du Sud.
//!
//! Un raga n'est pas qu'une gamme : il monte et descend par des chemins différents, appuie sur certaines notes et se
//! joue à une heure du jour. Les notes sont en demi-tons au-dessus de *Sa* (la tonique) ; 12 est le *Sa* aigu. Les
//! valeurs sont celles de l'usage courant ; les écoles (*gharana*) varient sur les détails.

/// Un thaat : un nom et sept notes, en demi-tons au-dessus de *Sa*.
pub type Thaat = (&'static str, [u8; 7]);

/// Les dix thaat de Bhatkhande.
pub const THAATS: [Thaat; 10] = [
    ("Bilawal", [0, 2, 4, 5, 7, 9, 11]),
    ("Khamaj", [0, 2, 4, 5, 7, 9, 10]),
    ("Kafi", [0, 2, 3, 5, 7, 9, 10]),
    ("Asavari", [0, 2, 3, 5, 7, 8, 10]),
    ("Bhairavi", [0, 1, 3, 5, 7, 8, 10]),
    ("Bhairav", [0, 1, 4, 5, 7, 8, 11]),
    ("Kalyan", [0, 2, 4, 6, 7, 9, 11]),
    ("Marwa", [0, 1, 4, 6, 7, 9, 11]),
    ("Poorvi", [0, 1, 4, 6, 7, 8, 11]),
    ("Todi", [0, 1, 3, 6, 7, 8, 11]),
];

/// L'heure d'un raga.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[expect(missing_docs, reason = "chaque variante nomme un moment du jour")]
pub enum Time {
    Dawn,
    Morning,
    Afternoon,
    Sunset,
    Evening,
    Night,
    LateNight,
    Any,
}

/// Un raga.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Raga {
    /// Son nom.
    pub name: &'static str,
    /// Son thaat.
    pub thaat: &'static str,
    /// La montée, de *Sa* à *Sa* aigu.
    pub aroha: &'static [u8],
    /// La descente, de *Sa* aigu à *Sa*.
    pub avaroha: &'static [u8],
    /// La note la plus importante.
    pub vadi: u8,
    /// La deuxième note importante.
    pub samvadi: u8,
    /// Son heure.
    pub time: Time,
}

const fn r(
    name: &'static str,
    thaat: &'static str,
    up: &'static [u8],
    down: &'static [u8],
    v: (u8, u8),
    time: Time,
) -> Raga {
    Raga {
        name,
        thaat,
        aroha: up,
        avaroha: down,
        vadi: v.0,
        samvadi: v.1,
        time,
    }
}

/// Des ragas d'usage de l'Inde du Nord.
pub const RAGAS: [Raga; 14] = [
    r(
        "Yaman",
        "Kalyan",
        &[0, 2, 4, 6, 7, 9, 11, 12],
        &[12, 11, 9, 7, 6, 4, 2, 0],
        (4, 11),
        Time::Evening,
    ),
    r(
        "Bhupali",
        "Kalyan",
        &[0, 2, 4, 7, 9, 12],
        &[12, 9, 7, 4, 2, 0],
        (4, 9),
        Time::Evening,
    ),
    r(
        "Bhairav",
        "Bhairav",
        &[0, 1, 4, 5, 7, 8, 11, 12],
        &[12, 11, 8, 7, 5, 4, 1, 0],
        (8, 1),
        Time::Dawn,
    ),
    r(
        "Malkauns",
        "Bhairavi",
        &[0, 3, 5, 8, 10, 12],
        &[12, 10, 8, 5, 3, 0],
        (5, 0),
        Time::LateNight,
    ),
    r(
        "Bhimpalasi",
        "Kafi",
        &[0, 3, 5, 7, 10, 12],
        &[12, 10, 9, 7, 5, 3, 2, 0],
        (5, 0),
        Time::Afternoon,
    ),
    r(
        "Bageshri",
        "Kafi",
        &[0, 3, 5, 9, 10, 12],
        &[12, 10, 9, 5, 3, 2, 0],
        (5, 0),
        Time::Night,
    ),
    r(
        "Darbari Kanada",
        "Asavari",
        &[0, 2, 3, 5, 7, 8, 10, 12],
        &[12, 8, 10, 7, 5, 3, 2, 0],
        (2, 7),
        Time::LateNight,
    ),
    r(
        "Desh",
        "Khamaj",
        &[0, 2, 5, 7, 11, 12],
        &[12, 10, 9, 7, 5, 4, 2, 0],
        (2, 7),
        Time::Night,
    ),
    r(
        "Khamaj",
        "Khamaj",
        &[0, 4, 5, 7, 9, 11, 12],
        &[12, 10, 9, 7, 5, 4, 2, 0],
        (4, 11),
        Time::Night,
    ),
    r(
        "Kafi",
        "Kafi",
        &[0, 2, 3, 5, 7, 9, 10, 12],
        &[12, 10, 9, 7, 5, 3, 2, 0],
        (7, 0),
        Time::Night,
    ),
    r(
        "Bhairavi",
        "Bhairavi",
        &[0, 1, 3, 5, 7, 8, 10, 12],
        &[12, 10, 8, 7, 5, 3, 1, 0],
        (5, 0),
        Time::Morning,
    ),
    r(
        "Todi",
        "Todi",
        &[0, 1, 3, 6, 7, 8, 11, 12],
        &[12, 11, 8, 7, 6, 3, 1, 0],
        (8, 3),
        Time::Morning,
    ),
    r(
        "Marwa",
        "Marwa",
        &[0, 1, 4, 6, 9, 11, 12],
        &[12, 11, 9, 6, 4, 1, 0],
        (1, 9),
        Time::Sunset,
    ),
    r(
        "Puriya Dhanashri",
        "Poorvi",
        &[0, 1, 4, 6, 7, 8, 11, 12],
        &[12, 11, 8, 7, 6, 4, 1, 0],
        (7, 1),
        Time::Sunset,
    ),
];

/// Le raga nommé `name`, la casse ignorée.
#[must_use]
pub fn find(name: &str) -> Option<&'static Raga> {
    RAGAS.iter().find(|r| r.name.eq_ignore_ascii_case(name))
}

/// Les ragas qui se jouent à l'heure `time`.
#[must_use]
pub fn at(time: Time) -> Vec<&'static Raga> {
    RAGAS.iter().filter(|r| r.time == time).collect()
}

/// Vrai si la ligne `notes` (en demi-tons au-dessus de *Sa*, une octave quelconque) respecte le raga : chaque pas
/// qui monte utilise une note de l'aroha, chaque pas qui descend une note de l'avaroha.
#[must_use]
pub fn follows(raga: &Raga, notes: &[i32]) -> bool {
    let class = |n: i32| u8::try_from(n.rem_euclid(12)).unwrap_or(0);
    let has = |set: &[u8], n: i32| set.iter().any(|&s| s % 12 == class(n));
    notes.windows(2).all(|w| match w[1].cmp(&w[0]) {
        std::cmp::Ordering::Greater => has(raga.aroha, w[1]),
        std::cmp::Ordering::Less => has(raga.avaroha, w[1]),
        std::cmp::Ordering::Equal => true,
    }) && notes
        .first()
        .is_none_or(|&n| has(raga.aroha, n) || has(raga.avaroha, n))
}

/// Le melakarta numéro `number` (1 à 72) de l'Inde du Sud : ses sept notes, en demi-tons au-dessus de *Sa*.
///
/// Les 72 se déduisent d'une règle : 1 à 36 ont le *ma* naturel (5), 37 à 72 le *ma* augmenté (6) ; chaque groupe de
/// six (*chakra*) fixe *ri* et *ga*, la place dans le groupe fixe *dha* et *ni*, dans le même ordre de six paires.
#[must_use]
pub fn melakarta(number: u8) -> Option<[u8; 7]> {
    const PAIRS: [(u8, u8); 6] = [(1, 2), (1, 3), (1, 4), (2, 3), (2, 4), (3, 4)];
    if !(1..=72).contains(&number) {
        return None;
    }
    let n = usize::from(number - 1);
    let (ri, ga) = PAIRS[(n % 36) / 6];
    let (dha, ni) = PAIRS[n % 6];
    let ma = if n < 36 { 5 } else { 6 };
    Some([0, ri, ga, ma, 7, dha + 7, ni + 7])
}

/// Les melakarta d'usage, avec leur nom, et la gamme occidentale qui leur correspond.
pub const NAMED_MELAKARTAS: [(u8, &str, &str); 7] = [
    (8, "Hanumatodi", "phrygien"),
    (15, "Mayamalavagowla", "Bhairav"),
    (20, "Natabhairavi", "mineur naturel"),
    (22, "Kharaharapriya", "dorien"),
    (28, "Harikambhoji", "mixolydien"),
    (29, "Dheerasankarabharanam", "majeur"),
    (65, "Mechakalyani", "lydien"),
];
