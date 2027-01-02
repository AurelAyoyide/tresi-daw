//! Des sessions de test : le groove du style, son harmonie, sa mélodie principale.
#![allow(dead_code, reason = "chaque fichier de test n'utilise qu'une partie de ces aides")]
#![allow(
    clippy::missing_panics_doc,
    clippy::must_use_candidate,
    reason = "des aides de test, qui s'arrêtent sur une session invalide"
)]

use tresi_core::rng::Seed;
use tresi_harmony::{HarmonyPlan, plan};
use tresi_melody::bass::shared_bass;
use tresi_melody::ensemble::ensemble;
use tresi_melody::lead::lead;
use tresi_melody::support::Ctx;
use tresi_rhythm::{generate, parse_code};
use tresi_session::drums::Drums;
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
        style.groove.feel(),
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
    let lead = lead(
        style,
        &request,
        groove,
        &Drums::none(),
        &plan.harmony,
        plan.melody_scale,
    )
    .expect("mélodie");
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
            style.groove.tempo().default,
            style.groove.tempo().min,
            style.groove.tempo().max,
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

pub use tresi_checks::feel::{Feel as Measure, feel as measure};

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

/// Des 808 de drill (2 et 3) et de trap, avec leurs glissés.
pub fn basses() -> Vec<(Layer, Groove)> {
    let mut out = Vec::new();
    for (id, code, version) in [
        (StyleId::UkDrill, "drill", 1),
        (StyleId::UkDrill, "drill", 3),
        (StyleId::Trap, "trap", 1),
    ] {
        let style = id.style();
        for seed in 1..40_u64 {
            let text = format!(
                "{code}-{version}-{}-140-{}-{}",
                seed * 7_919,
                (seed * 13) % 101,
                seed % 12
            );
            let rhythm = generate(&parse_code(&text).unwrap_or_else(|e| panic!("{text} : {e}")));
            let request = Request {
                style: StyleName::new(style.name).expect("nom"),
                seed: Seed::new(seed).expect("graine"),
                key: None,
                energy: Amount::MIDDLE,
                ambiance: Amount::MIDDLE,
                start: StartFrom::Rhythm,
                chords: ChordSource::Automatic,
            };
            let harmony = plan(style, &request, rhythm.groove).expect("harmonie").harmony;
            out.push((shared_bass(&rhythm, &harmony).expect("basse"), rhythm.groove));
        }
    }
    out
}

/// La ligne du dessus de chaque phrase de la mélodie principale, comme on la mesure sur les kits : chaque attaque
/// (en ticks depuis le début de la phrase) et la note la plus haute qu'elle joue ; puis la durée d'une phrase en ticks.
pub fn top_line(c: &Case) -> (u32, Vec<Vec<(u32, u8)>>) {
    let g = tresi_melody::lead::grid::Grid::of(c.groove, &c.style.melody);
    let span = g.phrase_cells * g.cell * 120;
    let phrase = |k: usize| {
        let from = u32::try_from(k).expect("petit") * span;
        let mut line: Vec<(u32, u8)> = Vec::new();
        for n in c.lead.notes().iter().filter(|n| (from..from + span).contains(&n.start)) {
            match line.iter_mut().find(|(t, _)| *t == n.start - from) {
                Some(top) => top.1 = top.1.max(n.pitch.value()),
                None => line.push((n.start - from, n.pitch.value())),
            }
        }
        line.sort_unstable();
        line
    };
    (span, (0..g.phrases()).map(phrase).collect())
}

/// Vrai si la phrase `b` reprend la phrase `a` : même rythme et au plus deux notes changées (une par mesure de
/// batterie, moins de la moitié des notes). Depuis le 2026-12-26, une reprise n'est jamais une copie : elle change une
/// note par mesure (A devient A'), car les mesures rejouées note pour note « font type beat » à l'oreille de
/// l'utilisateur.
pub fn replays(a: &[(u32, u8)], b: &[(u32, u8)]) -> bool {
    let same_rhythm = a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.0 == y.0);
    let changed = a.iter().zip(b).filter(|(x, y)| x.1 != y.1).count();
    same_rhythm && changed <= 2 && changed * 2 < a.len()
}

/// Les sessions de [`cases`] dont la mélodie est en phrases : la mélodie rapide (l'ostinato de UK drill) a ses
/// propres mesures (`tests/ostinato.rs`).
pub fn phrased(energy: u32, seeds: u64) -> Vec<Case> {
    let all = cases(energy, seeds);
    all.into_iter()
        .filter(|c| !tresi_melody::lead::fast(c.style, &c.request))
        .collect()
}
