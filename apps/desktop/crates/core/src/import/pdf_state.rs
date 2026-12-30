//! What a page's operators set up before they print: the place and the look of
//! the text, and the run that is being put together.

pub(super) type Matrix = [f64; 6];

pub(super) const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
pub(super) fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    [
        a[0] * b[0] + a[2] * b[1],
        a[1] * b[0] + a[3] * b[1],
        a[0] * b[2] + a[2] * b[3],
        a[1] * b[2] + a[3] * b[3],
        a[0] * b[4] + a[2] * b[5] + a[4],
        a[1] * b[4] + a[3] * b[5] + a[5],
    ]
}

pub(super) fn moved(m: &Matrix, x: f64, y: f64) -> Matrix {
    let mut moved = *m;
    moved[4] = m[0] * x + m[2] * y + m[4];
    moved[5] = m[1] * x + m[3] * y + m[5];
    moved
}

pub(super) fn matrix(values: &[f64]) -> Option<Matrix> {
    values.try_into().ok()
}

#[derive(Clone, Debug)]
pub(super) struct State {
    pub ctm: Matrix,
    pub font: Option<usize>,
    pub font_name: Option<Vec<u8>>,
    pub size: f64,
    pub text: Matrix,
    pub line: Matrix,
    pub char_space: f64,
    pub word_space: f64,
    pub leading: f64,
    pub stretch: f64,
    pub rise: f64,
}

impl Default for State {
    fn default() -> Self {
        Self {
            ctm: IDENTITY,
            font: None,
            font_name: None,
            size: 0.0,
            text: IDENTITY,
            line: IDENTITY,
            char_space: 0.0,
            word_space: 0.0,
            leading: 0.0,
            stretch: 1.0,
            rise: 0.0,
        }
    }
}

impl State {
    pub fn advance(&mut self, x: f64) {
        self.text = moved(&self.text, x, 0.0);
    }

    pub fn next_line(&mut self, x: f64, y: f64) {
        self.line = moved(&self.line, x, y);
        self.text = self.line;
    }

    pub fn scale(&self) -> f64 {
        self.ctm[0].hypot(self.ctm[1]) * self.line[0].hypot(self.line[1])
    }
}

/// The run that is being put together.
pub(super) struct Run {
    pub is_open: bool,
    pub text: String,
    pub total_width: f64,
    pub width: f64,
    pub height: f64,
    /// Where the last glyph ended.
    pub last: Option<Matrix>,
    pub last_rise: f64,
    pub scale: f64,
    pub transform: Matrix,
    pub font: usize,
    /// The limits of the gaps, which depend on the size of the text.
    pub size: Option<f64>,
}

impl Run {
    pub fn new() -> Self {
        Self {
            is_open: false,
            text: String::new(),
            total_width: 0.0,
            width: 0.0,
            height: 0.0,
            last: None,
            last_rise: 0.0,
            scale: 0.0,
            transform: IDENTITY,
            font: 0,
            size: None,
        }
    }

    /// A gap limit as a part of the text's size, or the given one before any
    /// text was read.
    pub fn limit(&self, part: f64, unset: f64) -> f64 {
        self.size.map_or(unset, |size| size * part)
    }
}
