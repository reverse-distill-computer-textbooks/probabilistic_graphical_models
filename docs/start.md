# Start here

The same probability distribution can be trivial to write down in one representation and a nightmare in another. For every graph, ask three different questions: what joint model is encoded, how expensive is the desired query, and what data could reliably estimate the model?

![A four-node chain. Left and right messages convey information to an interior state.](../assets/chain.svg)

## Chain sum-product lab

The lab computes exact marginals on a binary chain. A forward message gathers weights to the left; a backward message gathers weights to the right. Multiplying at a site and normalizing gives its marginal. All-ones evidence leaves a site unconstrained; a zero partition weight makes the posterior undefined. Compare the modest state kept by each message to the exponentially many assignments in the independent enumeration oracle.

[Python implementation](../labs/chain_sum_product.py) · [Rust implementation](../labs/chain_sum_product.rs) · [Lab instructions](../labs/README.md)

## Order of study

Read representation before algorithms: drawing an edge does not specify a numerical factor, and factor scopes determine intermediate computation sizes. In the inference chapters, use exact marginals on small instances to test approximation choices. In the learning chapters, separate structural assumptions, statistical uncertainty and optimization error. Finish with decisions: a fitted probability does not tell you what should be done without a utility and an information constraint.

[Publisher edition record](https://mitpress.mit.edu/9780262013192/probabilistic-graphical-models/) · [Printed contents at the University of Zagreb](https://mathematics.foi.hr/Probabilistic%20Graph%20Modeling/KollerFriedman.pdf#page=10)
