# known_therapeutics

Public sequences and metadata for FDA-authorized nucleotide therapies.

These act as the external **RL / fitness signal**: generated candidates are scored by sequence similarity (and modality match) to the known references.

## Learning cases (train / shape the generators)
- mRNA-1273 (Spikevax) — mRNA + LNP
- patisiran (Onpattro) — siRNA + LNP
- nusinersen (Spinraza) — splice-switching ASO, intrathecal

## Held-out set (test)
- givosiran, inclisiran, vutrisiran (siRNA / GalNAc)
- eteplirsen, tofersen (ASO)

## Usage

```rust
use known_therapeutics::{known_therapeutic_reward, Modality};

let reward = known_therapeutic_reward("GUGUGUUGGUGUUUGGUAC", Modality::SiRNA, false);
// reward in [0, 1]; 1.0 = exact match to a known sequence of that modality
```

## Integration
Call `known_therapeutic_reward` from the smoke-test scorers (or the multi-objective fitness) so the evolutionary loop receives a direct signal from approved therapies.
