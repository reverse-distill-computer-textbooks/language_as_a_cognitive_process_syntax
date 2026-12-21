# Language as a Cognitive Process: Syntax

An independent study companion to Terry Winograd. Read the [chapter index](CHAPTERS.md), try the [examples](examples.md), or open the local reader.

## Edition scope

This guide follows the original Addison-Wesley 1983 *Volume I: Syntax*, ISBN 0201085712. It is separate from Winograd's 1972 *Understanding Natural Language*. All seven chapters, appendices A–D, and 56 printed section IDs follow the [verified print sequence](REFERENCES.md). The notes and diagrams are original.

## How to study

Keep recognition, tree construction, ambiguity and meaning separate. When comparing grammars, test which inputs they license and what analysis they assign. When comparing parsers, keep the grammar constant and measure state expansion or repeated work rather than using acceptance as a speed test.

## Chart lab

For the toy grammar `S → SS | x`, a span chart counts complete trees without storing them. Three `x` tokens admit two binary groupings. The same count does not tell you which reading a sentence prefers, and this fixed bottom-up recurrence does not implement the book's historical active chart parser. See the [lab commands and oracle](labs/README.md).

![Two trees for three tokens](diagrams/trees.svg)

## Local reader

From the repository root run `python3 -m http.server 8000` and open `http://localhost:8000`. The searchable reader fetches Markdown over HTTP and loads rendering scripts; files are also readable directly. See [LICENSE](LICENSE).
