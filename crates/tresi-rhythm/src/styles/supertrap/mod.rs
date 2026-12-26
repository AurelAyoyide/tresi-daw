//! Super trap (moteurs 1 à 4, voir `docs/rythmes/SUPER-TRAP.md` ; les moteurs 2 à 4 sont dans `v2.rs` à `v4.rs`).
//! Mesuré sur le kit DEMON DRUMS de `YUNGVLONESMOK`, que l'utilisateur reconnaît comme de la super trap : une 808
//! courte qui monte en fin de cellule, une charleston très dense qui roule en sextolets et en triolets de doubles
//! croches, le clap sur le 3, une snare de remplissage sur une phrase de 4 mesures. Le kit n'a pas de kick.

mod hat;
mod low;
mod snare;
mod v2;
mod v3;
mod v4;
mod weights;

use tresi_core::rng::Rng;
use tresi_core::weights::{Weights, pick};
use tresi_session::groove::Swing;

use crate::draft::{Draft, sort_by_step};
use crate::note::{Extras, Rhythm, TrackKey};
use crate::settings::Settings;
use crate::style::Style;
use crate::styles::common::{CELL, groove, rhythm, stream};
use crate::ticks::straight;
use weights::{VARIANT_808, VARIANT_HAT};

/// Les deux cellules d'une piste, comme dans le kit : A, puis la même, la même avec une autre 2e mesure, ou une autre.
fn pair(rng: &mut Rng, table: &Weights, draw: &mut impl FnMut(&mut Rng) -> Vec<Draft>) -> [Vec<Draft>; 2] {
    let a = draw(rng);
    let b = match pick(rng, table) {
        0 => a.clone(),
        1 => {
            let mut b: Vec<Draft> = a.iter().copied().filter(|n| n.step < 16.0).collect();
            b.extend(draw(rng).into_iter().filter(|n| n.step >= 16.0));
            sort_by_step(&mut b);
            b
        }
        _ => draw(rng),
    };
    [a, b]
}

/// La boucle de 8 mesures : A, B, A, B.
fn place(cells: &[Vec<Draft>; 2]) -> Vec<Draft> {
    (0..4)
        .flat_map(|c: i32| {
            cells[usize::from(c % 2 == 1)].iter().map(move |n| Draft {
                step: n.step + f64::from(c * CELL),
                ..*n
            })
        })
        .collect()
}

/// Les charlestons de la boucle. Au moteur 2, la seconde moitié rejoue les deux cellules avec, souvent, une autre
/// seconde mesure.
fn hat_track(rh: &mut Rng, e: f64, two: bool) -> Vec<Draft> {
    if !two {
        return place(&pair(rh, VARIANT_HAT, &mut |r| hat::cell(r, e)));
    }
    let cells = pair(rh, VARIANT_HAT, &mut |r| v2::hats(r, e));
    let answers = [v2::answer(rh, e, &cells[0]), v2::answer(rh, e, &cells[1])];
    let mut first = place(&cells);
    first.retain(|n| n.step < f64::from(2 * CELL));
    let mut second = place(&answers);
    second.retain(|n| n.step >= f64::from(2 * CELL));
    first.extend(second);
    first
}

/// La snare de la phrase de 4 mesures ; au moteur 2, la seconde snare de chaque cellule par-dessus.
fn snares(rs: &mut Rng, e: f64, two: bool) -> Vec<Draft> {
    let mut out = snare::snare(rs, e);
    if two {
        let seconds = [v2::second(rs), v2::second(rs)];
        out.extend(place(&seconds));
        sort_by_step(&mut out);
        v2::tidy(&mut out, if rs.next_f64() < 0.6 { 0.5 } else { 2.0 / 3.0 }, 72, 3);
    }
    out
}

/// La charleston, l'ouverte et la perc de la boucle.
fn highs(settings: &Settings, e: f64, rng: &dyn Fn(u32) -> Rng) -> (Vec<Draft>, Vec<Draft>, Vec<Draft>) {
    let (mut rh, mut ro, mut rp) = (rng(0x4853), rng(0x4f53), rng(0x5053));
    let (two, four) = (settings.version >= 2, settings.version >= 4);
    let mut hats = hat_track(&mut rh, e, two);
    if settings.version >= 3 {
        v3::spread_rolls(&mut rng(0x5233), e, &mut hats);
    }
    let mut opens = if two {
        v2::opens(&mut ro)
    } else {
        hat::opens(&mut ro, e)
    };
    if four {
        opens = v4::one_open(opens);
    }
    let mut open_track = place(&[opens.clone(), opens]);
    let mut perc = snare::perc(&mut rp, e);
    if four {
        open_track = v4::settle(&mut hats, open_track);
        perc = crate::styles::ornament::ear_candy(&mut rng(0x5034));
    }
    (hats, open_track, perc)
}

/// Une boucle de super trap de 8 mesures, sept pistes.
pub fn generate(settings: &Settings) -> Rhythm {
    let e = settings.e();
    let rng = |salt: u32| stream(settings, salt ^ 0x5354);
    let (mut rk, mut rb, mut rc, mut rs) = (rng(0x4b53), rng(0x4253), rng(0x4353), rng(0x5353));
    let root = settings.root();
    let mut bass = pair(&mut rb, VARIANT_808, &mut |r| low::cell(r, e, root));
    for cell in &mut bass {
        low::hold(&mut rb, cell);
        if settings.version >= 2 {
            v2::tidy(cell, 2.0 / 3.0, 84, 1);
        }
    }
    let kicks = [low::kicks(&mut rk, &bass[0]), low::kicks(&mut rk, &bass[1])];
    let two = settings.version >= 2;
    let (hats, open_track, perc) = highs(settings, e, &rng);
    let clap = snare::clap(&mut rc);
    let snares = snares(&mut rs, e, two);
    let tracks = vec![
        (TrackKey::Kick, straight(place(&kicks))),
        (TrackKey::Clap, straight(place(&[clap.clone(), clap]))),
        (TrackKey::Snare, straight(snares)),
        (TrackKey::Hat, straight(hats)),
        (TrackKey::OpenHat, straight(open_track)),
        (TrackKey::Perc, straight(perc)),
        (TrackKey::Bass808, straight(place(&bass))),
    ];
    let groove = groove(Style::SuperTrap, settings, Swing::STRAIGHT);
    rhythm(Style::SuperTrap, settings, groove, Extras::SuperTrap, tracks)
}
