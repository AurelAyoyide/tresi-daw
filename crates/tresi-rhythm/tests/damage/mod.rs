//! Des boucles abîmées exprès : ce que la note du moteur unique doit refuser.
// Chaque test n'en utilise qu'une partie.
#![allow(dead_code)]

use tresi_rhythm::{Note, Rhythm, Style, TrackKey, generate, parse_code};

pub const STEP: u32 = 120;
pub const BAR: u32 = 16 * STEP;

/// Une boucle, et une autre du même style pour lui voler des pistes.
pub type Damage = fn(&Rhythm, &Rhythm) -> Rhythm;

/// La boucle `n` d'une écoute : les mêmes graines, énergies et tonalités que `tresi-ecoute`.
pub fn loop_of(style: &str, version: u32, n: u64) -> Rhythm {
    let energy = [30, 50, 80][usize::try_from(n % 3).unwrap_or(0)];
    let known = Style::from_prefix(style).expect("style connu").tempo();
    let tempo = if style == "trap" {
        140
    } else {
        144.clamp(known.min, known.max)
    };
    let code = format!(
        "{style}-{version}-{}-{tempo}-{energy}-{}",
        1_000 + n * 7_919,
        n * 5 % 12
    );
    generate(&parse_code(&code).unwrap_or_else(|e| panic!("{code} : {e}")))
}

fn with(r: &Rhythm, key: TrackKey, change: impl Fn(&[Note]) -> Vec<Note>) -> Rhythm {
    let mut out = r.clone();
    for (k, notes) in &mut out.tracks {
        if *k == key {
            *notes = change(notes);
            notes.sort_by_key(|n| n.start_tick);
        }
    }
    out
}

/// Toutes les pistes, chaque mesure prise à la mesure que `from` donne pour cette piste.
fn bars(r: &Rhythm, from: impl Fn(usize, u32) -> u32) -> Rhythm {
    let mut out = r.clone();
    for (i, (_, notes)) in out.tracks.iter_mut().enumerate() {
        let old = notes.clone();
        *notes = (0..8)
            .flat_map(|bar| {
                let source = from(i, bar);
                old.iter()
                    .filter(move |n| n.start_tick / BAR == source)
                    .map(move |n| Note {
                        start_tick: n.start_tick % BAR + bar * BAR,
                        ..*n
                    })
            })
            .collect();
    }
    out
}

fn shift(r: &Rhythm, key: TrackKey, steps: u32) -> Rhythm {
    with(r, key, |notes| {
        let moved = |n: &Note| Note {
            start_tick: (n.start_tick + steps * STEP) % r.loop_ticks,
            ..*n
        };
        notes.iter().map(moved).collect()
    })
}

fn one_bar(r: &Rhythm, _: &Rhythm) -> Rhythm {
    bars(r, |_, _| 0)
}

fn shuffled(r: &Rhythm, _: &Rhythm) -> Rhythm {
    bars(r, |track, bar| {
        (bar * 3 + 1 + u32::try_from(track).unwrap_or(0) * 2) % 8
    })
}

fn late_kick(r: &Rhythm, _: &Rhythm) -> Rhythm {
    shift(r, TrackKey::Kick, 1)
}

fn moved_clap(r: &Rhythm, _: &Rhythm) -> Rhythm {
    shift(r, TrackKey::Clap, 4)
}

fn late_hats(r: &Rhythm, _: &Rhythm) -> Rhythm {
    shift(r, TrackKey::Hat, 1)
}

fn stolen_bass(r: &Rhythm, other: &Rhythm) -> Rhythm {
    with(r, TrackKey::Bass808, |_| {
        other.track(TrackKey::Bass808).unwrap_or_default().to_vec()
    })
}

fn foreign_sound(r: &Rhythm, _: &Rhythm) -> Rhythm {
    let mut out = r.clone();
    let hats = r.track(TrackKey::Hat).unwrap_or_default().to_vec();
    out.tracks.push((TrackKey::Conga, hats));
    out
}

fn flat(r: &Rhythm, _: &Rhythm) -> Rhythm {
    let mut out = r.clone();
    out.tracks
        .iter_mut()
        .flat_map(|t| &mut t.1)
        .for_each(|n| n.velocity = 100);
    out
}

fn steady_kick(r: &Rhythm, _: &Rhythm) -> Rhythm {
    with(r, TrackKey::Kick, |notes| {
        let on = |beat: u32| Note {
            start_tick: beat * 4 * STEP,
            ..notes[0]
        };
        (0..32).map(on).collect()
    })
}

fn wrong_key(r: &Rhythm, _: &Rhythm) -> Rhythm {
    with(r, TrackKey::Bass808, |notes| {
        notes
            .iter()
            .map(|n| Note {
                midi: n.midi + 11,
                ..*n
            })
            .collect()
    })
}

fn kick_and_hats_swapped(r: &Rhythm, _: &Rhythm) -> Rhythm {
    let (kick, hat) = (TrackKey::Kick, TrackKey::Hat);
    let out = with(r, kick, |_| r.track(hat).unwrap_or_default().to_vec());
    with(&out, hat, |_| r.track(kick).unwrap_or_default().to_vec())
}

/// Les dégâts que la note doit refuser.
pub const DAMAGES: &[(&str, Damage)] = &[
    ("une mesure copiée partout", one_bar),
    ("mesures mélangées piste par piste", shuffled),
    ("grosse caisse en retard d'une double croche", late_kick),
    ("clap déplacé d'un temps", moved_clap),
    ("charleston en retard d'une double croche", late_hats),
    ("basse d'une autre boucle", stolen_bass),
    ("son étranger", foreign_sound),
    ("vélocités plates", flat),
    ("grosse caisse sur chaque temps", steady_kick),
    ("basse fausse", wrong_key),
    ("kick et charleston échangés", kick_and_hats_swapped),
];

fn too_fast(r: &Rhythm, _: &Rhythm) -> Rhythm {
    Rhythm {
        tempo: 200,
        ..r.clone()
    }
}

fn off_the_grid(r: &Rhythm, _: &Rhythm) -> Rhythm {
    with(r, TrackKey::Snare, |_| {
        let hit = |i: u32| Note {
            start_tick: i * BAR + 1_447,
            ..r.track(TrackKey::Clap).unwrap_or_default()[0]
        };
        (0..8).map(hit).collect()
    })
}

fn early_rolls(r: &Rhythm, _: &Rhythm) -> Rhythm {
    with(r, TrackKey::Hat, |notes| {
        let extra = (0..8).map(|bar| Note {
            start_tick: bar * BAR + 3 * STEP + 60,
            ..notes[0]
        });
        notes.iter().copied().chain(extra).collect()
    })
}

fn open_on_clap(r: &Rhythm, _: &Rhythm) -> Rhythm {
    with(r, TrackKey::OpenHat, |_| {
        r.track(TrackKey::Clap).unwrap_or_default().to_vec()
    })
}

/// Des dégâts d'une seule dimension, pour vérifier que chacune baisse.
pub const LIGHT: &[(&str, Damage)] = &[
    ("trop rapide", too_fast),
    ("snare hors de la grille", off_the_grid),
    ("roulements hors des croches", early_rolls),
    ("ouverte sur le clap", open_on_clap),
];
