use ratatui::{
    buffer::Buffer,
    layout::{
        Constraint::{self, Length, Percentage},
        Flex, Layout, Rect,
    },
    style::{Color, Stylize},
    text::Line,
    widgets::{Block, BorderType, Cell, Clear, Padding, Paragraph, Row, Table, Widget},
};

use crate::app::{App, CurrentEditing, CurrentScreen};

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let [header, body, footer] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .areas(area);

        self.render_title(header, buf);
        self.render_pairs_table(body, buf);
        self.render_footer(footer, buf);

        match self.current_screen {
            CurrentScreen::Editing => self.render_editing_popup(area, buf),
            CurrentScreen::Exiting => self.render_exiting_popup(area, buf),
            CurrentScreen::Main => {}
        }
    }
}

impl App {
    fn render_title(&self, area: Rect, buf: &mut Buffer) {
        let [left, right] =
            Layout::horizontal([Constraint::Min(1), Constraint::Length(12)]).areas(area);

        Paragraph::new(" Json Editor ".bold().cyan()).render(left, buf);
        Paragraph::new(format!(" {} pairs ", self.pairs.len()).gray())
            .right_aligned()
            .render(right, buf);
    }

    fn render_pairs_table(&self, area: Rect, buf: &mut Buffer) {
        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Color::Gray)
            .padding(Padding::horizontal(1))
            .title(" Pairs ".cyan().bold());

        let header = Row::new(["KEY", "VALUE"]).bold().gray();
        let rows = self.pairs.iter().map(|(k, v)| {
            Row::new([
                Cell::from(k.as_str()).cyan(),
                Cell::from(v.as_str()).white(),
            ])
        });

        Table::new(
            rows,
            [Constraint::Percentage(50), Constraint::Percentage(50)],
        )
        .header(header)
        .block(block)
        .render(area, buf);
    }

    fn render_footer(&self, area: Rect, buf: &mut Buffer) {
        let (badge, hint) = match self.current_screen {
            CurrentScreen::Main => (
                " NORMAL ".black().on_blue().bold(),
                " <E> add pair | <Q> quit ",
            ),
            CurrentScreen::Editing => (
                " Editing ".black().on_green().bold(),
                " <Tab> switch | <Enter> next/save | <Esc> cancel ",
            ),
            CurrentScreen::Exiting => (
                " Exit ".black().on_red().bold(),
                " <Y> print&quit | <N> quit ",
            ),
        };

        Line::from(vec![badge, hint.gray()]).render(area, buf);
    }

    fn render_editing_popup(&self, area: Rect, buf: &mut Buffer) {
        let popup = centered_area(area, Percentage(60), Length(10));
        Clear.render(popup, buf);

        let outer = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Color::Cyan)
            .padding(Padding::horizontal(1))
            .title(" New Entry ".cyan().bold());

        let inner = outer.inner(popup);
        outer.render(popup, buf);

        let [key_area, val_area, tip_area] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .areas(inner);

        let is_key = matches!(self.current_editing, Some(CurrentEditing::Key));
        let key_text = if is_key {
            format!("{}_", self.key_input)
        } else {
            self.key_input.clone()
        };
        let val_text = if !is_key {
            format!("{}_", self.value_input)
        } else {
            self.value_input.clone()
        };

        Paragraph::new(key_text)
            .block(input_block(" Key ", is_key))
            .render(key_area, buf);

        Paragraph::new(val_text)
            .block(input_block(" Value ", !is_key))
            .render(val_area, buf);

        Paragraph::new(" Tab switch · Enter next/save · Esc cancel".gray()).render(tip_area, buf)
    }

    fn render_exiting_popup(&self, area: Rect, buf: &mut Buffer) {
        let popup = centered_area(area, Constraint::Percentage(50), Constraint::Length(7));
        Clear.render(popup, buf);

        let block = Block::bordered()
            .border_type(BorderType::Rounded)
            .border_style(Color::Red)
            .title(" Export JSON? ".red().bold());

        let text = vec![
            Line::from(""),
            Line::from(format!(
                "Print {} pairs as JSON before exiting?",
                self.pairs.len()
            ))
            .centered(),
            Line::from(""),
            Line::from(vec![
                " [Y] Yes, print ".green().bold(),
                "    ".into(),
                " [N] No, quit ".red().bold(),
            ])
            .centered(),
        ];

        Paragraph::new(text).block(block).render(popup, buf);
    }
}

fn input_block(title: &str, active: bool) -> Block<'_> {
    let color = if active { Color::Yellow } else { Color::Gray };
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(color)
        .title(title.fg(color).bold())
}

fn centered_area(area: Rect, width: Constraint, height: Constraint) -> Rect {
    let [area] = Layout::horizontal([width]).flex(Flex::Center).areas(area);
    let [area] = Layout::vertical([height]).flex(Flex::Center).areas(area);
    area
}
