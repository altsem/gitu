use vte::ansi::{self, Attr, Handler, Processor};

use crate::style::{Color, Modifier, Style};
use crate::ui::Span;

pub(crate) type CommandOutput = Vec<Vec<Span<'static>>>;

pub(crate) fn parse_output(text: &str) -> CommandOutput {
    let mut output = Output::default();
    let mut parser: Processor = Processor::new();
    parser.advance(&mut output, text.as_bytes());
    output.flush_span();
    if !output.line.is_empty() {
        output.lines.push(output.line);
    }
    output.lines
}

#[derive(Default)]
struct Output {
    style: Style,
    text: String,
    line: Vec<Span<'static>>,
    lines: CommandOutput,
}

impl Output {
    fn flush_span(&mut self) {
        if !self.text.is_empty() {
            self.line
                .push(Span::new(std::mem::take(&mut self.text).into(), self.style));
        }
    }
}

impl Handler for Output {
    fn input(&mut self, character: char) {
        self.text.push(character);
    }

    fn linefeed(&mut self) {
        self.flush_span();
        self.lines.push(std::mem::take(&mut self.line));
    }

    fn put_tab(&mut self, _: u16) {
        self.text.push('\t');
    }

    fn terminal_attribute(&mut self, attr: Attr) {
        self.flush_span();
        let style = &mut self.style;
        match attr {
            Attr::Reset => *style = Style::new(),
            Attr::Bold => style.add_modifier.insert(Modifier::BOLD),
            Attr::Dim => style.add_modifier.insert(Modifier::DIM),
            Attr::Italic => style.add_modifier.insert(Modifier::ITALIC),
            Attr::Underline
            | Attr::DoubleUnderline
            | Attr::Undercurl
            | Attr::DottedUnderline
            | Attr::DashedUnderline => style.add_modifier.insert(Modifier::UNDERLINED),
            Attr::BlinkSlow => style.add_modifier.insert(Modifier::SLOW_BLINK),
            Attr::BlinkFast => style.add_modifier.insert(Modifier::RAPID_BLINK),
            Attr::Reverse => style.add_modifier.insert(Modifier::REVERSED),
            Attr::Hidden => style.add_modifier.insert(Modifier::HIDDEN),
            Attr::Strike => style.add_modifier.insert(Modifier::CROSSED_OUT),
            Attr::CancelBold => style.add_modifier.remove(Modifier::BOLD),
            Attr::CancelBoldDim => {
                style.add_modifier.remove(Modifier::BOLD);
                style.add_modifier.remove(Modifier::DIM);
            }
            Attr::CancelItalic => style.add_modifier.remove(Modifier::ITALIC),
            Attr::CancelUnderline => style.add_modifier.remove(Modifier::UNDERLINED),
            Attr::CancelBlink => {
                style.add_modifier.remove(Modifier::SLOW_BLINK);
                style.add_modifier.remove(Modifier::RAPID_BLINK);
            }
            Attr::CancelReverse => style.add_modifier.remove(Modifier::REVERSED),
            Attr::CancelHidden => style.add_modifier.remove(Modifier::HIDDEN),
            Attr::CancelStrike => style.add_modifier.remove(Modifier::CROSSED_OUT),
            Attr::Foreground(color) => style.fg = log_color(color),
            Attr::Background(color) => style.bg = log_color(color),
            Attr::UnderlineColor(_) => {}
        }
    }
}

fn log_color(color: ansi::Color) -> Option<Color> {
    match color {
        ansi::Color::Named(color) => u8::try_from(color as usize).ok().map(Color::Indexed),
        ansi::Color::Indexed(index) => Some(Color::Indexed(index)),
        ansi::Color::Spec(rgb) => Some(Color::Rgb(rgb.r, rgb.g, rgb.b)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_colors_and_resets_in_command_output() {
        let output = parse_output("\x1b[31mred\x1b[0m plain \x1b[1;32mgreen\x1b[0m\n");
        assert_eq!(output.len(), 1);
        let spans: Vec<_> = output[0]
            .iter()
            .map(|span| (span.text(), span.style))
            .collect();
        assert_eq!(
            spans,
            vec![
                (
                    "red",
                    Style {
                        fg: Some(Color::Indexed(1)),
                        ..Style::new()
                    },
                ),
                (" plain ", Style::new()),
                (
                    "green",
                    Style {
                        fg: Some(Color::Indexed(2)),
                        add_modifier: Modifier::BOLD,
                        ..Style::new()
                    },
                ),
            ],
        );
    }

    #[test]
    fn keeps_styles_across_lines_and_applies_selective_resets() {
        let output = parse_output("\x1b[38;5;196;48;2;4;5;6mfirst\r\nsecond\x1b[39;49m plain");
        assert_eq!(output.len(), 2);
        let style = Style {
            fg: Some(Color::Indexed(196)),
            bg: Some(Color::Rgb(4, 5, 6)),
            ..Style::new()
        };
        assert_eq!(output[0][0].text(), "first");
        assert_eq!(output[0][0].style, style);
        assert_eq!(output[1][0].text(), "second");
        assert_eq!(output[1][0].style, style);
        assert_eq!(output[1][1].text(), " plain");
        assert_eq!(output[1][1].style, Style::new());
    }

    #[test]
    fn preserves_plain_text_and_blank_lines() {
        let output = parse_output("café\tδ\n\nlast\n");
        assert_eq!(output.len(), 3);
        assert_eq!(output[0][0].text(), "café\tδ");
        assert!(output[1].is_empty());
        assert_eq!(output[2][0].text(), "last");
    }
}
