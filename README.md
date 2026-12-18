# eth-bpo-schedule

Validate a blob-parameter set against the published BPO (Blob-Parameter-Only,
EIP-7892) schedule table and compute the EIP-4844 blob base fee for a given
excess blob gas.

Schedule (EIP-8138, read firsthand 2026-12-17): Cancun target 3 / max 6 /
fraction 3338477; Prague 6/9/5007716; BPO1 10/15/8346193; BPO2 14/21/11684671.
The tool also checks the BPO derivation rule stated there — the next fork's
target is the previous upgrade's maximum, and its maximum is 1.5x its target
rounded up — and names where the published table and that rule diverge (the
BPO3 derivation) instead of smoothing it over.

## Build and run

```sh
rustc --edition=2021 -Dwarnings -O bpo_schedule.rs -o bpo_schedule
./bpo_schedule table              # schedule table + consistency check
./bpo_schedule fee prague 5007716 # blob base fee for a fork + excess
```

A subcommand is required; running with no arguments prints the usage line.
Single file, Rust standard library only. Embedded tests included in the
source (`--test` build).

## Licence

MIT — see `LICENSE` in this folder.
