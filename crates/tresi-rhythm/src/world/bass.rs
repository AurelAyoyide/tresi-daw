//! La basse du moteur commun : sur les kicks (808), ou sa propre ligne (log drum, basse du reggaeton).

use tresi_core::convert::count;
use tresi_core::rng::Rng;

use crate::draft::Draft;
use crate::styles::common::{chance, index, vel};
use crate::world::play;
use crate::world::spec::{Bass, Fill, Part, Spec};

/// Les notes d'une cellule de deux mesures : la fondamentale d'abord, puis tirées dans `degrees` (la première y
/// revient une fois sur deux). Une note par cellule et par coup, la même suite pour les quatre cellules.
fn pitches(rng: &mut Rng, degrees: &[i32], count: usize) -> Vec<i32> {
    (0..count)
        .map(|i| {
            if i == 0 || degrees.len() < 2 || chance(rng, 0.5) {
                degrees.first().copied().unwrap_or_default()
            } else {
                degrees[index(rng, degrees.len())]
            }
        })
        .collect()
}

/// Comment la ligne de notes suit la boucle.
#[derive(Clone, Copy, Debug)]
pub enum Form {
    /// La même suite de notes dans les quatre cellules.
    Repeated,
    /// Une suite par section, dans cet ordre : B et C gardent la première mesure de A et répondent dans la seconde.
    Answered(play::Order),
}

/// Les suites de A, B et C.
fn answers(rng: &mut Rng, tune: &[i32], degrees: &[i32]) -> Vec<Vec<i32>> {
    let mut out = vec![tune.to_vec()];
    for _ in 0..2 {
        let mut answer = tune[..16].to_vec();
        answer.extend((0..16).map(|_| degrees[index(rng, degrees.len())]));
        out.push(answer);
    }
    out
}

/// Les notes tenues sur les départs `starts` (triés), chacune jusqu'au départ suivant, `most` pas au plus.
fn held(rng: &mut Rng, starts: &[f64], spec: &Spec, root: i32, most: f64, glide: u8, form: Form) -> Vec<Draft> {
    let tune = pitches(rng, spec.degrees, 32);
    let tunes = match form {
        Form::Repeated => vec![tune],
        Form::Answered(_) => answers(rng, &tune, spec.degrees),
    };
    let mut out: Vec<Draft> = Vec::new();
    for (i, &step) in starts.iter().enumerate() {
        let next = starts.get(i + 1).copied().unwrap_or(128.0);
        let len = (next - step).min(most).max(0.5);
        let section = match form {
            Form::Repeated => 0,
            Form::Answered(order) => order[count((step / 32.0).floor()).min(3)],
        };
        let at = tunes[section][count((step % 32.0).floor()) % 32];
        let midi = root + at;
        let mut note = Draft::held(step, len, midi, vel(rng, 100, 118));
        if let Some(prev) = out.last()
            && prev.midi != midi
            && chance(rng, f64::from(glide) / 100.0)
        {
            note.glide_from = Some(prev.midi);
        }
        out.push(note);
    }
    out
}

/// La partie d'une ligne de basse écrite en poids.
const fn own(steps: [u8; 32]) -> Part {
    Part {
        key: crate::note::TrackKey::Bass808,
        steps,
        strong: (100, 118),
        weak: (90, 110),
        vary: 25,
        fill: Fill::None,
        presence: 100,
        push: [0; 4],
    }
}

/// La basse de la boucle, d'après les kicks déjà joués. `form` dit si ses notes changent avec les sections.
pub fn line(
    rng: &mut Rng,
    spec: &Spec,
    kicks: &[Draft],
    root: i32,
    e: f64,
    order: play::Order,
    form: Form,
) -> Vec<Draft> {
    match spec.bass {
        Bass::None => Vec::new(),
        Bass::OnKicks { most, glide } => {
            let mut starts: Vec<f64> = kicks.iter().map(|k| k.step).collect();
            starts.sort_by(f64::total_cmp);
            starts.dedup();
            held(rng, &starts, spec, root, f64::from(most), glide, form)
        }
        Bass::Written { notes } => notes
            .iter()
            .map(|&(at, len, semi)| {
                let (step, len) = (f64::from(at) / 6.0, f64::from(len) / 6.0);
                Draft::held(step, len, root + i32::from(semi), vel(rng, 100, 118))
            })
            .collect(),
        Bass::Own { steps, len, glide } => {
            let mut starts: Vec<f64> = play::track(rng, &own(steps), e, order).iter().map(|n| n.step).collect();
            starts.sort_by(f64::total_cmp);
            held(rng, &starts, spec, root, f64::from(len), glide, form)
        }
    }
}
