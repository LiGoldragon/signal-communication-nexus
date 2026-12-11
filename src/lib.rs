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

/// The translator carries each call to the Nexus as it was read: the
/// Nexus's socket keeps nobody out, so the caller goes no further.
#[cfg(feature = "translating")]
impl translator_contract::Enveloping for Input {
    type Caller = shared_translator::Caller;
    type Input = Input;
    type Response = Output;

    fn enveloped(_caller: shared_translator::Caller, input: Input) -> Self {
        input
    }
}

/// Each answer is written back as it came: every answer the Nexus gives is
/// one of the contract's outputs.
#[cfg(feature = "translating")]
impl translator_contract::Answered for Output {
    type Output = Output;

    fn answered(response: Output) -> Result<Output, translator_contract::NexusFailure> {
        Ok(response)
    }
}
