use std::fmt::Write as FmtWrite;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color(pub u8, pub u8, pub u8);

#[derive(Clone, Copy, Debug, Default)]
struct Cell { ch: char, fg: Option<Color> }

pub struct Canvas {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
}

impl Canvas {
    pub fn new(width: usize, height: usize) -> Self {
        let width = width.clamp(1, 240);
        let height = height.clamp(1, 100);
        Self { width, height, cells: vec![Cell { ch: ' ', fg: None }; width * height] }
    }

    pub fn width(&self) -> usize { self.width }
    pub fn height(&self) -> usize { self.height }

    pub fn put(&mut self, x: usize, y: usize, ch: char, fg: Option<Color>) {
        if x < self.width && y < self.height {
            self.cells[y * self.width + x] = Cell { ch, fg };
        }
    }

    pub fn text(&mut self, x: usize, y: usize, value: &str, fg: Option<Color>) {
        if x >= self.width || y >= self.height { return; }
        for (offset, ch) in value.chars().take(self.width - x).enumerate() {
            self.put(x + offset, y, ch, fg);
        }
    }

    pub fn box_outline(&mut self, x: usize, y: usize, width: usize, height: usize, fg: Option<Color>) {
        if width < 2 || height < 2 || x >= self.width || y >= self.height { return; }
        let right = x.saturating_add(width - 1);
        let bottom = y.saturating_add(height - 1);
        let visible_right = right.min(self.width - 1);
        let visible_bottom = bottom.min(self.height - 1);

        for px in x..=visible_right {
            let ch = if px == x || px == right { '+' } else { '-' };
            self.put(px, y, ch, fg);
            if bottom < self.height { self.put(px, bottom, ch, fg); }
        }
        for py in y.saturating_add(1)..visible_bottom {
            self.put(x, py, '|', fg);
            if right < self.width { self.put(right, py, '|', fg); }
        }
    }

    pub fn render(&self, color_enabled: bool) -> String {
        let mut output = String::new();
        let mut active: Option<Color> = None;
        for y in 0..self.height {
            for x in 0..self.width {
                let cell = self.cells[y * self.width + x];
                if color_enabled && cell.fg != active {
                    match cell.fg {
                        Some(Color(r, g, b)) => { let _ = write!(output, "\x1b[38;2;{r};{g};{b}m"); }
                        None => output.push_str("\x1b[0m"),
                    }
                    active = cell.fg;
                }
                output.push(cell.ch);
            }
            if color_enabled { output.push_str("\x1b[0m"); }
            active = None;
            if y + 1 < self.height { output.push('\\n'); }
        }
        output
    }
}

#[cfg(test)]
mod tests {
    use super::{Canvas, Color};

    #[test]
    fn clips_text_at_canvas_edge() {
        let mut canvas = Canvas::new(5, 2);
        canvas.text(3, 0, "hello", None);
        assert_eq!(canvas.render(false).lines().next().unwrap(), "   he");
    }

    #[test]
    fn draws_box_corners() {
        let mut canvas = Canvas::new(5, 3);
        canvas.box_outline(0, 0, 5, 3, Some(Color(1, 2, 3)));
        assert_eq!(canvas.render(false), "+---+\\n|   |\\n+---+");
    }

    #[test]
    fn huge_box_coordinates_are_clipped() {
        let mut canvas = Canvas::new(5, 3);
        canvas.box_outline(0, 0, usize::MAX, usize::MAX, None);
        assert_eq!(canvas.render(false).lines().count(), 3);
    }
}
