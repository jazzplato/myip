# 0006. jq-style colour for documents, the default command and block names

- Status: accepted
- Date: 2026-11-28
- Issue: #89
- Amends: [0005](0005-colour-by-default.md) (Decision items 3 and 4: the palette of documents, and the passthrough under "Unchanged")
- Amends: [0002](0002-output-formats-and-styled-text.md) (Scope and the Colour paragraphs: the passthrough, and bold block names)
- Amends: [0001](0001-product-scope-and-cli-contract.md) (the passthrough body may carry our colour codes on a terminal; its bytes are otherwise the raw answer)
- Amended by: [0007](0007-block-names-survive-any-theme.md) (block names are bold underlined magenta, `ESC[1;4;35m`)

## Context
0.4.0 made colour the default for help, text names and the keys of `json-pretty` and `yaml`. Using it, the maintainer found that the output they read most is still plain, or looks plain.

Measured on `myip 0.4.0` (a pipe for the bytes, `script` for a terminal) and `jq 1.7.1`:

| Command | Escape bytes today |
|---|---|
| `myip --color always` | none: the passthrough ignores `--color` (ADR 0002, Scope) |
| `myip ip --color always` | none |
| `myip where --format json-pretty --color always` | keys `ESC[36m`, `null` `ESC[2m`, string values plain |
| `myip local --format yaml --color always` | the same, for YAML |
| `myip all --color always` | `[public]`, `[local]`, `interfaces`: `ESC[1m` only; `lo0`: `ESC[1;36m`; `(likely virtual)`: `ESC[33m` |
| `echo '{"ip":"1.2.3.4","n":null,"i":1}' \| jq -C .` | keys `ESC[1;34m`, strings `ESC[0;32m`, `null` `ESC[0;90m`, numbers `ESC[0;39m`, braces `ESC[1;39m` |

So three things differ from what people see in `jq`:
- The default command, `myip`, is the one that never colours, and `--color always` there is accepted and ignored: a flag that does nothing is a trap.
- Documents colour keys cyan and leave strings plain. ADR 0005 rejected green strings because green means "verified" in the text reports. In a document that argument does not hold: documents carry no verdict colours, and `jq` users already read green strings as syntax.
- Block names are bold only. Bold is a weight, not a colour, and many themes draw it as bright white, so `[local]` looks uncoloured. In the maintainer's theme cyan (`lo0`) and `jq`'s blue keys look the same, so blue is no better for names.

Facts that shape the design:
- The body of `https://ipinfo.io/json` is 259 bytes of ASCII, pretty-printed with two-space indents, and holds no control byte but `\n` (measured 2026-11-28). It is also untrusted: ADR 0002 says it is "neither styled nor sanitized", so it may hold anything.
- `json-pretty` and `yaml` strings are always quoted by our emitters, so "a string value" is one whole token on one line in both.

## Decision
Colour reaches three more things, with the same switch as before: `--color auto|always|never` (default `auto`), no new flag, no environment variable of our own.

1. **Palette of documents** (`json-pretty`, `yaml` and the passthrough below). Replaces the document palette of ADR 0005:
   - a **key** is bold blue, `ESC[1;34m`, the whole token (quotes included where there are quotes), the same bytes `jq 1.7.1` writes;
   - a **string value** is green, `ESC[32m`, the whole quoted token;
   - **`null`** is dim, `ESC[2m`, as before. The string `"null"` is a string, so it is green;
   - numbers, booleans, punctuation, indentation and keys' colons stay plain.
   Each span is closed by `ESC[0m`, never nests, never holds a newline. In a document colour is **syntax, never meaning**: the green of `"status": "unverified"` is the green of every string, not a verdict. The verdict colours (green, yellow, red) keep their meaning in the text reports only.
2. **The passthrough is coloured like a document.** `myip`, `myip FIELD` and `myip public FIELD` print the raw ipinfo.io body; on top of that, they add the palette above when both hold:
   - colour is on **for a document**, by the same function and the same order as for `json-pretty` and `yaml` today (ADR 0005, `style::enabled_document`), unchanged: `--color always` colours; `--color never` does not; under `--color auto` a non-empty `NO_COLOR`, `CLICOLOR=0` or `TERM=dumb` switch it off, `CLICOLOR_FORCE` is ignored (it neither forces nor disables, so `CLICOLOR_FORCE=1 myip | jq` is unchanged), and otherwise stdout must be a terminal, which on Windows must also be known to understand ANSI codes. This ADR adds no auto-colour rule of its own;
   - the body is **one complete JSON object or array**: the whole body, apart from blanks around it, matches the JSON grammar of RFC 8259 (strings, numbers, `true`, `false`, `null`, commas and colons, balanced and closed), and it has no control character other than `\n`, `\r` and `\t`, and no `DEL`, so the only escape bytes in what we print are our own fixed codes. Success bodies are not validated as JSON by the transport rules (ADR 0001), so this check is the passthrough's own: a body such as `{"ip":"1.2.3.4"` (never closed) is not valid and prints raw.
   Colouring only inserts codes around the tokens of the text we would print anyway; it never re-encodes, re-indents, reorders or sanitizes. "Raw" means what the passthrough prints today under `--color never`: the body as the transport decoded it (ADR 0001's size cap and UTF-8 lossy decoding, which a stripped output cannot undo) followed by one newline if it has none. Removing our codes from the coloured output gives exactly that, so the two are compared with each other, not with the wire bytes. One scan, without recursion, both validates and finds the tokens (a string followed, after blanks, by `:` is a key; any other string is a value; the bare word `null` outside a string is `null`), and the codes are inserted only if it reaches the end of a valid body. Anything else is printed raw, as in 0.4.0. Examples:

   | Body and flags | Output |
   |---|---|
   | `{"ip": "1.2.3.4", "n": null}` and `--color always` | keys blue, `"1.2.3.4"` green, `null` dim; strip gives the body |
   | `1.2.3.4` (`myip ip`) and `--color always` | the body, raw: there is nothing to colour |
   | a JSON body that holds a real ESC byte, and `--color always` | the body, raw, uncoloured: it is not safe to colour |
   | a JSON body and `--json --color always` | the body, raw: `--json` asks for the machine line, as in ADR 0001 and 0002 |

   `--format` on the passthrough stays a usage error (exit 2, no request), as in ADR 0002.
3. **Block names are bold magenta**, `ESC[1;35m`: `[public]`, `[local]`, `[where]`, `[highlights]`, `interfaces`, `egress`, `kubernetes`, `evidence`, and the address families of the `--verify` disagreement report. Why magenta: green, yellow and red are verdicts, bold cyan is names, blue is the key of a document, and magenta is the one colour left that every theme draws apart from them. Names of interfaces and fields stay bold cyan; provenance stays dim; the verdict spans are unchanged.
4. **Unchanged.** The decision order of ADR 0002 and 0005 (`style::enabled` for help and text, `enabled_document` for documents and the passthrough); help (cargo's palette, bold green headings: help carries no verdicts, and is clap's); compact `json` and `--json`; the `public` headline; `--version`; stderr; `schema_version`; every word of every output, **except** the description of `--color` in `--help` (and the README), which says "keys and null of json-pretty and yaml" and must be updated to name string values, the default command and block names. The rest of help keeps its palette and layout.

**Invariants.** For every command, outcome and format, including help, removing the SGR sequences from `--color always` output gives the `--color never` output byte for byte. The one case that needs a word: bytes we did not write. A passthrough body that rule 2 leaves uncoloured is printed raw and identical in every mode, so a body that holds an escape byte of its own is **not** stripped by this rule (the strip test of the passthrough uses a body without escape bytes, and a second test pins that a body with one is identical in all modes). The only escape bytes **we** write in text reports, documents and the coloured passthrough are the fixed codes of this program: reset `ESC[0m`, dim `ESC[2m`, red `ESC[31m`, green `ESC[32m`, yellow `ESC[33m`, bold cyan `ESC[1;36m`, bold blue `ESC[1;34m` and bold magenta `ESC[1;35m` (plain bold `ESC[1m` and cyan `ESC[36m` are no longer used there). **Help** keeps its own palette from ADR 0005 (`ESC[1m`, `ESC[32m`, `ESC[36m`) and its own strip-equals-plain guarantee; this ADR does not touch it. A span never nests and never crosses a newline.

**Dependency.** None. The validating scan of the passthrough is about a hundred lines in our own code, with no JSON crate; `deny.toml` does not change.

**Out of scope, deferred.** A theme, `JQ_COLORS` or `NO_COLOR`-style per-token configuration, colour for numbers and booleans, structural (brace) colour, colour of a body that is not JSON (`myip ip`), colour on stderr.

## Alternatives considered
| Option | For | Against |
|---|---|---|
| Keep cyan keys, plain strings (0.4.0) | no change | the default command and `--format yaml` stay unlike `jq`; the maintainer asked for the `jq` look |
| Copy `jq`'s bytes exactly (`0;32`, `1;39` braces, `0;90`) | identical to `jq` | brace colour needs a span per structural byte in two emitters; `0;90` (bright black) is less portable than dim; the visible result is the same for keys and strings, the bytes we print are already the ones we test |
| Honour `JQ_COLORS` | a user's theme carries over | a configuration surface, parsing, and escapes from the environment reaching stdout; ADR 0002 and 0005 chose a fixed palette |
| Bold green block names, like help | one colour for headings everywhere | green is "verified" in the same text; `[where]` in green above a yellow "unverified" reads as a verdict |
| Bold blue block names | a `jq`-like look | looks like bold cyan in common themes, so names and headings merge |
| Leave the passthrough raw (0.4.0) | zero risk to the bytes | the default command stays plain, which is the report |
| Re-render the passthrough through `json-pretty` | reuses the document emitter | the answer is no longer ipinfo.io's bytes (ADR 0001); a non-JSON answer cannot be rendered |
| Make `--color` a usage error on a passthrough that cannot be coloured | no silent flag | breaks every script that passes `--color` globally, which ADR 0002 allowed |
| Let `CLICOLOR_FORCE` force the passthrough | one rule for text | the passthrough is a document read by `jq`; ADR 0005 already settled that case |

## Consequences
- Easier: reading the default command, `yaml` and `json-pretty` on a terminal; headings stand out in `local`, `where` and `all`; one palette for every document.
- Harder: on a terminal, or under `--color always`, the passthrough is no longer byte-identical to the answer: it carries our codes. A pipe, a file and `$(myip)` are still the raw body, and a script that forces colour into a parser was already told not to (README).
- Documents: a pipe, a file and `$(...)` are byte-identical to 0.4.0 unless `--color always` is given; `CLICOLOR_FORCE` does not change that.
- The 0.4.0 palette of documents changes (cyan keys become bold blue keys, strings become green) in a minor release; a test per output pins the new codes.
- Cannot do now: a theme, colour of numbers and booleans, colour of a plain-text answer.

## Reversal
Cheap until a script depends on the escape bytes, which it cannot do by accident: they appear only on a terminal or under an explicit `--color always`. To undo, restore the 0.4.0 palette and the raw passthrough in one release and supersede this ADR. Revisit if a provider's body proves to hold a shape the scan colours wrongly (the strip-equals-plain test of the passthrough fails), if a theme draws bold magenta badly, or if users ask for `JQ_COLORS`.
