use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error, Clone, PartialEq)]
pub enum TypeParseError {
    #[error("invalid uuid: {0}")]
    Uuid(String),
    #[error("invalid sha-256 hex digest: {0}")]
    BlobHash(String),
    #[error("invalid note color: {0}")]
    NoteColor(String),
    #[error("invalid normalized rect: x={x}, y={y}, w={w}, h={h}")]
    NormalizedRect { x: f32, y: f32, w: f32, h: f32 },
}

macro_rules! uuid_id {
    ($name:ident) => {
        #[derive(
            Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(Uuid);

        impl $name {
            pub fn new() -> Self {
                Self(Uuid::now_v7())
            }

            pub const fn from_uuid(uuid: Uuid) -> Self {
                Self(uuid)
            }

            pub const fn as_uuid(&self) -> Uuid {
                self.0
            }

            pub fn parse_str(input: &str) -> Result<Self, TypeParseError> {
                Uuid::parse_str(input)
                    .map(Self)
                    .map_err(|e| TypeParseError::Uuid(e.to_string()))
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(f)
            }
        }

        impl FromStr for $name {
            type Err = TypeParseError;

            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Self::parse_str(s)
            }
        }
    };
}

uuid_id!(RefId);
uuid_id!(CollectionId);
uuid_id!(ItemId);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlobHash([u8; 32]);

impl BlobHash {
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }

    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    pub fn to_hex(&self) -> String {
        hex::encode(self.0)
    }

    pub fn from_hex(input: &str) -> Result<Self, TypeParseError> {
        let mut bytes = [0u8; 32];
        hex::decode_to_slice(input, &mut bytes)
            .map_err(|e| TypeParseError::BlobHash(e.to_string()))?;
        Ok(Self(bytes))
    }

    pub fn prefix(&self) -> String {
        hex::encode(&self.0[..1])
    }
}

impl fmt::Display for BlobHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.to_hex())
    }
}

impl FromStr for BlobHash {
    type Err = TypeParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_hex(s)
    }
}

impl Serialize for BlobHash {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_hex())
    }
}

impl<'de> Deserialize<'de> for BlobHash {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Self::from_hex(&s).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct WorldPt {
    pub x: f64,
    pub y: f64,
}

impl WorldPt {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct ScreenPt {
    pub x: f32,
    pub y: f32,
}

impl ScreenPt {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Radians(pub f64);

impl Radians {
    pub const ZERO: Self = Self(0.0);

    pub fn from_degrees(deg: f64) -> Self {
        Self(deg.to_radians())
    }

    pub fn to_degrees(self) -> f64 {
        self.0.to_degrees()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct NormalizedRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl NormalizedRect {
    pub const FULL: Self = Self {
        x: 0.0,
        y: 0.0,
        w: 1.0,
        h: 1.0,
    };

    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Result<Self, TypeParseError> {
        let valid = x.is_finite()
            && y.is_finite()
            && w.is_finite()
            && h.is_finite()
            && x >= 0.0
            && y >= 0.0
            && w > 0.0
            && h > 0.0
            && x + w <= 1.0001
            && y + h <= 1.0001;
        if !valid {
            return Err(TypeParseError::NormalizedRect { x, y, w, h });
        }
        Ok(Self {
            x: x.clamp(0.0, 1.0),
            y: y.clamp(0.0, 1.0),
            w: w.clamp(0.0, 1.0 - x.clamp(0.0, 1.0)),
            h: h.clamp(0.0, 1.0 - y.clamp(0.0, 1.0)),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NoteColor {
    Sand,
    Ink,
    Coral,
    Sage,
    Sky,
    Lavender,
}

impl NoteColor {
    pub const ALL: [Self; 6] = [
        Self::Sand,
        Self::Ink,
        Self::Coral,
        Self::Sage,
        Self::Sky,
        Self::Lavender,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Sand => "sand",
            Self::Ink => "ink",
            Self::Coral => "coral",
            Self::Sage => "sage",
            Self::Sky => "sky",
            Self::Lavender => "lavender",
        }
    }
}

impl fmt::Display for NoteColor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for NoteColor {
    type Err = TypeParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "sand" => Ok(Self::Sand),
            "ink" => Ok(Self::Ink),
            "coral" => Ok(Self::Coral),
            "sage" => Ok(Self::Sage),
            "sky" => Ok(Self::Sky),
            "lavender" => Ok(Self::Lavender),
            other => Err(TypeParseError::NoteColor(other.to_string())),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CanvasItem {
    pub id: ItemId,
    pub parent: Option<ItemId>,
    pub center: WorldPt,
    pub width: f64,
    pub height: f64,
    pub rotation: Radians,
    pub z: String,
    pub kind: CanvasItemKind,
}

impl CanvasItem {
    /// A group has no outline of its own: it is never drawn, hit, or selected by itself.
    pub const fn is_group(&self) -> bool {
        matches!(self.kind, CanvasItemKind::Group { .. })
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum CanvasItemKind {
    Image {
        ref_id: RefId,
        crop: Option<NormalizedRect>,
        flip_x: bool,
        flip_y: bool,
        grayscale: bool,
        opacity: f32,
    },
    Note {
        text: String,
        color: NoteColor,
    },
    Group {
        label: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Camera {
    pub origin: WorldPt,
    pub zoom: f64,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            origin: WorldPt::ZERO,
            zoom: 1.0,
        }
    }
}
