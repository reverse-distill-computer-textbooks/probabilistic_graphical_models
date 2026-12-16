# A. Tools for reasoning about models

## A.1 Quantifying uncertainty and discrepancy

Use entropy to summarize average surprise and divergence to compare a proposed encoding distribution with the source.

### A.1.1 Expected code length

A Bernoulli source with probability one-half has one bit of entropy; a skew source has less, though a single binary prefix code need not realize the fractional rate.

### A.1.2 What one variable tells you about another

Mutual information is the reduction in expected uncertainty about X after observing Y; it vanishes exactly under independence for discrete variables.

### A.1.3 Divergence is not a metric

KL can be asymmetric or infinite when the proposed distribution gives zero mass to a possible source outcome.

## A.2 Describing finite-data fluctuation

Asymptotic normality describes typical variation; concentration bounds control tail risk with explicit assumptions.

### A.2.1 A limiting shape for sample averages

With i.i.d. finite nonzero variance, the normalized sample-mean error tends in distribution to a normal variable.

### A.2.2 Bounds before the limiting regime

Hoeffding bounds the deviation of an average of independent bounded variables and can be conservative.

## A.3 Basic algorithm and complexity vocabulary

Declare input size, graph representation, and numerical assumptions when claiming efficiency.

### A.3.1 Graph primitives

Use depth-first traversal for reachability and cycle checks; a DAG can be ordered with all edges directed forward.

### A.3.2 Accounting for cost

Distinguish table size from node count: storing a dense binary factor of k variables costs 2^k numbers.

### A.3.3 Reusing subproblem results

A path dynamic program aggregates each prefix once per boundary state rather than revisiting it for every full path.

### A.3.4 Limits on general algorithms

A hardness result for arbitrary inputs does not rule out tractable special cases or useful approximations.

## A.4 Searching a discrete space

Set the objective and constraints independently of the search strategy so different solvers can be compared.

### A.4.1 Describe the feasible set

A DAG search restricts discrete edge assignments by acyclicity; a maximum spanning-tree problem imposes an entirely different constraint.

### A.4.2 Neighborhood moves

Local search changes a solution by a move such as one edge toggle; restarts can help but prove no global guarantee.

### A.4.3 Search with certified bounds

Prune a maximization subproblem if its upper bound cannot improve the incumbent's value.

## A.5 Optimizing real-valued parameters

Select a method based on smoothness, feasible geometry, and whether the objective is convex.

### A.5.1 Different tests for different optima

Stationarity is necessary for differentiable interior optima, not sufficient in the presence of saddles.

### A.5.2 Step sizes for ascent

An ascent direction is only locally improving; use a line search to avoid stepping past the useful region.

### A.5.3 Feasible directions and multipliers

At a constrained optimum the unconstrained gradient need not vanish; it can be balanced by active constraint normals.

### A.5.4 Bounds from a dual problem

A dual feasible point gives a bound in the appropriate direction; equality of primal and dual values requires conditions.

## Worked example and check

In a binary chain, retaining only the current boundary state makes forward computation linear in chain length rather than requiring all 2^n paths. For evidence likelihood, a vector of the two partial masses is sufficient.

**Check:** Why can eliminating a variable in a dense graph be more expensive? The new factor can span all its remaining neighbors.
