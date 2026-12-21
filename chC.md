# Appendix C. Revisions to transformation-based accounts

## C.1. Redistributing work within the grammar

A framework can shift work from long ordered rewrite lists into shared constraints or lexical specifications. Audit such a revision with paired grammatical and ungrammatical examples: moving a condition is useful only if it preserves the intended coverage or explains a principled difference.

## C.2. Limiting where a rule may operate

A sentence-level dependency need not be licensed merely because suitable endpoints exist. Structure can make a putative dependency unacceptable. Compare a straightforward object question with an attempted extraction from a relative clause; a test suite should include both nearby and structurally blocked cases.

## C.3. Representing relationships beyond immediate neighbors

Tree nodes can carry features or annotations relating distant positions. For “Which book did you say Lee read?”, a representation can connect the question phrase to the object slot without putting them next to each other. Separate the parsing implementation's bookkeeping from the linguistic hypothesis.

## C.4. Varying the kind of grammatical rule

A rule may change a structure, check a configuration, or associate structures with representations at another level. Do not treat a compact relation as an efficient search procedure by default. **Check:** Can a declarative relation be correct yet lead to excessive parsing cost? Yes, if its operational search admits many useless candidates.
