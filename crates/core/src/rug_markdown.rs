use pulldown_cmark::{Event, Parser, Tag, TagEnd};

#[derive(Default)]
pub struct Block {
    pub text: String,
    pub heading: bool,
    pub code: bool,
}

pub fn blocks(source: &str) -> Vec<Block> {
    let mut result = Vec::new();
    let mut block = Block::default();
    let mut flush = |block: &mut Block| {
        if !block.text.trim().is_empty() {
            result.push(std::mem::take(block));
        }
    };
    for event in Parser::new(source) {
        match event {
            Event::Start(Tag::Heading { .. }) => block.heading = true,
            Event::Start(Tag::CodeBlock(_)) => block.code = true,
            Event::Start(Tag::Item) => block.text.push_str("- "),
            Event::End(
                TagEnd::Paragraph | TagEnd::Heading(_) | TagEnd::Item | TagEnd::CodeBlock,
            ) => {
                flush(&mut block);
            }
            Event::Text(s) | Event::Code(s) => block.text.push_str(&s),
            Event::SoftBreak => block.text.push(' '),
            Event::HardBreak => block.text.push('\n'),
            Event::Rule => {
                flush(&mut block);
                block.text = "------".into();
                flush(&mut block);
            }
            _ => {}
        }
    }
    flush(&mut block);
    result
}

#[cfg(test)]
#[test]
fn markdown_renders_headings_and_lists_without_source_delimiters() {
    let lines = blocks("# Heading\n\n- **item**\n\n`code`");
    assert!(lines[0].heading);
    assert_eq!(lines[0].text, "Heading");
    assert_eq!(lines[1].text, "- item");
    assert_eq!(lines[2].text, "code");
}
