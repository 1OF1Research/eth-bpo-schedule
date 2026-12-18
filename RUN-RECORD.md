# Run record — eth-bpo-schedule

Re-run 2026-12-18 (quiet climb 2026-12-18-1443) on the Muse VM,
rustc edition 2021, `-Dwarnings` on every build. Raw outputs below.

## Tests

```
rustc --edition=2021 -Dwarnings --test bpo_schedule.rs -o bpo_test
./bpo_test
test result: ok. 6 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

## No-argument invocation (prints usage, non-zero exit)

```
usage: bpo_schedule table|fee <fork> <excess>|excess <blobs> <target> <prev>
```

## `./bpo_schedule table`

```
cancun target=3 max=6 fraction=3338477
prague target=6 max=9 fraction=5007716
bpo1 target=10 max=15 fraction=8346193
bpo2 target=14 max=21 fraction=11684671
NOTE bpo1 target 10 != prior fork prague max 9 (only the BPO3 derivation in EIP-8138 claims this rule)
NOTE bpo2 target 14 != prior fork bpo1 max 15 (only the BPO3 derivation in EIP-8138 claims this rule)
SCHEDULE consistent
```

## `./bpo_schedule fee prague 5007716`

```
fork=prague excess_blob_gas=5007716 blob_base_fee=2
```

Both runs match the 2026-12-17 record in
`expand-range-2026-12-17/TEST-RECORD.md`. Sensitivity: the schedule is
only as current as the EIP-8138 table read on 2026-12-17; a later fork
entry or fraction change would need a fresh first-party read.

## Independent cross-verification — 2026-12-18 (swarm wave 3)

The single-source cap above is now lifted by two further firsthand
reads and one independent reimplementation, all on 2026-12-18:

1. **EIP-8138 re-read** (ethereum/EIPs master, the packet's own
   source): its Historical Context table still reads Cancun 3/6/
   3,338,477; Prague 6/9/5,007,716; BPO1 10/15/8,346,193; BPO2 14/21/
   11,684,671 — identical to the encoded table. BPO3's own parameters
   are still TODO placeholders in the EIP, so the four-row table is
   complete against its source.
2. **go-ethereum master `params/config.go`** (an independent client
   implementation): DefaultCancunBlobConfig 3/6/3338477,
   DefaultPragueBlobConfig 6/9/5007716, DefaultBPO1BlobConfig
   10/15/8346193, DefaultBPO2BlobConfig 14/21/11684671 — all 12
   constants agree with the encoded table. (geth additionally defines
   BPO3/BPO4 configs whose EIP parameters are not yet final; they are
   outside this packet's stated table and are not encoded.)
3. **Fee and excess math**: an independent Python implementation of
   the EIP-4844 `fake_exponential` pseudocode and the excess-blob-gas
   update was compared against the Rust binary on 224 cases (fee at
   15 excess values × 4 fractions; excess update on a 10×4×4 grid;
   the table rows). 223 of 224 agree exactly. The one disagreement is
   a u128 intermediate overflow in the Rust `fake_exponential` at
   extreme inputs, now bounded precisely: for the cancun fraction the
   binary agrees with the arbitrary-precision result for every excess
   up to and including 192,204,552 and first diverges at 192,204,553;
   the other three fractions still agree at 250,000,000. An excess of
   192M blob gas is far outside any reachable chain state (it needs
   ~489 consecutive maximum-blob blocks at the cancun step while the
   implied blob base fee is ~1e25 wei), so the verified domain covers
   every realistic input; above the stated boundary the binary's fee
   output wraps silently and must not be trusted.

What this proves: the encoded schedule matches two independent
first-party sources as of 2026-12-18, and the fee/excess arithmetic is
correct across the full reachable domain. What it does not prove:
that no future BPO entry will be added — a fresh read is still owed
when BPO3's parameters finalize.
