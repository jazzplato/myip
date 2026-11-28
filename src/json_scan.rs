//! Colours an ipinfo.io JSON body without re-encoding it (ADR 0006, decision 2).

use crate::style::Style;

/// `body` with a key bold blue, a string value green and a `null` dim, or `None` when it is
/// not eligible and must be printed as it came: `style` is plain, the body is not one
/// complete valid JSON object or array, or it holds a control character other than a
/// newline, a carriage return and a tab.
pub fn colour(_body: &str, _style: Style) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;
    use crate::style::testing::{assert_balanced, strip};

    const ESC: &str = "\u{1b}";

    fn painted(body: &str) -> Option<String> {
        colour(body, Style::Ansi)
    }

    fn key(text: &str) -> String {
        Style::Ansi.key(text)
    }

    fn string(text: &str) -> String {
        Style::Ansi.string(text)
    }

    fn null() -> String {
        Style::Ansi.dim("null")
    }

    #[test]
    fn keys_strings_and_nulls_are_coloured_and_every_other_byte_is_kept() {
        let body = "{\n  \"a\": [1, -1.5e+3, true, false, null, \"x\"],\n  \"b\": {},\n  \"c\": \"null\"\n}\n";
        let expected = format!(
            "{{\n  {}: [1, -1.5e+3, true, false, {}, {}],\n  {}: {{}},\n  {}: {}\n}}\n",
            key("\"a\""),
            null(),
            string("\"x\""),
            key("\"b\""),
            key("\"c\""),
            string("\"null\"")
        );
        assert_eq!(painted(body), Some(expected));
    }

    #[test]
    fn a_token_is_the_whole_string_with_its_quotes_and_escapes() {
        let body = r#"{"a\"b\\": "\u00e9\n\/", "é😀": "日本"}"#;
        let expected = format!(
            "{{{}: {}, {}: {}}}",
            key(r#""a\"b\\""#),
            string(r#""\u00e9\n\/""#),
            key("\"é😀\""),
            string("\"日本\"")
        );
        assert_eq!(painted(body), Some(expected));
        // An escaped ESC is text, not a control character.
        let body = r#"["\u001b[31m"]"#;
        assert_eq!(
            painted(body),
            Some(format!("[{}]", string(r#""\u001b[31m""#)))
        );
    }

    #[test]
    fn a_key_is_the_string_before_a_colon_and_nothing_else_is() {
        let body = r#"{"a":"b","c":{"d":"e"},"f":["g","h"]}"#;
        let expected = format!(
            "{{{}:{},{}:{{{}:{}}},{}:[{},{}]}}",
            key("\"a\""),
            string("\"b\""),
            key("\"c\""),
            key("\"d\""),
            string("\"e\""),
            key("\"f\""),
            string("\"g\""),
            string("\"h\"")
        );
        assert_eq!(painted(body), Some(expected));
    }

    #[test]
    fn blanks_around_the_value_and_empty_containers_are_kept_as_they_are() {
        for body in [
            "[]",
            "{}",
            "  \t\r\n[]\n\n",
            "\n{ }\n",
            "[ [ ] , { } ]",
            "[0,-0,0.5,1E5]",
        ] {
            assert_eq!(painted(body).as_deref(), Some(body), "{body:?}");
        }
    }

    #[test]
    fn plain_style_never_paints() {
        assert_eq!(colour("{\"a\": \"b\"}", Style::Plain), None);
    }

    #[test]
    fn a_body_that_is_not_one_valid_object_or_array_is_not_painted() {
        for body in [
            "",
            "   ",
            "{",
            "[",
            "]",
            "}",
            "{\"a\"",
            "{\"a\":",
            "{\"a\":1",
            "[1,]",
            "{\"a\":1,}",
            "[,1]",
            "{,}",
            "[01]",
            "[1.]",
            "[.5]",
            "[1e]",
            "[-]",
            "[+1]",
            "[nul]",
            "[nulll]",
            "[True]",
            "[NaN]",
            "[\"a]",
            "[\"\\x\"]",
            "[\"\\u12\"]",
            "[\"\\u12G4\"]",
            "[\"a\nb\"]",
            "['a']",
            "{} {}",
            "[] x",
            "[]]",
            "{\"a\" 1}",
            "{\"a\"}",
            "{1:2}",
            "{\"a\":1 \"b\":2}",
            "[1 2]",
            "[}",
            "{]",
            "\"x\"",
            "1",
            "null",
            "true",
            "\u{feff}[]",
            "[1] \u{a0}",
        ] {
            assert_eq!(painted(body), None, "{body:?}");
        }
    }

    #[test]
    fn a_body_with_a_control_character_is_not_painted_even_if_it_is_valid_otherwise() {
        for body in [
            "[\"\u{1b}[31m\"]",
            "{\"\u{1b}\": 1}",
            "[\"\u{7f}\"]",
            "[\"\u{85}\"]",
            "[\"\u{9b}31m\"]",
            "[\"\0\"]",
            "[\"\u{8}\"]",
            "[\u{1b}]",
            "[]\u{1b}",
            "\u{1b}[]",
            "[\u{c}]",
            "[\u{b}]",
        ] {
            assert_eq!(painted(body), None, "{body:?}");
        }
    }

    #[test]
    fn deep_and_big_bodies_neither_overflow_the_stack_nor_hang() {
        let start = Instant::now();
        let open = "[".repeat(100_000);
        assert_eq!(painted(&open), None);
        let closed = format!("{open}{}", "]".repeat(100_000));
        assert_eq!(painted(&closed).as_deref(), Some(closed.as_str()));
        let objects = format!("{}1{}", "{\"a\":".repeat(50_000), "}".repeat(50_000));
        let coloured = painted(&objects).expect("a valid body");
        assert_eq!(strip(&coloured), objects);
        assert_eq!(coloured.matches("\u{1b}[1;34m").count(), 50_000);
        let wrong_close = format!("{}{}", "[".repeat(50_000), "}".repeat(50_000));
        assert_eq!(painted(&wrong_close), None);
        let big = format!("[{}1]", "1,".repeat(1 << 19));
        assert!(big.len() > 1 << 20);
        assert_eq!(painted(&big).as_deref(), Some(big.as_str()));
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "{:?}",
            start.elapsed()
        );
    }

    /// A small deterministic generator, so a failure repeats and no dependency is needed.
    struct Rng(u64);

    impl Rng {
        fn below(&mut self, n: usize) -> usize {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            usize::try_from(self.0 % n as u64).expect("fits")
        }
    }

    #[derive(Default)]
    struct Counts {
        keys: usize,
        strings: usize,
        nulls: usize,
    }

    fn blanks(rng: &mut Rng, out: &mut String) {
        for _ in 0..rng.below(3) {
            out.push([' ', '\t', '\n', '\r'][rng.below(4)]);
        }
    }

    fn quoted(rng: &mut Rng, out: &mut String) {
        const PIECES: [&str; 14] = [
            "", "abc", "a b", "\\\"", "\\\\", "\\u00e9", "é", "日本", "null", "\\/", "\\n",
            "\\u001b", ":,{[", "😀",
        ];
        out.push('"');
        for _ in 0..rng.below(4) {
            out.push_str(PIECES[rng.below(PIECES.len())]);
        }
        out.push('"');
    }

    fn value(rng: &mut Rng, depth: usize, out: &mut String, counts: &mut Counts) {
        const NUMBERS: [&str; 8] = [
            "0",
            "-0",
            "12",
            "-1.5",
            "1e5",
            "1E+2",
            "0.25e-3",
            "123456789012345678901234567890",
        ];
        match rng.below(if depth >= 4 { 5 } else { 7 }) {
            0 => {
                out.push_str("null");
                counts.nulls += 1;
            }
            1 => out.push_str("true"),
            2 => out.push_str("false"),
            3 => out.push_str(NUMBERS[rng.below(NUMBERS.len())]),
            4 => {
                quoted(rng, out);
                counts.strings += 1;
            }
            _ => container(rng, depth + 1, out, counts),
        }
    }

    fn container(rng: &mut Rng, depth: usize, out: &mut String, counts: &mut Counts) {
        let object = rng.below(2) == 0;
        out.push(if object { '{' } else { '[' });
        blanks(rng, out);
        for item in 0..rng.below(4) {
            if item > 0 {
                out.push(',');
                blanks(rng, out);
            }
            if object {
                quoted(rng, out);
                counts.keys += 1;
                blanks(rng, out);
                out.push(':');
                blanks(rng, out);
            }
            value(rng, depth, out, counts);
            blanks(rng, out);
        }
        out.push(if object { '}' } else { ']' });
    }

    fn generated(rng: &mut Rng) -> (String, Counts) {
        let (mut body, mut counts) = (String::new(), Counts::default());
        blanks(rng, &mut body);
        container(rng, 0, &mut body, &mut counts);
        blanks(rng, &mut body);
        (body, counts)
    }

    #[test]
    fn a_generated_valid_body_is_painted_token_by_token_and_strips_to_itself() {
        let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
        for _ in 0..2000 {
            let (body, counts) = generated(&mut rng);
            let coloured = painted(&body).unwrap_or_else(|| panic!("not painted: {body:?}"));
            assert_eq!(strip(&coloured), body);
            assert_balanced(&coloured);
            assert_eq!(
                coloured.matches("\u{1b}[1;34m").count(),
                counts.keys,
                "{body:?}"
            );
            assert_eq!(
                coloured.matches("\u{1b}[32m").count(),
                counts.strings,
                "{body:?}"
            );
            assert_eq!(
                coloured.matches("\u{1b}[2m").count(),
                counts.nulls,
                "{body:?}"
            );
            assert!(!strip(&coloured).contains(ESC));
        }
    }

    #[test]
    fn a_strict_prefix_of_a_valid_body_is_never_painted() {
        let mut rng = Rng(0x0123_4567_89ab_cdef);
        for _ in 0..300 {
            let (body, _) = generated(&mut rng);
            let whole = body.trim_end_matches([' ', '\t', '\n', '\r']).len();
            for cut in (0..whole).filter(|cut| body.is_char_boundary(*cut)) {
                assert_eq!(painted(&body[..cut]), None, "{:?}", &body[..cut]);
            }
        }
    }

    #[test]
    fn whatever_is_painted_strips_to_the_raw_body() {
        let mut rng = Rng(0xdead_beef_cafe_f00d);
        const ALPHABET: [char; 24] = [
            '{', '}', '[', ']', '"', ',', ':', '\\', ' ', '\n', '\t', 'n', 'u', 'l', 't', 'r', 'e',
            '0', '1', '-', '.', 'E', '+', 'a',
        ];
        let mut painted_any = 0;
        for _ in 0..20_000 {
            let body: String = (0..rng.below(24))
                .map(|_| ALPHABET[rng.below(ALPHABET.len())])
                .collect();
            if let Some(coloured) = painted(&body) {
                painted_any += 1;
                assert_eq!(strip(&coloured), body);
                assert_balanced(&coloured);
            }
        }
        assert!(painted_any > 0, "the alphabet never made a valid body");

        // One byte of a valid body deleted, or one odd character put in.
        const ODD: [char; 12] = [
            '{', '}', '[', ']', '"', ',', ':', '\\', '0', '.', '\u{1b}', '\u{7f}',
        ];
        for _ in 0..3000 {
            let (body, _) = generated(&mut rng);
            let chars: Vec<char> = body.chars().collect();
            let at = rng.below(chars.len() + 1);
            let mut mutated: Vec<char> = chars.clone();
            if rng.below(2) == 0 && at < chars.len() {
                mutated.remove(at);
            } else {
                mutated.insert(at, ODD[rng.below(ODD.len())]);
            }
            let mutated: String = mutated.into_iter().collect();
            if let Some(coloured) = painted(&mutated) {
                assert_eq!(strip(&coloured), mutated);
                assert_balanced(&coloured);
            }
        }
    }
}
