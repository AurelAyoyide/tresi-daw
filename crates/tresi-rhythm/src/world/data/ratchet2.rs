//! Le ratchet, version 2 : sept modèles, un par morceau de DJ Mustard. La version 1 tirait le kick entre deux grilles
//! de tutos ; la version 2 lit la grille dans le son des instrumentales (enregistrement exact du flux de la page,
//! énergie en trois bandes repliée sur 16 et 32 pas, clap calé sur 4 et 12, le 1 là où le grave frappe le plus).
//!
//! Tempos relus (très nets) : « Rack City » 99, « Who Do You Love » 96,5, « Toot It and Boot It » 95, « My Nigga »
//! 85,5, « I'm Different » 98, « Bitches Ain't Shit » 92,5, « Show Me » 98 ; la version 1 les lisait 1,5 % trop
//! haut. Ce que les morceaux disent ensemble : clap 4 et 12 partout ; kick 0, 6, 10 dans cinq sur sept ; charleston
//! en croches (plus légère sur « I'm Different » et « Show Me ») ; le « hey » sur les contretemps 2, 6, 10, 14 dans
//! quatre. Voir `docs/rythmes/RAP-2000.md`.

use crate::note::TrackKey::{self, Bass808, Clap, Hat, Kick, OpenHat, Perc};
use crate::world::data::grid::{EIGHTHS, LOUD, MID, SOFT, at, plus};
use crate::world::spec::{Bass, Fill, Part, Spec, cell, part, two};

/// Les pistes, celles de la version 1.
const TRACKS: &[TrackKey] = &[Kick, Clap, Hat, OpenHat, Perc, Bass808];

/// Le kick de deux mesures d'un morceau.
const fn kick(steps: [u8; 32]) -> Part {
    Part {
        vary: 35,
        ..cell(Kick, steps, LOUD, MID)
    }
}

/// Le clap sur 2 et 4, un roulement en fin de phrase (refait de « Rack City »).
const CLAP: Part = Part {
    fill: Fill::PhraseEnd,
    ..part(Clap, at(&[4, 12], 100), LOUD, MID)
};

/// La charleston d'un morceau, avec ses roulements en triples croches.
const fn hat(bar: [u8; 16], most: u8) -> Part {
    Part {
        fill: Fill::Rolls { most, triplet: false },
        ..part(Hat, bar, MID, SOFT)
    }
}

/// L'ouverte rare sur 6 (`ListenUpJames`).
const fn open(presence: u8) -> Part {
    Part {
        presence,
        ..part(OpenHat, at(&[6], 35), MID, SOFT)
    }
}

/// Le « hey » sur la piste perc, présent dans `presence` % des boucles.
const fn hey(bar: [u8; 16], presence: u8) -> Part {
    Part {
        presence,
        vary: 60,
        ..part(Perc, bar, MID, SOFT)
    }
}

/// Un modèle : la 808 sur les kicks, courte, qui glisse peu ; droit.
const fn model(parts: &'static [Part]) -> Spec {
    Spec {
        tracks: TRACKS,
        parts,
        bass: Bass::OnKicks { most: 6, glide: 10 },
        swing: 50,
        degrees: &[0, 0, 3, 7, 10, 5],
    }
}

/// « Rack City » (Tyga, `b3Iv24g-Yv0`, 11 M, 99 BPM) : kick 0, 6, 10, un 12 une mesure sur deux ; croches, le 3 plus
/// léger ; « hey » 6, 10, 14.
pub const RACK: Spec = model(&[
    kick(two(at(&[0, 6, 10], 100), plus(at(&[0, 6, 10], 100), &[12], 50))),
    CLAP,
    hat(plus(EIGHTHS, &[8], 60), 2),
    open(30),
    hey(plus(at(&[6, 10, 14], 100), &[2], 50), 70),
]);

/// « Who Do You Love » (YG, `umf28wE-ckw`, 102 k, 96,5 BPM) : kick 0, 8, 14 et un 1 collé ; charleston sur les noires,
/// croches plus douces ; « hey » 6, 10, 14.
const LOVE: Spec = model(&[
    kick(two(
        plus(at(&[0, 8], 100), &[1, 14], 60),
        plus(at(&[0, 8, 14], 100), &[6, 11], 40),
    )),
    CLAP,
    hat(plus(at(&[0, 4, 8, 12], 100), &[2, 6, 10, 14], 60), 2),
    open(40),
    hey(at(&[6, 10, 14], 60), 60),
]);

/// « Toot It and Boot It » (YG, `pFCUususxXI`, 95 BPM) : kick 0, 7, 10 ; croches pleines avec 11 et 15 ; un coup de
/// voix sur 10.
const TOOT: Spec = model(&[
    kick(two(
        plus(at(&[0, 7], 100), &[10], 60),
        plus(at(&[0, 7, 10], 100), &[3], 30),
    )),
    CLAP,
    hat(plus(EIGHTHS, &[11, 15], 40), 3),
    open(40),
    hey(at(&[10], 60), 50),
]);

/// « My Nigga » (YG, `xZjNVQG9dmE`, 85,5 BPM) : kick 0, 6, 10 ; croches ; le chant sur 10.
const MYN: Spec = model(&[
    kick(two(at(&[0, 6, 10], 100), plus(at(&[0, 6, 10], 100), &[11], 50))),
    CLAP,
    hat(plus(EIGHTHS, &[15], 30), 2),
    open(30),
    hey(at(&[10], 100), 70),
]);

/// « I'm Different » (2 Chainz, `i7Hqo9RZQ5w`, 5,6 M, 98 BPM) : kick 0, 6, 10 ; le piano tient le haut, charleston
/// légère sur les noires, 6 et 10.
const DIFFERENT: Spec = model(&[
    kick(two(at(&[0, 6, 10], 100), plus(at(&[0, 6, 10], 100), &[4], 40))),
    CLAP,
    hat(plus(at(&[0, 4, 8, 12], 70), &[6, 10], 50), 2),
    open(0),
    hey(at(&[6, 14], 40), 30),
]);

/// « Bitches Ain't Shit » (YG, Tyga, Nipsey Hussle, `xRyGYYCzgLU`, 117 k, 92,5 BPM) : kick 0, 6, 10 ; croches ; le
/// « hey » sur les quatre contretemps.
const BAS: Spec = model(&[
    kick(two(
        plus(at(&[0, 6, 10], 100), &[12], 50),
        plus(at(&[0, 6, 10], 100), &[2, 4], 30),
    )),
    CLAP,
    hat(plus(EIGHTHS, &[11], 40), 3),
    open(30),
    hey(at(&[2, 6, 10, 14], 100), 70),
]);

/// « Show Me » (Kid Ink, `5aoejNybQJo`, 2,7 M, 98 BPM) : kick 0, 6, de petits 3, 10, 13 ; charleston légère ; « hey »
/// 6, 10, 14.
const SHOW: Spec = model(&[
    kick(two(
        plus(at(&[0, 6], 100), &[3, 10], 60),
        plus(at(&[0, 6, 10], 100), &[13], 50),
    )),
    CLAP,
    hat(plus(at(&[0, 4, 8, 12], 70), &[2, 6, 10, 14], 40), 2),
    open(30),
    hey(at(&[6, 10, 14], 70), 60),
]);

/// Les modèles de la version 2 ; le premier est la fiche de la version.
pub const MODELS: &[&Spec] = &[&RACK, &LOVE, &TOOT, &MYN, &DIFFERENT, &BAS, &SHOW];

#[cfg(test)]
mod tests {
    use super::{RACK, hat, hey, kick, model, open};
    use crate::world::data::grid::{EIGHTHS, at};

    #[test]
    fn the_builders_give_the_first_model() {
        let parts = [
            kick(RACK.parts[0].steps),
            RACK.parts[1],
            hat(EIGHTHS, 2),
            open(30),
            hey(at(&[6, 10, 14], 100), 70),
        ];
        assert_eq!(parts[0].steps, RACK.parts[0].steps);
        assert_eq!(open(30).presence, RACK.parts[3].presence);
        assert_eq!(hey(at(&[6, 10, 14], 100), 70).presence, 70);
        let leaked: &'static [_] = Box::leak(Box::new(parts));
        assert_eq!(model(leaked).tracks, RACK.tracks);
    }
}
