use super::{CoverageLedgerClient, CoverageStatus, Tier};
use soroban_sdk::{Address, Env};

/// Ask a coverage-ledger whether an asset meets the supplied coverage policy.
///
/// The grace window comes from the ledger's stored `ttl_grace` setting: during
/// it, figures past `max_age` answer `Stale` instead of `Uncovered`.
pub fn is_covered(
    env: &Env,
    ledger: &Address,
    asset: &Address,
    min_bps: u32,
    max_age: u64,
    min_tier: Tier,
) -> CoverageStatus {
    CoverageLedgerClient::new(env, ledger).is_covered(asset, &min_bps, &max_age, &min_tier)
}
