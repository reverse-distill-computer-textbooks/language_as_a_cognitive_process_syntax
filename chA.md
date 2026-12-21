# Appendix A. A notation for procedural models

## A.1. From verbal description to executable steps

Specify inputs, outputs, and when state changes occur. “Find the next noun” is ambiguous about whether failed lookahead consumes a token. Write a postcondition: on failure the cursor stays unchanged. This makes alternative paths easier to test.

## A.2. Distinguishing categories and individuals

A class describes common properties; a particular object supplies its own values. A token occurrence can inherit its grammatical category from a lexicon entry but still have an independent span. Two occurrences of “book” must not become one mutable token merely because they share a spelling.

## A.3. Naming a reusable operation

A procedure description should make clear which parameters are read, which outputs are returned, and which state is updated. For example, `scan(category, position)` can return a new position and a token object or signal failure without modifying either argument.

## A.4. Small-step meaning for language constructs

Give each branch, assignment, sequence, and call a precise effect on the current environment. In a sequence that sets a speculative feature then fails a test, decide whether failed branches roll back the assignment. Compare traces before assuming two formulations of a rule are interchangeable.

## A.5. Shared definitions and ordinary operations

Collect recurring operations such as record access and list construction in one glossary. Document their behavior on empty inputs and unknown properties. **Check:** Should “missing” be identical to “false”? Only if the representation explicitly has no distinction between unknown and denied.
