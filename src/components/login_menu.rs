use ratatui::{crossterm::event::{Event, KeyCode, KeyEventKind}, layout::{Constraint, Layout}, style::{Style, Stylize}, text::Line, widgets::{Block, Clear, Paragraph}};

use crate::{components::Component, tui::Action};

#[derive(Default)]
pub struct LoginMenu {
    pub password: String,
    pub masked_input: String,
}

impl LoginMenu {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Component for LoginMenu {
    fn draw(&mut self, frame: &mut ratatui::prelude::Frame, area: ratatui::prelude::Rect) -> anyhow::Result<()> {
            let popup_block = Line::from("Almacen - Login".white());
            
            let centered_area = area.centered(Constraint::Percentage(60), Constraint::Percentage(20));
            // clears out any background in the area before rendering the popup
            frame.render_widget(Clear, centered_area);

             
            let layout = Layout::vertical([
                Constraint::Length(1),
                Constraint::Length(3),
                Constraint::Length(1),
            ]);
            

            let [label, input_area, submit_area] = centered_area.layout(&layout);
            let input_label = Block::bordered().title("Password");
            let submit_label = "Press enter to login (Esc to quit)";
            let input = Paragraph::new(self.masked_input.as_str()).style(Style::default()).block(input_label);
            let submit_btn = Line::from({
                submit_label.white().bold()
            });

            frame.render_widget(popup_block, label);
            frame.render_widget(input, input_area);
            frame.render_widget(submit_btn, submit_area);

            Ok(())
    }

    fn handle_events(&mut self, event: ratatui::crossterm::event::Event) -> anyhow::Result<Option<Vec<Action>>> {
        let action = match event {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                match key_event.code {
                    KeyCode::Char(anychar) => {
                        self.password.push(anychar);
                        self.masked_input.push('*');
                        return Ok(None);
                    },
                    KeyCode::Backspace => {
                        self.password.pop();
                        self.masked_input.pop();
                        return Ok(None);
                    },
                    KeyCode::Enter => {
                        // run login request
                        return Ok(Some(vec![Action::Login(self.password.clone()), Action::GetVaults]));
                    },
                    KeyCode::Esc => {
                        return Ok(Some(vec![Action::Exit]));
                    }
                    _ => None,
                }
            },
            _ => None,
        };
        Ok(action)
    }
}