//! How `local`, `where` and `all` print: a JSON or YAML document or plain text on stdout, and
//! with `-v` a trace of what was looked at on stderr.

use std::io::{self, Write};

use crate::cli::{Format, Options};
use crate::env::RecordingEnv;
use crate::json::Json;
use crate::sanitize;
use crate::style::Style;
use crate::yaml;

/// `json` as the document `format` asks for, ending with a newline; `None` for text, which
/// each command lays out itself. `style` colours the keys and `null` of `json-pretty` and
/// `yaml`; compact `json` is never styled.
pub fn document(json: &Json, format: Format, style: Style) -> Option<String> {
    match format {
        Format::Text => None,
        Format::Json => Some(format!("{}\n", json.render(false))),
        Format::JsonPretty => Some(format!("{}\n", json.render_styled(true, style))),
        Format::Yaml => Some(yaml::render_styled(json, style)),
    }
}

/// Prints `json` as the document `--format` (or `--json`) asks for, otherwise `text` (when
/// there is any). Plain mode prints nothing on stdout when `text` is `None`: a failure
/// belongs on stderr.
///
/// This is the boundary where text stops being trusted: control characters in `text`
/// (other than its own newlines) are shown as visible escapes, never printed raw.
pub fn emit(
    options: &Options,
    json: &Json,
    text: Option<&str>,
    style: Style,
    out: &mut dyn Write,
) -> io::Result<()> {
    if let Some(document) = document(json, options.format(), style) {
        out.write_all(document.as_bytes())
    } else if let Some(text) = text {
        out.write_all(style.clean(text).as_bytes())
    } else {
        Ok(())
    }
}

/// One `myip: ` line on stderr, with control characters shown as visible escapes.
pub fn diagnostic(err: &mut dyn Write, message: &str) {
    let _ = writeln!(err, "myip: {}", sanitize::escape(message));
}

/// With `-v`: every variable and file that was consulted, then the notes about what could
/// not be determined. Without `-v` nothing is written.
pub fn trace(options: &Options, env: &RecordingEnv<'_>, notes: &[String], err: &mut dyn Write) {
    if !options.verbose {
        return;
    }
    for access in env.accesses() {
        diagnostic(err, &access.to_string());
    }
    for note in notes {
        diagnostic(err, note);
    }
}

/// Maps a failed stdout write to exit code 1, like the legacy command does.
pub fn exit_code(written: io::Result<()>, otherwise: u8) -> u8 {
    if written.is_ok() { otherwise } else { 1 }
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;
    use crate::cli::Cli;
    use crate::env::Env;
    use crate::env::testing::FakeEnv;

    fn options(args: &[&str]) -> Options {
        Cli::try_parse_from(std::iter::once("myip").chain(args.iter().copied()))
            .unwrap()
            .options
    }

    fn printed(args: &[&str], json: &Json, text: Option<&str>) -> String {
        let mut out = Vec::new();
        emit(&options(args), json, text, Style::Plain, &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn text_shows_control_characters_visibly_and_keeps_its_own_newlines() {
        let text = "a\u{1b}[2Jb\nc\r\u{7f}\u{9b}\u{202e}\0\t\n";
        assert_eq!(
            printed(&[], &Json::Null, Some(text)),
            "a\\x1b[2Jb\nc\\r\\x7f\\x9b\\u{202e}\\x00\\t\n"
        );
    }

    #[test]
    fn ordinary_text_including_non_ascii_is_printed_as_is() {
        let text = "interfaces (observed)\n  h\u{e9}llo \u{4e16}\u{754c} \u{1f980}\n";
        assert_eq!(printed(&[], &Json::Null, Some(text)), text);
    }

    fn styled(args: &[&str], json: &Json, text: Option<&str>) -> String {
        let mut out = Vec::new();
        emit(&options(args), json, text, Style::Ansi, &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn a_pretty_document_and_a_yaml_document_are_styled_and_compact_json_is_not() {
        let json = Json::object([("name", "null".into()), ("missing", Json::Null)]);
        let blue = |key: &str| format!("\u{1b}[1;34m{key}\u{1b}[0m");
        let green = "\u{1b}[32m\"null\"\u{1b}[0m";
        let null = "\u{1b}[2mnull\u{1b}[0m";
        assert_eq!(
            styled(&["--format", "json-pretty"], &json, None),
            format!(
                "{{\n  {}: {green},\n  {}: {null}\n}}\n",
                blue("\"name\""),
                blue("\"missing\"")
            )
        );
        assert_eq!(
            styled(&["--format", "yaml"], &json, None),
            format!("{}: {green}\n{}: {null}\n", blue("name"), blue("missing"))
        );
        for args in [&["--format", "json"][..], &["--json"][..]] {
            assert_eq!(
                styled(args, &json, None),
                printed(args, &json, None),
                "{args:?}"
            );
            assert_eq!(
                styled(args, &json, None),
                "{\"name\":\"null\",\"missing\":null}\n"
            );
        }
    }

    #[test]
    fn a_plain_style_gives_the_same_document_as_before() {
        let json = Json::object([("missing", Json::Null)]);
        assert_eq!(
            printed(&["--format", "json-pretty"], &json, None),
            "{\n  \"missing\": null\n}\n"
        );
        assert_eq!(
            printed(&["--format", "yaml"], &json, None),
            "missing: null\n"
        );
    }

    #[test]
    fn text_is_not_a_document_whatever_the_style() {
        let json = Json::Null;
        assert_eq!(document(&json, Format::Text, Style::Ansi), None);
        assert_eq!(document(&json, Format::Text, Style::Plain), None);
    }

    fn diagnosed(message: &str) -> String {
        let mut err = Vec::new();
        diagnostic(&mut err, message);
        String::from_utf8(err).unwrap()
    }

    fn traced(args: &[&str], notes: &[String]) -> String {
        let fake = FakeEnv::new().var("POD_NAME", "web");
        let env = RecordingEnv::new(&fake);
        let _ = env.var("POD_NAME");
        let mut err = Vec::new();
        trace(&options(args), &env, notes, &mut err);
        String::from_utf8(err).unwrap()
    }

    #[test]
    fn a_diagnostic_is_one_prefixed_line_with_visible_escapes() {
        assert_eq!(diagnosed("a\u{1b}[2J\n"), "myip: a\\x1b[2J\\n\n");
        assert_eq!(
            diagnosed("\r\0\u{85}\u{7f}\u{202e}\t"),
            "myip: \\r\\x00\\x85\\x7f\\u{202e}\\t\n"
        );
        assert_eq!(diagnosed("plain h\u{e9}llo"), "myip: plain h\u{e9}llo\n");
    }

    #[test]
    fn verbose_trace_notes_show_control_characters_visibly() {
        let notes = [
            "read /etc/resolv.conf: a\u{1b}[2J\n".to_owned(),
            "interface en\u{202e}0: \r".to_owned(),
        ];
        let err = traced(&["-v"], &notes);
        assert_eq!(
            err,
            "myip: env POD_NAME\n\
             myip: read /etc/resolv.conf: a\\x1b[2J\\n\n\
             myip: interface en\\u{202e}0: \\r\n"
        );
    }

    #[test]
    fn trace_without_verbose_writes_nothing() {
        let notes = ["a\u{1b}[2J".to_owned()];
        assert_eq!(traced(&[], &notes), "");
    }

    #[test]
    fn json_mode_prints_one_line_and_never_the_text() {
        let json = Json::object([("name", "a\u{1b}\u{85}\u{202e}b".into())]);
        let out = printed(&["--json"], &json, Some("text\n"));
        assert_eq!(out, "{\"name\":\"a\\u001b\\u0085\\u202eb\"}\n");
    }
}
