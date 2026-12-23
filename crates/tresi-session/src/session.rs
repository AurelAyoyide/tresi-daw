//! La session : la demande, le groove, l'harmonie et les couches.

use crate::groove::Groove;
use crate::harmony::Harmony;
use crate::layer::{Layer, Role};
use crate::request::Request;

/// Une session : ce que le DAW ouvre quand on appuie sur play.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    request: Request,
    groove: Groove,
    harmony: Harmony,
    layers: Vec<Layer>,
}

impl Session {
    /// Une session sans couche ; les compositeurs de rôle les ajoutent.
    #[must_use]
    pub const fn new(request: Request, groove: Groove, harmony: Harmony) -> Self {
        Self {
            request,
            groove,
            harmony,
            layers: Vec::new(),
        }
    }

    /// La session avec `layer` en plus, après les autres.
    #[must_use]
    pub fn with_layer(mut self, layer: Layer) -> Self {
        self.layers.push(layer);
        self
    }

    /// La demande.
    #[must_use]
    pub const fn request(&self) -> &Request {
        &self.request
    }

    /// Le groove commun.
    #[must_use]
    pub const fn groove(&self) -> Groove {
        self.groove
    }

    /// L'harmonie.
    #[must_use]
    pub const fn harmony(&self) -> &Harmony {
        &self.harmony
    }

    /// Toutes les couches, dans l'ordre d'ajout.
    #[must_use]
    pub fn layers(&self) -> &[Layer] {
        &self.layers
    }

    /// Les couches d'un rôle (il peut y avoir plusieurs doublures).
    pub fn layers_of(&self, role: Role) -> impl Iterator<Item = &Layer> {
        self.layers.iter().filter(move |layer| layer.role() == role)
    }
}
