# Chain sum-product lab

A four-stage binary model represents a machine remaining idle or busy. A transition's integer weight is three if the state stays and one if it changes; each row sums to four. Initial states have equal weights. A sensor reading is a pair of relative likelihoods. Use (1,1) for an unobserved position, (0,1) for a known busy position, and (0,0) for an impossible observation. The last case has zero evidence mass, so the posterior is undefined.

Each forward message sums contributions from the prefix; each backward message sums contributions from the suffix. Multiply both messages and the local likelihood to obtain unnormalized masses, then divide by their sum. Common denominators cancel, so the sample needs no floating point. The independent oracle directly enumerates all 16 paths. The self-test checks all 625 combinations of missing, hard, contradictory, and soft evidence and verifies that every position has the same total mass. Fixed-size u64 arithmetic is safe here; longer chains need scaling, log-domain arithmetic, or larger integers.

```sh
python3 labs/chain_sum_product.py
python3 labs/chain_sum_product.py --test
rustc --edition=2021 -D warnings labs/chain_sum_product.rs -o /tmp/chain_sum_product
/tmp/chain_sum_product
/tmp/chain_sum_product --test
```
