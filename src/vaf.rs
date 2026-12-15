use crate::canvas::{Canvas, Color};
use crate::parser::tokenize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Element {
    Text { x: usize, y: usize, color: Color, value: String },
    Box { x: usize, y: usize, width: usize, height: usize, color: Color },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Document {
    pub width: usize,
    pub height: usize,
    pub elements: Vec<Element>,
}

impl Document {
    /// Parses VAF 0.1, a deliberately small line-oriented visual document format.
    ///
    /// Example:
    /// canvas 48 12
    /// text 2 2 100 210 255 "Hello from VYSH"
    /// box 1 1 46 10 255 105 190
    pub fn parse(source: &str) -> Result<Self, String> {
        let mut width = 80usize;
        let mut height = 24usize;
        let mut elements = Vec::new();
        let mut saw_canvas = false;

        for (line_index, raw) in source.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') { continue; }
            let args = tokenize(line).map_err(|e| format!("VAF line {}: {e}", line_index + 1))?;
            if args.is_empty() { continue; }

            let fail = |message: &str| format!("VAF line {}: {message}", line_index + 1);
            match args[0].as_str() {
                "canvas" => {
                    if saw_canvas { return Err(fail("canvas can only be declared once")); }
                    if args.len() != 3 { return Err(fail("expected: canvas WIDTH HEIGHT")); }
                    width = number(&args[1], "canvas width").map_err(|e| fail(&e))?;
                    height = number(&args[2], "canvas height").map_err(|e| fail(&e))?;
                    if width == 0 || height == 0 || width > 240 || height > 100 {
                        return Err(fail("canvas dimensions must be within 1..=240 by 1..=100"));
                    }
                    saw_canvas = true;
                }
                "text" => {
                    if args.len() < 7 { return Err(fail("expected: text X Y R G B TEXT")); }
                    elements.push(Element::Text {
                        x: number(&args[1], "x").map_err(|e| fail(&e))?,
                        y: number(&args[2], "y").map_err(|e| fail(&e))?,
                        color: Color(
                            channel(&args[3]).map_err(|e| fail(&e))?,
                            channel(&args[4]).map_err(|e| fail(&e))?,
                            channel(&args[5]).map_err(|e| fail(&e))?,
                        ),
                        value: args[6..].join(" "),
                    });
                }
                "box" => {
                    if args.len() != 8 { return Err(fail("expected: box X Y WIDTH HEIGHT R G B")); }
                    elements.push(Element::Box {
                        x: number(&args[1], "x").map_err(|e| fail(&e))?,
                        y: number(&args[2], "y").map_err(|e| fail(&e))?,
                        width: number(&args[3], "width").map_err(|e| fail(&e))?,
                        height: number(&args[4], "height").map_err(|e| fail(&e))?,
                        color: Color(
                            channel(&args[5]).map_err(|e| fail(&e))?,
                            channel(&args[6]).map_err(|e| fail(&e))?,
                            channel(&args[7]).map_err(|e| fail(&e))?,
                        ),
                    });
                }
                command => return Err(fail(&format!("unknown VAF element '{command}'"))),
            }
        }

        if !saw_canvas { return Err("VAF document is missing 'canvas WIDTH HEIGHT'".to_owned()); }
        Ok(Self { width, height, elements })
    }

    pub fn render(&self, color_enabled: bool) -> String {
        let mut canvas = Canvas::new(self.width, self.height);
        for element in &self.elements {
            match element {
                Element::Text { x, y, color, value } => canvas.text(*x, *y, value, Some(*color)),
                Element::Box { x, y, width, height, color } => {
                    canvas.box_outline(*x, *y, *width, *height, Some(*color));
                }
            }
        }
        canvas.render(color_enabled)
    }
}

fn number(value: &str, label: &str) -> Result<usize, String> {
    value.parse::<usize>().map_err(|_| format!("invalid {label}: '{value}'"))
}

fn channel(value: &str) -> Result<u8, String> {
    value.parse::<u8>().map_err(|_| format!("invalid RGB channel: '{value}'"))
}

#[cfg(test)]
mod tests {
    use super::{Document, Element};

    #[test]
    fn parses_text_and_box_elements() {
        let doc = Document::parse("canvas 20 6\nbox 0 0 20 6 10 20 30\ntext 2 2 255 100 80 \"hello vysh\"").unwrap();
        assert_eq!(doc.width, 20);
        assert_eq!(doc.height, 6);
        assert_eq!(doc.elements.len(), 2);
        assert!(matches!(doc.elements[1], Element::Text { .. }));
    }

    #[test]
    fn rejects_invalid_rgb_channel() {
        assert!(Document::parse("canvas 10 5\ntext 0 0 999 0 0 bad").is_err());
    }

    #[test]
    fn rejects_oversized_canvas() {
        assert!(Document::parse("canvas 999 5").is_err());
    }
}
