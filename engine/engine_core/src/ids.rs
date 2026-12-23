use serde::{Deserialize, Serialize};
use std::{error::Error, fmt, str::FromStr};
use uuid::Uuid;

/// An invalid persistent identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdParseError;

impl fmt::Display for IdParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("invalid UUID identifier")
    }
}

impl Error for IdParseError {}

macro_rules! persistent_id {
    ($name:ident, $description:literal) => {
        #[doc = $description]
        /// Serialized as a UUID string in human-readable formats.
        #[derive(
            Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(Uuid);

        impl $name {
            /// Generate a new random identifier for a new persistent object.
            pub fn generate() -> Self {
                Self(Uuid::new_v4())
            }

            /// Construct an identifier from its 128-bit value.
            pub const fn from_u128(value: u128) -> Self {
                Self(Uuid::from_u128(value))
            }

            /// Return the identifier's 128-bit value.
            pub const fn as_u128(self) -> u128 {
                self.0.as_u128()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.0.fmt(formatter)
            }
        }

        impl FromStr for $name {
            type Err = IdParseError;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Uuid::parse_str(value).map(Self).map_err(|_| IdParseError)
            }
        }
    };
}

persistent_id!(ProjectId, "Stable identity of a project.");
persistent_id!(EntityId, "Stable identity of an entity in project data.");
persistent_id!(AssetId, "Stable identity of an imported asset.");
persistent_id!(MaterialId, "Stable identity of a render material.");
persistent_id!(PrefabId, "Stable identity of a prefab.");
persistent_id!(ComponentTypeId, "Stable identity of a component schema.");
persistent_id!(BehaviorId, "Stable identity of a behavior definition.");
