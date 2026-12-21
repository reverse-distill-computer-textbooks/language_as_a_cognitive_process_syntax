# Appendix D. From a network notation to an English fragment

## D.1. Defining the execution model

A useful model specifies nodes, arcs, inputs, registers, and success conditions. Example configurations are tuples of current node, input index, call stack and register store. A recursive call can enter a subordinate network and return a constituent value. Guard against loops that consume no input, and include live register values in any equivalence relation for memoization.

## D.2. Running an example grammar

An illustrative fragment starts a clause by calling a noun-phrase network, saves its number, then calls a verb network and compares agreement. Test “the seals swim” and “the seals swims,” then extend the parser to accept “the seals near the pier swim.” Scope the new register effects so entering the prepositional phrase cannot overwrite subject number.

**Check:** Does returning from the noun-phrase network imply that the full input is accepted? No. Acceptance also requires completion of the top-level goal and, for full-input recognition, consumption of all tokens.
