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
    Rim,
    Shaker,
    Conga,
    Tom,
    Cowbell,
    Snap,
    Timbal,
    Bongo,
    Triangle,
    Tambourine,
    Crash,
    Stomp,
    Voice,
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
            "voix" => Self::Voice,
            "claquement" => Self::Snap,
            "timbal" => Self::Timbal,
            "bongo" => Self::Bongo,
            "triangle" => Self::Triangle,
            "tambourin" => Self::Tambourine,
            "crash" => Self::Crash,
            "stomp" => Self::Stomp,
            "808" | "log-drum" => Self::Bass808,
            "rim" => Self::Rim,
            "shaker" => Self::Shaker,
            "conga" => Self::Conga,
            "tom" => Self::Tom,
            "cowbell" => Self::Cowbell,
            "basse" => Self::Tone(Timbre::Bass),
            "nappe" => Self::Tone(Timbre::Pad),
            "arpege" | "contre-melodie" => Self::Tone(Timbre::Pluck),
            _ => Self::Tone(Timbre::Keys),
        }
    }

    /// Les dossiers d'échantillons à essayer, dans l'ordre, sous le dossier `Packs` de FL Studio ; aucun pour le
    /// synthé. Le boom bap prend d'abord le kit boom bap de Clark Audio. Après `#`, un mot que le nom du fichier doit
    /// contenir (le pack Caraïbes range tous ses sons dans un seul dossier par genre).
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
            _ => self.percussion(),
        }
    }

    /// Les percussions du catalogue : le pack Caraïbes d'abord, puis les percussions de FL Studio.
    const fn percussion(self) -> &'static [&'static str] {
        match self {
            Self::Rim => &[
                "FREE_Caribbean_Drum_Starter_Pack_Mandragonbeat/03_Shatta#rim",
                "Aurel kits/PERCS",
            ],
            Self::Shaker => &[
                "FREE_Caribbean_Drum_Starter_Pack_Mandragonbeat/02_Kompa#shaker",
                "Drums/Percussion#cabasa",
            ],
            Self::Conga => &[
                "FREE_Caribbean_Drum_Starter_Pack_Mandragonbeat/02_Kompa#conga",
                "Drums/Percussion#conga",
            ],
            Self::Tom => &[
                "FREE_Caribbean_Drum_Starter_Pack_Mandragonbeat/02_Kompa#tom",
                "Drums/Toms",
            ],
            Self::Cowbell => &[
                "FREE_Caribbean_Drum_Starter_Pack_Mandragonbeat/02_Kompa#cow",
                "Drums/Percussion#cowbell",
            ],
            _ => self.named(),
        }
    }

    /// Les percussions nommées une par une. Aucun dossier n'a de coup de pied : un tom grave le remplace à l'écoute.
    const fn named(self) -> &'static [&'static str] {
        match self {
            Self::Snap => &["Hood trap JSewell/3 snares et claps#snap", "Aurel kits/CLAPS"],
            Self::Timbal => &[
                "MegaDembowPack2017/MegaDembowPack2017/Librerias dembow/MAS/DEMBOW11/Dembow Loob/Dembow Loob#timbal hembra",
                "Drums/Toms",
            ],
            Self::Bongo => &["Drums/Percussion#bongo"],
            Self::Triangle => &["Drums/Percussion#triangle"],
            Self::Tambourine => &["Drums/Percussion#tamb"],
            Self::Crash => &["Clark Audio - Boom Bap Drum Kit/Drum Hits/Crash", "Drums/Cymbals#crash"],
            Self::Stomp => &["Drums/Toms"],
            Self::Voice => &["Aurel kits/VOX"],
            _ => &[],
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
        for name in [
            "claquement",
            "timbal",
            "bongo",
            "triangle",
            "tambourin",
            "crash",
            "stomp",
            "voix",
        ] {
            assert!(!Kind::of(name).folders(false).is_empty(), "{name} : aucun dossier");
        }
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
