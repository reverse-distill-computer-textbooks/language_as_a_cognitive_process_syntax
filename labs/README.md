# Ambiguity in a span chart

For the grammar S → SS | x, a chart cell counts parses of the half-open span [i,j). For each possible root split, multiply the number of left and right parses and sum the products. A positive count recognizes the input without choosing a tree. Three x tokens have two parses, and four have five. An input containing y has none.

This bottom-up span DP is not Winograd's historical active chart parser. It uses cubic time and quadratic space for this fixed grammar. The nonempty length limit of 12 bounds the count by Catalan(11) = 58,786. There are no epsilon or unary rules.

The test checks all 510 x/y sequences of lengths 1 through 8 against the closed-form Catalan count for full ordered binary trees (and zero for strings with y).

```sh
python3 labs/chart.py
python3 labs/chart.py --test
rustc --edition=2021 -D warnings labs/chart.rs -o /tmp/chart
/tmp/chart
/tmp/chart --test
```
