//! The Communication Nexus's ordinary vocabulary: one thing communicated, a
//! faculty, a subject and a text, which the Nexus posts as one Matrix thread to
//! the living, answered by the homeserver's name for the post or by the
//! refusal naming the step that failed.
//! An unobserved emission is answered separately: it is neither a refusal of
//! the communication nor confirmation that the communication was posted.

mod generated {
    pub mod signal;
}

pub use generated::signal::*;

/// The contract's authored Ethos, whose digest both ends of a connection
/// greet with.
pub const ETHOS: &str = include_str!("../ethos/signal.ethos");

impl signal::Contracted for Input {
    const CONTRACT_SOURCE: &'static str = ETHOS;
}
