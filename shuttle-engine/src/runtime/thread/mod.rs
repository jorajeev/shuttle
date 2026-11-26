pub mod continuation;

pub use continuation::{switch, switch_if_not_stopping};
pub(crate) use continuation::{switch_after_pending, switch_between_polls};
