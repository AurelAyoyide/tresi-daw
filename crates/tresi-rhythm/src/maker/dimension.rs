//! Les dimensions d'une boucle, et la preuve que la fiche en donne. `docs/rythmes/ANGLES-MORTS.md` a une ligne par
//! dimension (`tests/maker_registre.rs`).

use crate::maker::sheet::{Proof, Sheet};

/// Une dimension d'une boucle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs, reason = "chaque nom est expliqué dans `label`")]
pub enum Dimension {
    Instruments,
    Tempo,
    Meter,
    Swing,
    Push,
    Density,
    Skeleton,
    Low,
    Pitch,
    Backbeat,
    Hats,
    Rolls,
    Colours,
    Links,
    Forces,
    Forms,
    Answer,
    Touches,
    Endings,
    Energy,
    Variety,
    Rules,
}

impl Dimension {
    /// Toutes les dimensions.
    pub const ALL: [Self; 22] = [
        Self::Instruments,
        Self::Tempo,
        Self::Meter,
        Self::Swing,
        Self::Push,
        Self::Density,
        Self::Skeleton,
        Self::Low,
        Self::Pitch,
        Self::Backbeat,
        Self::Hats,
        Self::Rolls,
        Self::Colours,
        Self::Links,
        Self::Forces,
        Self::Forms,
        Self::Answer,
        Self::Touches,
        Self::Endings,
        Self::Energy,
        Self::Variety,
        Self::Rules,
    ];

    /// Son nom dans le registre.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Instruments => "instruments",
            Self::Tempo => "tempo",
            Self::Meter => "mesure",
            Self::Swing => "swing",
            Self::Push => "décalages",
            Self::Density => "densité",
            Self::Skeleton => "grosse caisse",
            Self::Low => "basse avec la grosse caisse",
            Self::Pitch => "hauteurs et glissés",
            Self::Backbeat => "contretemps et appels",
            Self::Hats => "charleston",
            Self::Rolls => "roulements",
            Self::Colours => "percussions et couleurs",
            Self::Links => "liens entre pistes",
            Self::Forces => "vélocités",
            Self::Forms => "forme sur 8 mesures",
            Self::Answer => "contenu de B et C",
            Self::Touches => "retouches A′",
            Self::Endings => "fin de phrase",
            Self::Energy => "énergie",
            Self::Variety => "variété entre boucles",
            Self::Rules => "règles propres au style",
        }
    }
}

impl Sheet {
    /// La preuve d'une dimension ; pour les instruments, la plus faible de ses sons.
    #[must_use]
    pub fn proof(&self, dimension: Dimension) -> Proof {
        match dimension {
            Dimension::Instruments => self.weakest_sound(),
            Dimension::Tempo => self.tempo.proof,
            Dimension::Meter => self.meter.proof,
            Dimension::Swing => self.swing.proof,
            Dimension::Push => self.push.proof,
            Dimension::Density => self.density.proof,
            Dimension::Skeleton => self.skeleton.proof,
            Dimension::Low => self.low.proof,
            Dimension::Pitch => self.pitch.proof,
            Dimension::Backbeat => self.backbeat.proof,
            Dimension::Hats => self.hats.proof,
            Dimension::Rolls => self.rolls.proof,
            Dimension::Colours => self.colours.proof,
            Dimension::Links => self.links.proof,
            Dimension::Forces => self.forces.proof,
            Dimension::Forms => self.forms.proof,
            Dimension::Answer => self.answer.proof,
            Dimension::Touches => self.touches.proof,
            Dimension::Endings => self.endings.proof,
            Dimension::Energy => self.energy.proof,
            Dimension::Variety => self.variety.proof,
            Dimension::Rules => self.rules.proof,
        }
    }

    fn weakest_sound(&self) -> Proof {
        let rank = |p: &Proof| match p {
            Proof::Unverified(_) => 0,
            Proof::Heard(_) => 1,
            Proof::Read(_) => 2,
            Proof::Measured { .. } => 3,
        };
        self.sounds
            .iter()
            .map(|s| s.proof)
            .min_by_key(rank)
            .unwrap_or(Proof::Unverified("aucun son déclaré"))
    }

    /// Les dimensions non vérifiées, et pourquoi : ce que la fiche suppose, à montrer.
    #[must_use]
    pub fn unverified(&self) -> Vec<(Dimension, &'static str)> {
        Dimension::ALL
            .into_iter()
            .filter_map(|d| match self.proof(d) {
                Proof::Unverified(why) => Some((d, why)),
                _ => None,
            })
            .collect()
    }
}
