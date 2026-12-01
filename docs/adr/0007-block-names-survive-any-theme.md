# 0007. Block names stay headings in every theme

- Status: accepted
- Date: 2026-12-01
- Issue: #103
- Amends: [0006](0006-jq-style-colour.md) (Decision item 3: the code of a block name; and the bold magenta entry of the list of fixed codes in Invariants)

## Context
ADR 0006 made block names bold magenta (`ESC[1;35m`) because "magenta is the one colour left that every theme draws apart from" the verdict, name and key colours. Its Reversal named the risk: "if a theme draws bold magenta badly". Using 0.5.0, the maintainer reported that `[local]` still looks uncoloured, in two different terminals.

Measured on `myip 0.5.0`: `myip local --color always | head -1 | cat -v` prints `^[[1;35minterfaces^[[0m`, so the binary writes the code the ADR chose. What the terminal draws was measured as the colour of the rendered pixels of a screenshot of each terminal. The numbers, the command and the sampler that reproduces them are in two comments of [#102](https://github.com/jazzplato/myip/issues/102): [the dark terminal](https://github.com/jazzplato/myip/issues/102#issuecomment-7317788442) and [the light one](https://github.com/jazzplato/myip/issues/102#issuecomment-7317333729). The screenshots themselves are not attached.

| Terminal | Magenta forms | Cyan (names) | Blue (keys) |
|---|---|---|---|
| Dark macOS terminal | `1;35`: (255, 255, 255), pure white, the same as plain bold text | `1;36`: (183, 215, 240) pale blue | not measured |
| Light terminal panel of the Copilot app | `35`: (72, 72, 72) grey; `1;35` and `95`: (104, 104, 104) grey | `36`: (48, 95, 41), nearly the green of `32`: (45, 87, 33) | `34`: (33, 55, 34), nearly black |

Facts that follow:
- Magenta is neutral in both terminals: red, green and blue channels are equal. Plain `35`, bold `1;35` and bright `95` all draw grey in the light one.
- In the light terminal bold equals bright in every row (`1;3x` and `9x` give the same pixels), so cargo's bright variants (`1;92`, `1;96`) would draw exactly what we draw.
- Another hue does not help: cyan is nearly green (a verdict colour) and blue is nearly black there, and red, yellow and green are verdicts.
- A theme promises that each ANSI colour is legible on its background, not that the colours differ from one another. The premise of 0006 item 3, one hue that every theme keeps apart, does not hold.

The headings carry no second cue today: no underline, marker or case. With the hue lost, `[local]` is a bold word like any other.

## Decision
Block names are written **bold, underlined and magenta in one sequence, `ESC[1;4;35m`**, closed by `ESC[0m`. Underline does not depend on the palette, so the name is a heading in any theme; magenta stays for themes that draw it.

It applies to exactly the sites of ADR 0006 item 3: `[public]`, `[local]`, `[where]`, `[highlights]`, `interfaces`, `egress`, `kubernetes`, `evidence`, and the address families of the `--verify` disagreement report. Names of interfaces and fields stay bold cyan, provenance stays dim, verdict spans, document keys and strings, help and stderr are unchanged, and the decision order of when colour is on is unchanged. No flag, no environment variable, no theme.

**Invariants.** Unchanged from 0006, with one code replaced: removing the SGR sequences from `--color always` output gives the `--color never` output byte for byte, and a span never nests and never crosses a newline. The fixed codes we write in text reports, documents and the coloured passthrough are still eight: reset `ESC[0m`, dim `ESC[2m`, red `ESC[31m`, green `ESC[32m`, yellow `ESC[33m`, bold cyan `ESC[1;36m`, bold blue `ESC[1;34m` and **bold underlined magenta `ESC[1;4;35m`** (it replaces bold magenta `ESC[1;35m`, which is no longer written).

**Dependency.** None; `deny.toml` does not change.

**Out of scope, deferred.** A `JQ_COLORS`-style or per-token override, a theme, colour on stderr, and any change to the other colours. Revisit the override if users ask for it (see Reversal).

## Alternatives considered
| Option | For | Against |
|---|---|---|
| Plain magenta `35` | no extra code | measured grey (72, 72, 72) in the light terminal; the dark one draws the bold form white |
| Another hue | one code | cyan is nearly green and blue nearly black in the light terminal; red, yellow and green are verdicts |
| cargo's bright variants (`1;92`, `1;96`) | what cargo does | bold equals bright in the light terminal, so nothing changes; cargo has no verdict colours to avoid |
| **Underline on the existing bold magenta** | works whatever the palette; keeps magenta where it shows; one sequence, no nesting | slightly heavier headings |
| Underline without colour | one attribute | loses the colour in themes that do draw magenta |
| Inverse video | unmistakable | too loud for eight short words |
| `JQ_COLORS`-style override | the user fixes their own theme | a configuration surface and environment text near stdout, which 0005 and 0006 deferred; add it when users ask |
| Edit ADR 0006 in place | no new number | rewrites an accepted record; 0006 amended 0005 the same way this ADR amends 0006 |

## Consequences
- Easier: the four headings of `all` and the blocks of `local`, `where` and the disagreement report read as headings in a theme that neutralises magenta.
- Harder: headings are slightly heavier. A script that matched `ESC[1;35m` in coloured reports must match `ESC[1;4;35m`; that code existed for one release (0.5.0). Block names carry colour on a terminal, under an explicit `--color always`, and, for text reports only, when `CLICOLOR_FORCE` is set to a non-empty value other than `0` and `NO_COLOR` is not (ADR 0005 pins this, and `style::enabled`'s tests keep it). So `CLICOLOR_FORCE=1 myip local | ...` receives the new heading bytes without `--color always`, as it received the old ones.
- Unchanged: `--color never`, `NO_COLOR`, a pipe with neither `--color always` nor `CLICOLOR_FORCE`, compact JSON, documents (`CLICOLOR_FORCE` never colours them) and every word of every output are byte for byte what 0.5.0 printed. A terminal that cannot underline still draws bold magenta, as before.
- Cannot do now: choose the colour of a heading; that waits for the override.
- A palette change ships in a minor release (0.6.0), with a test per output that pins the new code. The code lands in [#102](https://github.com/jazzplato/myip/issues/102), which depends on this ADR.

## Reversal
Cheap: restore `ESC[1;35m` in `src/style.rs`, its tests and the README table in one release, and supersede this ADR. Revisit if a terminal draws the underline badly, if headings in the underlined form prove too heavy, or if users ask for an override.
