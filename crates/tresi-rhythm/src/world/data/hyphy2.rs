//! Le hyphy (Bay Area, 2004-2008), version 2 : six modèles, un par morceau. La version 1 venait de guides écrits
//! (kick qui rebondit, charleston en croches) ; la version 2 lit la grille dans le son (flux de la page enregistré,
//! daté à l'échantillon, énergie en trois bandes repliée sur 16 et 32 pas, clap calé sur 4 et 12, le 1 là où le grave
//! frappe le plus).
//!
//! Ce que les six morceaux disent ensemble : 99 à 105 BPM ; clap sur 2 et 4 ; kick sur le 1, puis 6 ou 10, avec des
//! coups décalés vers 13 et 14 ; des percussions syncopées (3, 6-7, 9-11) ; presque pas de charleston (la bande aiguë
//! ne montre pas de croches régulières, au contraire de la version 1). Aucun tuto de batterie hyphy ne passe 30 k
//! vues : les morceaux sont la source. Voir `docs/rythmes/RAP-2000.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, Perc, Snare};
use crate::world::data::grid::{BACKBEAT, GHOST, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Part, Spec, cell, part, two};

/// Les pistes, celles de la version 1.
const TRACKS: &[TrackKey] = &[Kick, Clap, Snare, Hat, Perc, Bass808];

/// Le kick de deux mesures d'un morceau.
const fn kick(steps: [u8; 32]) -> Part {
    Part {
        vary: 40,
        ..cell(Kick, steps, LOUD, MID)
    }
}

/// Le clap sur 2 et 4.
const CLAP: Part = part(Clap, BACKBEAT, LOUD, MID);

/// Une piste de deux mesures, présente dans `presence` % des boucles.
const fn light(key: TrackKey, steps: [u8; 32], presence: u8) -> Part {
    Part {
        presence,
        vary: 50,
        ..cell(key, steps, MID, SOFT)
    }
}

/// Une piste qui ne joue pas dans ce modèle.
const fn off(key: TrackKey) -> Part {
    Part {
        presence: 0,
        ..part(key, [0; 16], SOFT, GHOST)
    }
}

/// Un modèle : la 808 sur les kicks, qui glisse un peu ; droit.
const fn model(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: TRACKS,
        parts,
        bass: Bass::OnKicks { most: 6, glide: 20 },
        swing: 50,
        degrees: &[0, 0, 7, 5, 10],
    }
}

/// « Hyphy » (The Federation, prod. Rick Rock, instrumentale `foE-Tr6d3_U`, 99 BPM, très net) : kick 0 et 12, de
/// petits 9 et 10 ; les percussions syncopées 3, 7, 9, 11 dans chaque mesure ; pas de charleston.
pub const FEDERATION: Spec = model(&[
    kick(two(plus(at(&[0, 12], 100), &[9, 10], 40), at(&[0, 12], 100))),
    CLAP,
    off(Snare),
    off(Hat),
    light(Perc, two(at(&[3, 7, 9, 11], 100), at(&[3, 7, 9, 11], 100)), 100),
]);

/// « Tell Me When to Go » (E-40, Keak da Sneak, instrumentale `os_e9V7lmEY`, 263 k, 105 BPM) : kick sur le 1, de
/// petits 3 et 6 ; un coup sur 3 juste avant le clap ; percussions 9 et 10.
const TELL: Spec = model(&[
    kick(two(plus(at(&[0], 100), &[3, 6], 50), plus(at(&[0], 100), &[6, 12], 40))),
    CLAP,
    light(Snare, two(at(&[3], 70), at(&[3], 70)), 70),
    light(Hat, two(at(&[15], 40), at(&[15], 40)), 40),
    light(
        Perc,
        two(plus(at(&[10], 100), &[9], 50), plus(at(&[9, 10], 100), &[8], 40)),
        100,
    ),
]);

/// « Super Hyphy » (Keak da Sneak, instrumentale `aHeichd-DwM`, 103 BPM, très net) : kick 0, 6, 10, des coups
/// décalés 13 et 14 ; percussions 6 et 10.
const SUPER: Spec = model(&[
    kick(two(
        plus(at(&[0, 6, 10], 100), &[13, 14], 50),
        plus(at(&[0, 6, 10], 100), &[14], 50),
    )),
    CLAP,
    off(Snare),
    off(Hat),
    light(
        Perc,
        two(plus(at(&[6, 10], 99), &[14], 40), plus(at(&[6, 10], 99), &[11], 40)),
        80,
    ),
]);

/// « U and Dat » (E-40, T-Pain, instrumentale `Epi8cFsHhBw`, 128 k, 100 BPM, très net) : le grave frappe surtout la
/// croche après le 1 (pas 2), le 1 reste doux, de rares 8, 10, 13 ; charleston légère sur les noires.
const UANDDAT: Spec = model(&[
    kick(two(
        plus(plus(at(&[0], 99), &[2], 100), &[10], 35),
        plus(plus(at(&[0], 99), &[2], 100), &[8, 13], 30),
    )),
    CLAP,
    off(Snare),
    light(
        Hat,
        two(
            plus(at(&[0, 4, 8, 12], 60), &[10], 40),
            plus(at(&[0, 4, 8, 12], 60), &[14], 40),
        ),
        70,
    ),
    off(Perc),
]);

/// « Vans » (The Pack, instrumentale `KXtM7NLrC58`, 181 k, 102 BPM, très net) : presque vide ; kick 0 et 10, un 14,
/// un coup grave sous le premier clap.
const VANS: Spec = model(&[
    kick(two(
        plus(at(&[0, 10], 100), &[4, 14], 50),
        plus(at(&[0, 10], 100), &[4, 11, 14], 40),
    )),
    CLAP,
    off(Snare),
    off(Hat),
    light(Perc, two([0; 16], at(&[14], 40)), 40),
]);

/// « Super Sic wit It » (Mistah F.A.B., E-40, Turf Talk, `8VEzlLBINd4`, 608 k, 100 BPM, lu sous la voix) : kick 0
/// et 10, des 11 et 13 ; percussions 6, 7, 9.
const SICWIDIT: Spec = model(&[
    kick(two(
        plus(at(&[0, 10], 100), &[11, 13], 60),
        plus(at(&[0, 10], 100), &[7, 13], 50),
    )),
    CLAP,
    off(Snare),
    off(Hat),
    light(
        Perc,
        two(plus(at(&[6, 9], 100), &[7], 60), plus(at(&[6, 9], 100), &[3, 7], 50)),
        100,
    ),
]);

/// Les modèles de la version 2 ; le premier est la fiche de la version.
pub const MODELS: &[&Spec] = &[&FEDERATION, &TELL, &SUPER, &UANDDAT, &VANS, &SICWIDIT];

#[cfg(test)]
mod tests {
    use super::{CLAP, FEDERATION, MODELS, kick, light, model, off};
    use crate::note::TrackKey::{Hat, Perc, Snare};

    #[test]
    fn the_builders_give_the_first_model() {
        let parts = [
            kick(FEDERATION.parts[0].steps),
            CLAP,
            off(Snare),
            off(Hat),
            light(Perc, FEDERATION.parts[4].steps, 100),
        ];
        assert_eq!(parts[0].steps, FEDERATION.parts[0].steps);
        assert_eq!(parts[2].presence, 0);
        let leaked: &'static [_] = Box::leak(Box::new(parts));
        assert_eq!(model(leaked).tracks, FEDERATION.tracks);
        assert!(
            MODELS
                .iter()
                .all(|m| m.tracks == FEDERATION.tracks && m.parts.len() == 5)
        );
    }
}
