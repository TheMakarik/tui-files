use std::io;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{buffer::Buffer,
              layout::Rect,
              style::Stylize,
              symbols::border,
              text::{Line, Text},
              widgets::{Block, Paragraph, Widget},
              DefaultTerminal, Frame, Terminal};
use ratatui::style::{Style, Styled, Color};


#[derive(Debug, Default)]
pub struct App {
    counter: u8,
    exit: bool,
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer)
    {
        let title = Line::from(" tui-files ".green().bold());
        let instructions = Line::from(vec![
            " Decrement ".into(),
            "<Left>".green().bold(),
            " Increment ".into(),
            "<Right>".green().bold(),
            " Quit ".into(),
            "<Q> ".green().bold(),
        ]);
        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::THICK)
            .border_style(Style::new().fg(Color::Blue));



        let counter_text = Text::from(vec![Line::from(vec![
            "Value: ".into(),
            self.counter.to_string().yellow(),
        ])]);

        Paragraph::new(counter_text)
            .centered()
            .block(block)
            .render(area, buf);
    }
}

impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()>  {
        while !self.exit {
            terminal.draw(|frame| self.draw_frame(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    pub fn draw_frame(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    pub fn handle_events(&mut self) -> io::Result<()> {
        Ok(())
    }

}

