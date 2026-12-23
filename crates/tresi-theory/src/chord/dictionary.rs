//! Le dictionnaire des accords : tout accord par tierces qui se nomme (une tierce ou une suspension, une quinte, une
//! sixte ou une septième au choix, et les tensions de sa famille), plus quelques couleurs de production.

use std::sync::LazyLock;

use tresi_core::convert::narrow;

use super::tensions::{Kind, Tension, sets};
use crate::pc_set::PitchClassSet;

/// Une qualité d'accord : sa clé, son symbole affiché et ses intervalles depuis la fondamentale.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quality {
    /// Clé stable (« min7b9 »).
    pub key: String,
    /// Symbole affiché (« m7(♭9) »).
    pub symbol: String,
    /// Intervalles croissants depuis la fondamentale ; au-delà de 11 pour les tensions.
    pub intervals: Vec<u8>,
}

struct Triad {
    key: &'static str,
    symbol: &'static str,
    intervals: [u8; 3],
    kind: Kind,
    suffix: bool,
}

const TRIADS: [Triad; 7] = [
    Triad {
        key: "",
        symbol: "",
        intervals: [0, 4, 7],
        kind: Kind::Major,
        suffix: false,
    },
    Triad {
        key: "min",
        symbol: "m",
        intervals: [0, 3, 7],
        kind: Kind::Minor,
        suffix: false,
    },
    Triad {
        key: "dim",
        symbol: "°",
        intervals: [0, 3, 6],
        kind: Kind::Diminished,
        suffix: false,
    },
    Triad {
        key: "aug",
        symbol: "+",
        intervals: [0, 4, 8],
        kind: Kind::Augmented,
        suffix: false,
    },
    Triad {
        key: "sus2",
        symbol: "sus2",
        intervals: [0, 2, 7],
        kind: Kind::Suspended,
        suffix: true,
    },
    Triad {
        key: "sus4",
        symbol: "sus4",
        intervals: [0, 5, 7],
        kind: Kind::Suspended,
        suffix: true,
    },
    Triad {
        key: "majFlat5",
        symbol: "(♭5)",
        intervals: [0, 4, 6],
        kind: Kind::FlatFive,
        suffix: true,
    },
];

/// Une sixte ou une septième : son intervalle, sa clé, son symbole.
type Seventh = (u8, &'static str, &'static str);

fn sevenths(kind: Kind) -> &'static [Seventh] {
    match kind {
        Kind::Major => &[(9, "6", "6"), (10, "dom7", "7"), (11, "maj7", "maj7")],
        Kind::Minor => &[(9, "6", "6"), (10, "7", "7"), (11, "Maj7", "(maj7)")],
        Kind::Diminished => &[(9, "7", "7"), (10, "Half7", "ø7"), (11, "Maj7", "(maj7)")],
        Kind::Augmented => &[(10, "7", "7"), (11, "Maj7", "maj7")],
        Kind::Suspended => &[(10, "7", "7")],
        Kind::FlatFive => &[(10, "7", "7"), (11, "maj7", "maj7")],
    }
}

const SPECIALS: [(&str, &str, &[u8]); 5] = [
    ("power", "5", &[0, 7]),
    ("chord69", "6/9", &[0, 4, 7, 9, 14]),
    ("min69", "m6/9", &[0, 3, 7, 9, 14]),
    ("quartal", "quartal", &[0, 5, 10]),
    ("quartal4", "quartal (4 notes)", &[0, 5, 10, 15]),
];

const MAX_TONES: usize = 8;

static DICTIONARY: LazyLock<Vec<Quality>> = LazyLock::new(generate);

/// Toutes les qualités, chaque clé une seule fois, dans un ordre stable.
#[must_use]
pub fn dictionary() -> &'static [Quality] {
    &DICTIONARY
}

/// La qualité de clé `key`.
#[must_use]
pub fn find(key: &str) -> Option<&'static Quality> {
    DICTIONARY.iter().find(|quality| quality.key == key)
}

fn generate() -> Vec<Quality> {
    let mut out: Vec<Quality> = Vec::new();
    for triad in &TRIADS {
        let options = std::iter::once(None).chain(sevenths(triad.kind).iter().copied().map(Some));
        for seventh in options {
            for tensions in sets(triad.kind, seventh.map(|s| s.0)) {
                if let Some(quality) = build(triad, seventh, &tensions) {
                    insert(&mut out, quality);
                }
            }
        }
    }
    for (key, symbol, intervals) in SPECIALS {
        insert(
            &mut out,
            Quality {
                key: key.into(),
                symbol: symbol.into(),
                intervals: intervals.to_vec(),
            },
        );
    }
    out
}

/// Une clé déjà vue garde sa place et prend la nouvelle valeur.
fn insert(out: &mut Vec<Quality>, quality: Quality) {
    match out.iter_mut().find(|q| q.key == quality.key) {
        Some(slot) => *slot = quality,
        None => out.push(quality),
    }
}

fn build(triad: &Triad, seventh: Option<Seventh>, tensions: &[Tension]) -> Option<Quality> {
    let mut intervals: Vec<u8> = triad.intervals.to_vec();
    intervals.extend(seventh.map(|s| s.0));
    intervals.extend(tensions.iter().map(|t| t.0));
    intervals.sort_unstable();
    let distinct = narrow::<usize, u32>(PitchClassSet::from_intervals(&intervals).len()) == intervals.len();
    if !distinct || intervals.len() > MAX_TONES {
        return None;
    }
    let added = seventh.is_none() && !tensions.is_empty();
    Some(Quality {
        key: key(triad, seventh, tensions, added),
        symbol: symbol(triad, seventh, tensions, added),
        intervals,
    })
}

fn key(triad: &Triad, seventh: Option<Seventh>, tensions: &[Tension], added: bool) -> String {
    let seventh = seventh.map_or("", |s| s.1);
    let tail = format!(
        "{}{}",
        if added { "add" } else { "" },
        tensions.iter().map(|t| t.1).collect::<String>()
    );
    let key = if triad.suffix {
        format!("{seventh}{}{tail}", triad.key)
    } else {
        format!("{}{seventh}{tail}", triad.key)
    };
    if key.is_empty() {
        "maj".into()
    } else if key.starts_with(|c: char| c.is_ascii_digit()) && key != "6" {
        format!("chord{key}")
    } else {
        key
    }
}

fn symbol(triad: &Triad, seventh: Option<Seventh>, tensions: &[Tension], added: bool) -> String {
    let seventh = seventh.map_or("", |s| s.2);
    let base = if triad.suffix {
        format!("{seventh}{}", triad.symbol)
    } else {
        format!("{}{seventh}", triad.symbol)
    };
    let symbol = if tensions.is_empty() {
        if base.is_empty() { "maj".into() } else { base }
    } else {
        let list: Vec<&str> = tensions.iter().map(|t| t.2).collect();
        format!("{base}{}({})", if added { "add" } else { "" }, list.join(","))
    };
    symbol.replace("°ø7", "ø7")
}
