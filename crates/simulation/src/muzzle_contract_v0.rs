//! Reine, seiteneffektfreie TRS-Geometrie für den MUZZLE-Vertrag V0.
//!
//! Ray, Swept, Delivery, Binding, Resolve, ECS, Persistenz und Viewer sind
//! ausdrücklich nicht Bestandteil dieses Moduls.

use bevy_math::{DVec3, Vec3};

/// Eine exakte kartesische Rotation mit den Spalten `right`, `up` und `back`.
///
/// Gültig sind genau die 24 vorzeichenbehafteten Permutationsmatrizen mit
/// `right · (up × back) = +1`. Die öffentlichen Felder ermöglichen auch das
/// Erzeugen ungültiger Werte, die von den Konstruktoren und der Auswertung
/// abgelehnt werden.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardinalRotation {
    pub right: Vec3,
    pub up: Vec3,
    pub back: Vec3,
}

#[derive(Clone, Copy)]
struct CardinalAxis {
    index: usize,
    sign: i32,
}

fn cardinal_axis(vector: Vec3) -> Option<CardinalAxis> {
    let (index, sign) = if vector == Vec3::X {
        (0, 1)
    } else if vector == Vec3::NEG_X {
        (0, -1)
    } else if vector == Vec3::Y {
        (1, 1)
    } else if vector == Vec3::NEG_Y {
        (1, -1)
    } else if vector == Vec3::Z {
        (2, 1)
    } else if vector == Vec3::NEG_Z {
        (2, -1)
    } else {
        return None;
    };
    Some(CardinalAxis { index, sign })
}

fn permutation_sign(axes: [usize; 3]) -> i32 {
    match axes {
        [0, 1, 2] | [1, 2, 0] | [2, 0, 1] => 1,
        _ => -1,
    }
}

fn finite_vec3(vector: Vec3) -> bool {
    vector.x.is_finite() && vector.y.is_finite() && vector.z.is_finite()
}

fn finite_dvec3(vector: DVec3) -> bool {
    vector.x.is_finite() && vector.y.is_finite() && vector.z.is_finite()
}

fn finite_rotation(rotation: CardinalRotation) -> bool {
    finite_vec3(rotation.right) && finite_vec3(rotation.up) && finite_vec3(rotation.back)
}

fn to_dvec3(vector: Vec3) -> DVec3 {
    DVec3::new(
        f64::from(vector.x),
        f64::from(vector.y),
        f64::from(vector.z),
    )
}

impl CardinalRotation {
    /// Die kanonische Fixed-Basis: `right=+X`, `up=+Y`, `back=+Z`.
    pub const fn identity() -> Self {
        Self {
            right: Vec3::X,
            up: Vec3::Y,
            back: Vec3::Z,
        }
    }

    /// Erzeugt eine Rotation nur aus exakt kardinalen, orthogonalen Spalten
    /// mit Determinante +1; es gibt keine Orthogonalisierung oder Korrektur.
    pub fn from_axes(right: Vec3, up: Vec3, back: Vec3) -> Result<Self, GeometryError> {
        if !finite_vec3(right) || !finite_vec3(up) || !finite_vec3(back) {
            return Err(GeometryError::NonFiniteInput);
        }
        let rotation = Self { right, up, back };
        rotation.validate()?;
        Ok(rotation)
    }

    /// Bildet `right = forward × up` und `back = -forward` ohne Normalisieren.
    pub fn from_forward_up(forward: Vec3, up: Vec3) -> Result<Self, GeometryError> {
        if !finite_vec3(forward) || !finite_vec3(up) {
            return Err(GeometryError::NonFiniteInput);
        }
        let Some(forward_axis) = cardinal_axis(forward) else {
            return Err(GeometryError::InvalidRotation);
        };
        let Some(up_axis) = cardinal_axis(up) else {
            return Err(GeometryError::InvalidRotation);
        };
        if forward_axis.index == up_axis.index {
            return Err(GeometryError::InvalidRotation);
        }
        Self::from_axes(forward.cross(up), up, -forward)
    }

    /// Rotiert mit den exakten Spalten. Für eine validierte kardinal Rotation
    /// sind dies ausschließlich Vorzeichen und Permutationen der Komponenten.
    pub fn rotate(self, vector: Vec3) -> Vec3 {
        self.right * vector.x + self.up * vector.y + self.back * vector.z
    }

    /// Setzt `self * rhs` kartesisch zusammen, ohne Normalisieren oder Fallback.
    pub fn compose(self, rhs: Self) -> Self {
        Self {
            right: self.rotate(rhs.right),
            up: self.rotate(rhs.up),
            back: self.rotate(rhs.back),
        }
    }

    fn validate(self) -> Result<(), GeometryError> {
        let Some(right) = cardinal_axis(self.right) else {
            return Err(GeometryError::InvalidRotation);
        };
        let Some(up) = cardinal_axis(self.up) else {
            return Err(GeometryError::InvalidRotation);
        };
        let Some(back) = cardinal_axis(self.back) else {
            return Err(GeometryError::InvalidRotation);
        };
        if right.index == up.index || right.index == back.index || up.index == back.index {
            return Err(GeometryError::InvalidRotation);
        }
        let determinant = right.sign
            * up.sign
            * back.sign
            * permutation_sign([right.index, up.index, back.index]);
        if determinant == 1 {
            Ok(())
        } else {
            Err(GeometryError::InvalidRotation)
        }
    }
}

/// Owner-Transformation; der Owner-Scale ist definitionsgemäß exakt eins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OwnerPose {
    pub position: Vec3,
    pub rotation: CardinalRotation,
}

/// Direkte Mount-Kindtransformation des Owners; auch hier ist Scale exakt eins.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MountFrame {
    pub position: Vec3,
    pub rotation: CardinalRotation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeRole {
    Root,
    Mount,
    Yaw,
    Pitch,
    Muzzle,
}

/// Eine direkte Kindtransformation in der ausdrücklich übergebenen Kette.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeTrs {
    pub role: NodeRole,
    pub translation: Vec3,
    pub rotation: CardinalRotation,
    pub scale: Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MuzzlePose {
    pub position: DVec3,
    pub direction: DVec3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GeometryError {
    InvalidRotation,
    NonFiniteInput,
    InvalidScale,
    InvalidChainLength,
    InvalidNodeSequence,
    RootOrMountNodeNotAllowed,
    NonFiniteOutput,
}

fn rotate_dvec3(rotation: CardinalRotation, vector: DVec3) -> DVec3 {
    // Alle Koeffizienten und der Vektor werden vor der ersten Rechnung zu f64.
    let right = to_dvec3(rotation.right);
    let up = to_dvec3(rotation.up);
    let back = to_dvec3(rotation.back);
    right * vector.x + up * vector.y + back * vector.z
}

/// Wertet ausschließlich `[Muzzle]` oder `[Yaw, Pitch, Muzzle]` aus.
///
/// Die Validierungsreihenfolge ist verbindlich:
/// 1. Root-/Mount-Rollen,
/// 2. Kettenlänge 1 oder 3,
/// 3. exakte Rollenfolge,
/// 4. endliche Eingaben (alle Positions-, Translations-, Scale- und
///    Rotationskomponenten),
/// 5. `scale == Vec3::ONE`,
/// 6. kardinal Rotationen mit Determinante +1,
/// 7. Endlichkeit der Ausgabe.
///
/// Damit hat `NonFiniteInput` bei mehreren Verletzungen Vorrang vor Scale-
/// und Rotationsfehlern. Nach der Validierung werden sämtliche f32-Werte vor
/// ihrer ersten Positionsrechnung exakt nach f64 gecastet. Richtungen werden
/// nicht normalisiert; ein nicht endliches Ergebnis wird nicht ersetzt.
pub fn evaluate_muzzle(
    owner: &OwnerPose,
    mount: &MountFrame,
    nodes: &[NodeTrs],
) -> Result<MuzzlePose, GeometryError> {
    if nodes
        .iter()
        .any(|node| matches!(node.role, NodeRole::Root | NodeRole::Mount))
    {
        return Err(GeometryError::RootOrMountNodeNotAllowed);
    }
    if nodes.len() != 1 && nodes.len() != 3 {
        return Err(GeometryError::InvalidChainLength);
    }
    let valid_sequence = match nodes {
        [node] => node.role == NodeRole::Muzzle,
        [yaw, pitch, muzzle] => {
            yaw.role == NodeRole::Yaw
                && pitch.role == NodeRole::Pitch
                && muzzle.role == NodeRole::Muzzle
        }
        _ => false,
    };
    if !valid_sequence {
        return Err(GeometryError::InvalidNodeSequence);
    }

    let finite_inputs = finite_vec3(owner.position)
        && finite_vec3(mount.position)
        && finite_rotation(owner.rotation)
        && finite_rotation(mount.rotation)
        && nodes.iter().all(|node| {
            finite_vec3(node.translation)
                && finite_vec3(node.scale)
                && finite_rotation(node.rotation)
        });
    if !finite_inputs {
        return Err(GeometryError::NonFiniteInput);
    }
    if nodes.iter().any(|node| node.scale != Vec3::ONE) {
        return Err(GeometryError::InvalidScale);
    }
    owner.rotation.validate()?;
    mount.rotation.validate()?;
    for node in nodes {
        node.rotation.validate()?;
    }

    // Cast alle Positions-Eingaben, bevor die Kettenrechnung beginnt.
    let owner_position = to_dvec3(owner.position);
    let mount_position = to_dvec3(mount.position);
    let mut node_translations = [DVec3::ZERO; 3];
    for (index, node) in nodes.iter().enumerate() {
        node_translations[index] = to_dvec3(node.translation);
    }

    let mut translation = DVec3::ZERO;
    let mut rotation = CardinalRotation::identity();
    for (node, node_translation) in nodes.iter().zip(node_translations) {
        translation += rotate_dvec3(rotation, node_translation);
        rotation = rotation.compose(node.rotation);
    }

    let ship_rotation = mount.rotation.compose(rotation);
    let ship_position = mount_position + rotate_dvec3(mount.rotation, translation);
    let world_position = owner_position + rotate_dvec3(owner.rotation, ship_position);
    let world_rotation = owner.rotation.compose(ship_rotation);
    let direction = rotate_dvec3(world_rotation, DVec3::new(0.0, 0.0, -1.0));

    if !finite_dvec3(world_position) || !finite_dvec3(direction) {
        return Err(GeometryError::NonFiniteOutput);
    }
    Ok(MuzzlePose {
        position: world_position,
        direction,
    })
}
