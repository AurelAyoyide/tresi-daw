//! Des sessions de test : le groove du style, son harmonie, sa mélodie principale.
#![allow(dead_code, reason = "chaque fichier de test n'utilise qu'une partie de ces aides")]
#![allow(
    clippy::missing_panics_doc,
    clippy::must_use_candidate,
    reason = "des aides de test, qui s'arrêtent sur une session invalide"
)]

use tresi_core::rng::Seed;
use tresi_harmony::{HarmonyPlan, plan};
use tresi_melody::ensemble::ensemble;
use tresi_melody::lead::lead;
use tresi_melody::support::Ctx;
use tresi_session::groove::{Groove, Meter, Swing, Tempo};
use tresi_session::layer::{Layer, Role};
use tresi_session::request::{Amount, ChordSource, Request, StartFrom, StyleName};
use tresi_style::{Style, StyleId};

/// Une session de test.
pub struct Case {
    /// La fiche du style.
    pub style: &'static Style,
    /// La graine.
    pub seed: u64,
    /// Le groove.
    pub groove: Groove,
    /// La demande.
    pub request: Request,
    /// L'harmonie.
    pub plan: HarmonyPlan,
    /// La mélodie principale.
    pub lead: Layer,
}

/// Un compte de notes en nombre réel.
fn real(n: usize) -> f64 {
    f64::from(u32::try_from(n).expect("un compte de notes"))
}

/// Le groove du style à `tempo`, sur 8 mesures, avec son swing le plus fort.
pub fn groove(style: &Style, tempo: u32) -> Groove {
    let swing = Swing::new(style.groove.swing.max).expect("swing");
    Groove::new(
        Tempo::new(tempo).expect("tempo"),
        Meter::FOUR_FOUR,
        style.groove.feel,
        swing,
        8,
    )
    .expect("groove")
}

/// La session d'une graine, d'une Énergie et d'un tempo.
pub fn case(style: &'static Style, seed: u64, energy: u32, tempo: u32) -> Case {
    let groove = groove(style, tempo);
    let request = Request {
        style: StyleName::new(style.name).expect("nom"),
        seed: Seed::new(seed).expect("graine"),
        key: None,
        energy: Amount::new(energy).expect("énergie"),
        ambiance: Amount::new(u32::try_from(seed * 37 % 101).expect("petit")).expect("ambiance"),
        start: StartFrom::Melody,
        chords: ChordSource::Automatic,
    };
    let plan = plan(style, &request, groove).expect("harmonie");
    let lead = lead(style, &request, groove, &plan.harmony, plan.melody_scale).expect("mélodie");
    Case {
        style,
        seed,
        groove,
        request,
        plan,
        lead,
    }
}

/// Des sessions de chaque style, à l'Énergie donnée, au tempo par défaut et aux bornes de sa plage.
pub fn cases(energy: u32, seeds: u64) -> Vec<Case> {
    let mut out = Vec::new();
    for id in StyleId::ALL {
        let style = id.style();
        let tempos = [
            style.groove.default_tempo,
            style.groove.tempo.min,
            style.groove.tempo.max,
        ];
        for seed in 0..seeds {
            out.push(case(
                style,
                seed,
                energy,
                tempos[usize::try_from(seed % 3).expect("petit")],
            ));
        }
    }
    out
}

/// Le ressenti mesuré d'une mélodie, comme au moteur 41 : attaques par seconde, durée médiane (s), % de notes d'une
/// croche ou moins, % de notes de deux temps ou plus.
#[derive(Clone, Copy, Debug, Default)]
pub struct Measure {
    /// Attaques par seconde.
    pub attacks_per_second: f64,
    /// Durée médiane, en secondes.
    pub median_seconds: f64,
    /// % de notes d'une croche ou moins.
    pub short_percent: f64,
    /// % de notes de deux temps ou plus.
    pub long_percent: f64,
}

/// Le ressenti mesuré de `layer`.
pub fn measure(layer: &Layer, groove: Groove) -> Measure {
    let seconds_per_tick = 60.0 / f64::from(groove.tempo().bpm()) / 480.0;
    let notes = layer.notes();
    let mut starts: Vec<u32> = notes.iter().map(|n| n.start).collect();
    starts.dedup();
    let mut lengths: Vec<u32> = notes.iter().map(|n| n.length).collect();
    lengths.sort_unstable();
    let share =
        |keep: &dyn Fn(u32) -> bool| 100.0 * real(lengths.iter().filter(|&&l| keep(l)).count()) / real(lengths.len());
    Measure {
        attacks_per_second: real(starts.len()) / (f64::from(groove.loop_ticks()) * seconds_per_tick),
        median_seconds: f64::from(lengths[lengths.len() / 2]) * seconds_per_tick,
        short_percent: share(&|l| l <= 240),
        long_percent: share(&|l| l >= 960),
    }
}

/// La moyenne des mesures de `cases` pour le style `name`.
pub fn mean(cases: &[Case], name: &str) -> Measure {
    let of: Vec<Measure> = cases
        .iter()
        .filter(|c| c.style.name == name)
        .map(|c| measure(&c.lead, c.groove))
        .collect();
    let n = real(of.len());
    Measure {
        attacks_per_second: of.iter().map(|m| m.attacks_per_second).sum::<f64>() / n,
        median_seconds: of.iter().map(|m| m.median_seconds).sum::<f64>() / n,
        short_percent: of.iter().map(|m| m.short_percent).sum::<f64>() / n,
        long_percent: of.iter().map(|m| m.long_percent).sum::<f64>() / n,
    }
}

/// La session telle qu'un compositeur de couche la lit.
pub fn ctx(c: &Case) -> Ctx<'_> {
    Ctx {
        style: c.style,
        request: &c.request,
        groove: c.groove,
        harmony: &c.plan.harmony,
        melody_scale: c.plan.melody_scale,
    }
}

/// Les couches d'accompagnement de la session.
pub fn layers(c: &Case) -> Vec<Layer> {
    ensemble(&ctx(c), &c.lead).expect("couches")
}

/// La couche de `role`, si elle joue.
pub fn of(layers: &[Layer], role: Role) -> Option<&Layer> {
    layers.iter().find(|l| l.role() == role)
}
