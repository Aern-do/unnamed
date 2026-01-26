use owo_colors::Style;

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub vertical: char,
    pub tee: char,
    pub corner: char,
    pub horizontal: char,

    pub line: Style,
}

impl Theme {
    pub const ASCII: Theme = Theme {
        vertical: '|',
        tee: '|',
        corner: '`',
        horizontal: '-',

        line: Style::new().dimmed(),
    };

    pub const UNICODE: Theme = Theme {
        vertical: '│',
        tee: '├',
        corner: '└',
        horizontal: '─',

        line: Style::new().dimmed(),
    };
}
