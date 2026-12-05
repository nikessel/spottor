//! Mock of `serde`: the `Serialize` and `Deserialize` traits at their real paths, and the derives.
pub mod ser {
    pub trait Serialize {}
}

pub mod de {
    pub trait Deserialize<'de> {}
}

pub use de::Deserialize;
pub use ser::Serialize;
pub use serde_derive::{Deserialize, Serialize};
