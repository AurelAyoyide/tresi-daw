//! Le son d'une piste selon son nom : un échantillon des dossiers de FL Studio pour la batterie et la 808, un petit
//! synthé intégré pour la mélodie et les couches.

/// Le timbre du synthé intégré.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Timbre {
    /// Une note qui s'éteint, comme un piano (mélodie, accords, doublure).
    Keys,
    /// Une note pincée, courte (arpège, contre-mélodie).
    Pluck,
    /// Une note lente à venir, tenue (nappe).
    Pad,
    /// Une basse ronde (la basse du boom bap).
    Bass,
}

/// Ce qui joue une piste.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Kick,
    Snare,
    Clap,
    Hat,
    OpenHat,
    Perc,
    /// Les effets du hood trap (impacts).
    Fx,
    Bass808,
    Tone(Timbre),
}

impl Kind {
    /// Le son d'une piste de `tresi-ecoute`, d'après son nom.
    pub fn of(name: &str) -> Self {
        match name {
            "kick" => Self::Kick,
            "snare" => Self::Snare,
            "clap" => Self::Clap,
            "hihat" => Self::Hat,
            "openhat" => Self::OpenHat,
            "perc" => Self::Perc,
            "fx" => Self::Fx,
            "808" => Self::Bass808,
            "basse" => Self::Tone(Timbre::Bass),
            "nappe" => Self::Tone(Timbre::Pad),
            "arpege" | "contre-melodie" => Self::Tone(Timbre::Pluck),
            _ => Self::Tone(Timbre::Keys),
        }
    }

    /// Les dossiers d'échantillons à essayer, dans l'ordre, sous le dossier `Packs` de FL Studio ; aucun pour le
    /// synthé. Le boom bap prend d'abord le kit boom bap de Clark Audio. Les dossiers `Drums` de FL Studio ne servent
    /// pas : leurs WAV sont compressés en Ogg Vorbis, illisibles ici.
    pub const fn folders(self, boom_bap: bool) -> &'static [&'static str] {
        match (self, boom_bap) {
            (Self::Kick, true) => &["Clark Audio - Boom Bap Drum Kit/Drum Hits/Kicks", "Aurel kits/KICKS"],
            (Self::Snare, true) => &["Clark Audio - Boom Bap Drum Kit/Drum Hits/Snares", "Aurel kits/SNARES"],
            (Self::Hat, true) => &[
                "Clark Audio - Boom Bap Drum Kit/Drum Hits/Hi Hats",
                "Aurel kits/HI HATS",
            ],
            (Self::OpenHat, true) => &[
                "Clark Audio - Boom Bap Drum Kit/Drum Hits/Open Hats",
                "Aurel kits/OPEN HATS",
            ],
            (Self::Kick, _) => &["Aurel kits/KICKS"],
            (Self::Snare, _) => &["Aurel kits/SNARES", "Aurel kits/CLAPS"],
            (Self::Clap, _) => &["Aurel kits/CLAPS", "Aurel kits/SNARES"],
            (Self::Hat, _) => &["Aurel kits/HI HATS"],
            (Self::OpenHat, _) => &["Aurel kits/OPEN HATS"],
            (Self::Perc, _) => &["Aurel kits/PERCS"],
            (Self::Fx, _) => &["Aurel kits/RISER_FX", "Aurel kits/PERCS"],
            (Self::Bass808, _) => &["Aurel kits/808s"],
            (Self::Tone(_), _) => &[],
        }
    }

    /// Vrai si la piste joue un échantillon.
    pub const fn sampled(self) -> bool {
        !matches!(self, Self::Tone(_))
    }
}

#[cfg(test)]
mod tests {
    use super::{Kind, Timbre};

    #[test]
    fn every_track_of_the_listening_loops_has_a_sound() {
        assert_eq!(Kind::of("kick"), Kind::Kick);
        assert_eq!(Kind::of("openhat"), Kind::OpenHat);
        assert_eq!(Kind::of("808"), Kind::Bass808);
        assert_eq!(Kind::of("nappe"), Kind::Tone(Timbre::Pad));
        assert_eq!(Kind::of("melodie"), Kind::Tone(Timbre::Keys));
        assert!(Kind::Snare.sampled() && !Kind::of("accords").sampled());
        assert_eq!(Kind::of("doublure").folders(false), &[] as &[&str]);
        assert!(
            Kind::Snare.folders(true)[0].starts_with("Clark Audio"),
            "le boom bap a son kit"
        );
    }
}
