//! Les rythmes de référence des musiques du monde, et la façon générale de les construire.
//!
//! - les lignes du temps (timelines) : la clave son et rumba de Cuba, la bossa, le tresillo et le cinquillo des
//!   Caraïbes, la habanera, la cloche bembé de l'Afrique de l'Ouest en 12/8 ;
//! - le rythme euclidien (Toussaint, 2005) : `k` coups répartis le plus également possible sur `n` pas ; il retrouve,
//!   à une rotation près, la plupart de ces lignes (3 sur 8 est le tresillo, 5 sur 8 le cinquillo, 7 sur 12 la
//!   cloche bembé) ;
//! - les tala de l'Inde du Nord : des cycles de temps groupés (teental 4 + 4 + 4 + 4, rupak 3 + 2 + 2, jhaptal
//!   2 + 3 + 2 + 3).

/// Une ligne du temps : son nom, son nombre de pas, ses coups.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timeline {
    /// Son nom.
    pub name: &'static str,
    /// Ses pas (16 pour une mesure en doubles croches, 12 pour du 12/8 en croches).
    pub steps: u8,
    /// Les pas où elle frappe.
    pub hits: &'static [u8],
}

/// Les lignes du temps d'usage.
pub const TIMELINES: [Timeline; 7] = [
    Timeline {
        name: "clave son 3-2",
        steps: 16,
        hits: &[0, 3, 6, 10, 12],
    },
    Timeline {
        name: "clave rumba 3-2",
        steps: 16,
        hits: &[0, 3, 7, 10, 12],
    },
    Timeline {
        name: "clave bossa",
        steps: 16,
        hits: &[0, 3, 6, 10, 13],
    },
    Timeline {
        name: "tresillo",
        steps: 8,
        hits: &[0, 3, 6],
    },
    Timeline {
        name: "cinquillo",
        steps: 8,
        hits: &[0, 2, 3, 5, 6],
    },
    Timeline {
        name: "habanera",
        steps: 8,
        hits: &[0, 3, 4, 6],
    },
    Timeline {
        name: "cloche bembé",
        steps: 12,
        hits: &[0, 2, 4, 5, 7, 9, 11],
    },
];

/// La ligne du temps nommée `name`.
#[must_use]
pub fn timeline(name: &str) -> Option<&'static Timeline> {
    TIMELINES.iter().find(|t| t.name == name)
}

/// Le rythme euclidien de `hits` coups sur `steps` pas, le premier coup sur le pas 0 (vide si `steps` vaut 0).
#[must_use]
pub fn euclidean(hits: usize, steps: usize) -> Vec<bool> {
    let hits = hits.min(steps);
    (0..steps).map(|i| (i * hits) % steps < hits).collect()
}

/// `pattern` décalé pour commencer à son pas `start` (une rotation).
#[must_use]
pub fn rotate(pattern: &[bool], start: usize) -> Vec<bool> {
    let n = pattern.len();
    (0..n).map(|i| pattern[(i + start) % n.max(1)]).collect()
}

/// Un tala : son nom et le groupement de ses temps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tala {
    /// Son nom.
    pub name: &'static str,
    /// Ses groupes de temps.
    pub groups: &'static [u8],
}

/// Les tala d'usage de l'Inde du Nord.
pub const TALAS: [Tala; 4] = [
    Tala {
        name: "teental",
        groups: &[4, 4, 4, 4],
    },
    Tala {
        name: "rupak",
        groups: &[3, 2, 2],
    },
    Tala {
        name: "jhaptal",
        groups: &[2, 3, 2, 3],
    },
    Tala {
        name: "ektal",
        groups: &[2, 2, 2, 2, 2, 2],
    },
];

impl Tala {
    /// Son nombre de temps.
    #[must_use]
    pub fn beats(&self) -> u32 {
        self.groups.iter().map(|&g| u32::from(g)).sum()
    }
}
