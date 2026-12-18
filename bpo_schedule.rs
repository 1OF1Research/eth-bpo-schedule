// eth-bpo-check: validate a blob-parameter set against the published
// BPO (Blob-Parameter-Only, EIP-7892) schedule table and compute the EIP-4844
// blob base fee for a given excess blob gas. Distinct from the house EIP-7918
// reserve checker (P535): this covers the BPO1/BPO2/BPO3 fork schedule that
// tooling and capacity planners must track between full hardforks.
// Source (read firsthand 2026-12-17): EIP-8138 (eips.ethereum.org/EIPS/eip-8138)
// table — Cancun target 3 max 6 fraction 3338477; Prague 6/9/5007716;
// BPO1 10/15/8346193; BPO2 14/21/11684671. BPO rule stated there: the next
// fork's Blob Target is the previous upgrade's Blob Maximum, and its Blob
// Maximum is 1.5x its Blob Target, rounded up.
use std::process::exit;

struct Fork { name: &'static str, target: u64, max: u64, fraction: u64 }
const FORKS: &[Fork] = &[
    Fork { name: "cancun", target: 3, max: 6, fraction: 3_338_477 },
    Fork { name: "prague", target: 6, max: 9, fraction: 5_007_716 },
    Fork { name: "bpo1", target: 10, max: 15, fraction: 8_346_193 },
    Fork { name: "bpo2", target: 14, max: 21, fraction: 11_684_671 },
];
const GAS_PER_BLOB: u128 = 131_072;

// EIP-4844 fake_exponential: integer approximation of exp(excess/fraction).
fn fake_exponential(factor: u128, numerator: u128, denominator: u128) -> u128 {
    let mut output = 0u128;
    let mut numerator_accum = factor * denominator;
    let mut i = 1u128;
    while numerator_accum > 0 {
        output += numerator_accum;
        numerator_accum = numerator_accum * numerator / (denominator * i);
        i += 1;
    }
    output / denominator
}

fn blob_base_fee(excess_blob_gas: u128, fraction: u64) -> u128 {
    fake_exponential(1, excess_blob_gas, fraction as u128)
}

fn excess_for(blobs: u64, target: u64, prev_excess: u128) -> u128 {
    // EIP-4844: excess = max(0, prev_excess + (blobs - target) * GAS_PER_BLOB)
    let used = blobs as i128 * GAS_PER_BLOB as i128;
    let want = target as i128 * GAS_PER_BLOB as i128;
    let next = prev_excess as i128 + (used - want);
    if next < 0 { 0 } else { next as u128 }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("table") => {
            for f in FORKS { println!("{} target={} max={} fraction={}", f.name, f.target, f.max, f.fraction); }
            // Verify the BPO chain rule across consecutive published rows after Prague.
            let mut ok = true;
            for w in FORKS.windows(2) {
                let (a, b) = (&w[0], &w[1]);
                if b.name.starts_with("bpo") {
                    // EIP-8138 states target = prior max ONLY as the BPO3
                    // derivation. It does not hold elsewhere in the published
                    // table (Prague max 9 -> BPO1 target 10; BPO1 max 15 ->
                    // BPO2 target 14), so it is reported, never enforced.
                    if b.target != a.max { println!("NOTE {} target {} != prior fork {} max {} (only the BPO3 derivation in EIP-8138 claims this rule)", b.name, b.target, a.name, a.max); }
                    if b.max != (b.target * 3 + 1) / 2 { println!("RULE_BREAK {} max {} != ceil(1.5*target)", b.name, b.max); ok = false; }
                }
            }
            println!("SCHEDULE {}", if ok { "consistent" } else { "INCONSISTENT" });
            if !ok { exit(1); }
        }
        Some("fee") => {
            let fork = args.get(2).map(|s| s.as_str()).unwrap_or("");
            let excess: u128 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or_else(|| { eprintln!("usage: fee <fork> <excess_blob_gas>"); exit(2); });
            match FORKS.iter().find(|f| f.name == fork) {
                Some(f) => println!("fork={} excess_blob_gas={} blob_base_fee={}", f.name, excess, blob_base_fee(excess, f.fraction)),
                None => { eprintln!("unknown fork {fork}"); exit(2); }
            }
        }
        Some("excess") => {
            let blobs: u64 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or_else(|| { eprintln!("usage: excess <blobs> <target> <prev_excess>"); exit(2); });
            let target: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap();
            let prev: u128 = args.get(4).and_then(|s| s.parse().ok()).unwrap();
            println!("excess_blob_gas={}", excess_for(blobs, target, prev));
        }
        _ => { eprintln!("usage: bpo_schedule table|fee <fork> <excess>|excess <blobs> <target> <prev>"); exit(2); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fee_at_zero_excess_is_minimum() { assert_eq!(blob_base_fee(0, 3_338_477), 1); }
    #[test]
    fn fee_is_monotonic_in_excess() {
        assert!(blob_base_fee(1_000_000, 3_338_477) < blob_base_fee(5_000_000, 3_338_477));
    }
    #[test]
    fn at_target_excess_is_unchanged() { assert_eq!(excess_for(6, 6, 42), 42); }
    #[test]
    fn below_target_floors_at_zero() { assert_eq!(excess_for(0, 6, 100), 0); }
    #[test]
    fn bpo_max_is_one_and_a_half_target() {
        for f in FORKS.iter().filter(|f| f.name.starts_with("bpo")) {
            assert_eq!(f.max, (f.target * 3 + 1) / 2, "{}", f.name);
        }
    }
    #[test]
    fn target_equals_prior_max_is_not_a_general_rule() {
        // Sensitivity found 2026-12-17: BPO1 max 15, BPO2 target 14.
        assert_ne!(FORKS[3].target, FORKS[2].max);
    }
}
