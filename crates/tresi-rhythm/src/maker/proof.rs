//! La preuve de chaque valeur d'une fiche.

/// D'où vient une valeur.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Proof {
    /// Comptée dans de vraies batteries.
    Measured {
        /// Le document qui donne les chiffres.
        source: &'static str,
        /// Le nombre de morceaux comptés.
        songs: u32,
    },
    /// Lue dans un projet de tuto ou un guide.
    Read(&'static str),
    /// Jugée à l'oreille par l'utilisateur : la version ou la remarque.
    Heard(&'static str),
    /// Supposée : pourquoi on ne sait pas.
    Unverified(&'static str),
}

/// Une valeur et sa preuve.
#[derive(Clone, Copy, Debug)]
pub struct Known<T> {
    /// La valeur.
    pub value: T,
    /// Sa preuve.
    pub proof: Proof,
}

/// Une valeur avec sa preuve.
pub const fn known<T: Copy>(value: T, proof: Proof) -> Known<T> {
    Known { value, proof }
}

/// Un son du style, et la preuve qu'il lui appartient.
#[derive(Clone, Copy, Debug)]
pub struct Sound {
    /// La piste.
    pub key: crate::note::TrackKey,
    /// La preuve : jamais `Unverified` (`faults`).
    pub proof: Proof,
}
