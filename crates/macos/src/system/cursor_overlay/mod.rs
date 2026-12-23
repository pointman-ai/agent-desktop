mod bridge;
mod child;
mod endpoint;
mod inbox;
mod peer;
mod spawn;

pub(crate) use child::entry_from_env;
pub(crate) use spawn::update;
