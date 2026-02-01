/// Configuration overrides coming from CLI flags.
///
/// Currently empty, but intentionally present to make
/// the validation pipeline future-proof.
#[derive(Debug, Default)]
pub struct CliOverrides {
    // Examples of future fields:
    // pub wine: Option<String>,
    // pub arch: Option<PrefixArch>,
    // pub env: HashMap<String, String>,
}

