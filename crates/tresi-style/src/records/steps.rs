//! Des raccourcis pour écrire les fiches comme des tableaux.

use tresi_theory::chord::ChordKind;

use tresi_session::layer::Role;

use crate::record::{ChordStep, Provenance, RoleSpec, Span};

/// L'accord `kind` sur le degré `degree`, dans la gamme.
pub const fn on(degree: u8, kind: ChordKind) -> ChordStep {
    ChordStep {
        degree,
        alter: 0,
        kind,
        borrowed: false,
    }
}

/// L'accord `kind` sur le degré `degree`, emprunté hors de la gamme.
pub const fn borrowed(degree: u8, kind: ChordKind) -> ChordStep {
    ChordStep {
        degree,
        alter: 0,
        kind,
        borrowed: true,
    }
}

/// Le rôle `role` : sa présence à énergie moyenne, son registre (notes MIDI) et ses attaques par mesure.
pub const fn role(
    role: Role,
    presence: f64,
    register: (u8, u8),
    attacks: (f64, f64),
    provenance: Provenance,
) -> RoleSpec {
    RoleSpec {
        role,
        presence,
        register: Span {
            min: register.0,
            max: register.1,
        },
        attacks_per_bar: Span {
            min: attacks.0,
            max: attacks.1,
        },
        provenance,
    }
}
