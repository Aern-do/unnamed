use owo_colors::Style;

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub punctuation: Style,
    pub field: Style,
    pub node: Style,
}

impl Theme {
    pub const DEFAULT: Theme = Theme {
        punctuation: Style::new().dimmed(),
        field: Style::new().blue(),
        node: Style::new().green(),
    };
}
