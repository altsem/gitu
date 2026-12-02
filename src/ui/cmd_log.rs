use std::sync::{Arc, RwLock};

use unicode_segmentation::UnicodeSegmentation;

use crate::style::Style;

use crate::cmd_log::{CmdLog, CmdLogEntry};
use crate::config::Config;
use crate::ui::layout::opts;
use crate::ui::{DASHES, Span, UiTree, layout_line, layout_span, repeat_chars};

pub(crate) fn layout_cmd_log<'a>(
    layout: &mut UiTree<'a>,
    log: &CmdLog,
    config: &Config,
    width: usize,
) {
    if log.is_empty() {
        return;
    }

    repeat_chars(layout, width, DASHES, Style::from(&config.style.separator));

    layout.col(opts(), |layout| {
        for entry in &log.entries {
            layout_entry(layout, entry, config);
        }
    });
}

/// The entry is read under a lock, so its spans have to be owned.
fn layout_entry<'a>(layout: &mut UiTree<'a>, entry: &Arc<RwLock<CmdLogEntry>>, config: &Config) {
    match &*entry.read().unwrap() {
        CmdLogEntry::Cmd { args, out } => {
            layout.row(opts(), |layout| {
                layout_span(
                    layout,
                    (
                        if out.is_some() { "$ " } else { "Running: " }.into(),
                        Style::from(&config.style.info_msg),
                    ),
                );
                layout_span(
                    layout,
                    (args.to_string().into(), Style::from(&config.style.command)),
                );
            });

            for line in out.iter().flatten() {
                layout_output_line(layout, line);
            }
        }
        CmdLogEntry::Error(err) => layout_line(
            layout,
            format!("! {err}").into(),
            Style::from(&config.style.error_msg),
        ),
        CmdLogEntry::Info(msg) => layout_line(
            layout,
            format!("> {msg}").into(),
            Style::from(&config.style.info_msg),
        ),
    }
}

fn layout_output_line(layout: &mut UiTree, line: &[Span<'static>]) {
    if let [span] = line {
        layout_line(layout, span.text.clone(), span.style);
        return;
    }

    let mut text = String::new();
    let mut styles = Vec::with_capacity(line.len());
    for span in line {
        styles.push((text.len(), span.style));
        text.push_str(span.text());
    }

    layout.row(opts(), |layout| {
        // Use the visible text's word boundaries for wrapping.
        for (start, word) in text.split_word_bound_indices() {
            let end = start + word.len();
            let current = styles.partition_point(|&(offset, _)| offset <= start) - 1;
            let mut span = Span::new(word.to_owned().into(), styles[current].1);
            span.style_changes = styles[current + 1..]
                .iter()
                .take_while(|&&(offset, _)| offset < end)
                .map(|&(offset, style)| (offset - start, style))
                .collect();
            layout.leaf(span);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cmd_log::parse_output;
    use crate::style::Color;
    use crate::ui::layout::Payload;

    #[test]
    fn styled_output_wraps_the_whole_word() {
        let output = parse_output("leadingtext abc\x1b[31mXYZ\x1b[0msuffixZZ");
        let mut layout = UiTree::new();
        layout_output_line(&mut layout, &output[0]);
        let computed = layout.compute([17, 2]);

        let last = computed.iter().last().unwrap();
        let Payload::Leaf(word) = last.data else {
            panic!("expected a word");
        };
        assert_eq!(last.pos, [0, 1]);
        assert_eq!(word.text(), "abcXYZsuffixZZ");
        assert_eq!(word.style_changes.len(), 2);
        assert_eq!(word.style_changes[0].0, 3);
        assert_eq!(word.style_changes[0].1.fg, Some(Color::Indexed(1)));
        assert_eq!(word.style_changes[1], (6, Style::new()));
    }
}
