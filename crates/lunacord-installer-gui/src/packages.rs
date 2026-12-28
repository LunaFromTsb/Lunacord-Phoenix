//! Plugin packages: the logic lives in `lunacord-catalog` (the CLI shares it); this re-exports it.

pub use lunacord_catalog::sources::Place;
pub use lunacord_catalog::store::*;
