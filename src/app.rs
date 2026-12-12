use std::io;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{buffer::Buffer,
              layout::Rect,
              style::Stylize,
              symbols::border,
              text::{Line, Text},
              widgets::{Block, Paragraph, Widget, List, ListState, StatefulWidget},
              DefaultTerminal, Frame, Terminal};
use ratatui::style::{Style, Styled, Color, Modifier};
use crate::fs::{DirEntry, DirEntryContentError};

#[derive(Default)]
pub struct App {
    entry: DirEntry,
    entry_content: Vec<DirEntry>,
    entry_error: Option<DirEntryContentError>,
    list_state: ListState,
    exit: bool,
}



impl App {
    pub fn run(&mut self, terminal: &mut DefaultTerminal, entry: DirEntry) -> io::Result<()>  {
        self.navigate_to(entry);
        self.list_state = ListState::default().with_selected(Some(0));
        while !self.exit {
            terminal.draw(|frame| self.draw_frame(frame))?;
            let key = event::read()?.as_key_press_event();
            self.handle_events(key)?;
        }
        Ok(())
    }

    pub fn draw_frame(&mut self, frame: &mut Frame) {
        let title = Line::from(" tui-files ".blue().bold().italic());
        let instructions = Line::from(
            vec![
                " [".cyan().italic(),
                " W, S".yellow().bold(),
                " - навигация".cyan(),
                " Q".yellow().bold(),
                " - выход".cyan(),
                " E".yellow().bold(),
                " - сортировка ".cyan(),
                "] ".cyan().italic(),
            ]);
        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::THICK)
            .border_style(Style::new().fg(Color::Blue));

        let list = List::new(self.entry_content.iter().map(|entry| {
            let is_directory = entry.path.is_dir();
            let string_path = entry.path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();

            if is_directory {
                string_path.blue()
            } else {
                string_path.green()
            }
        }))
            .highlight_style(Modifier::REVERSED)
            .highlight_symbol(" ВЫБРАННО >>> ".yellow().bold())
            .block(block);

        frame.render_stateful_widget(list, frame.area(), &mut self.list_state)
    }

    pub fn handle_events(&mut self, event: Option<KeyEvent>) -> io::Result<()> {
        match event {
            Some(key) => {
                match key.code {
                    KeyCode::Char('q') => {self.exit = true},
                    KeyCode::Char('w') | KeyCode::Up  => {
                        self.list_state.select_previous();
                    }
                    KeyCode::Char('s') | KeyCode::Down  => {
                             self.list_state.select_next();
                    },
                    KeyCode::Enter => {
                        let selected_index = self.list_state.selected().unwrap();
                        let selected_entry = self.entry_content.swap_remove(selected_index);

                        self.navigate_to(selected_entry);
                    }
                    _ => {}
                }
            }
            None => {}
        }
        Ok(())
    }

    fn navigate_to(&mut self, entry: DirEntry) {
        self.entry = entry;
        match self.entry.get_content() {
            Ok(mut entries) => {
                entries.sort_by(|a, b| a.path.cmp(&b.path));
                self.entry_content = entries;
                self.entry_error = None;
            }
            Err(err) => {
                self.entry_content.clear();
                self.entry_error = Some(err);
            }
        }
    }
}
