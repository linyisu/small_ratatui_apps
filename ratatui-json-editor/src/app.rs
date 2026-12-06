use std::collections::HashMap;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::DefaultTerminal;

pub enum CurrentScreen {
    Main,
    Editing,
    Exiting,
}

pub enum CurrentEditing {
    Key,
    Value,
}

pub struct App {
    pub key_input: String,
    pub value_input: String,
    pub pairs: HashMap<String, String>,
    pub current_screen: CurrentScreen,
    pub current_editing: Option<CurrentEditing>,
}

impl App {
    pub fn new() -> Self {
        Self {
            key_input: String::new(),
            value_input: String::new(),
            pairs: HashMap::new(),
            current_screen: CurrentScreen::Main,
            current_editing: None,
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> color_eyre::Result<bool> {
        loop {
            terminal.draw(|frame| frame.render_widget(&*self, frame.area()))?;

            if let Event::Key(key) = event::read()? {
                if key.kind == KeyEventKind::Press {
                    match self.current_screen {
                        CurrentScreen::Main => match key.code {
                            KeyCode::Char('e') => {
                                self.current_screen = CurrentScreen::Editing;
                                self.toggle_editing();
                            }
                            KeyCode::Char('q') => {
                                self.current_screen = CurrentScreen::Exiting;
                            }
                            _ => {}
                        },
                        CurrentScreen::Editing => match key.code {
                            KeyCode::Enter => {
                                if let Some(ref current_editing) = self.current_editing {
                                    match current_editing {
                                        CurrentEditing::Key => {
                                            self.current_editing = Some(CurrentEditing::Value)
                                        }
                                        CurrentEditing::Value => {
                                            self.save_pair();
                                            self.current_screen = CurrentScreen::Main;
                                        }
                                    }
                                }
                            }
                            KeyCode::Tab => {
                                if let Some(ref current_editing) = self.current_editing {
                                    match current_editing {
                                        CurrentEditing::Key => {
                                            self.current_editing = Some(CurrentEditing::Value)
                                        }
                                        CurrentEditing::Value => {
                                            self.current_editing = Some(CurrentEditing::Key)
                                        }
                                    }
                                }
                            }
                            KeyCode::Esc => {
                                self.current_editing = None;
                                self.current_screen = CurrentScreen::Main;
                            }
                            KeyCode::Backspace => {
                                if let Some(ref current_editing) = self.current_editing {
                                    match current_editing {
                                        CurrentEditing::Key => &mut self.key_input,
                                        CurrentEditing::Value => &mut self.value_input,
                                    }
                                    .pop();
                                }
                            }
                            KeyCode::Char(c) => {
                                if let Some(ref current_editing) = self.current_editing {
                                    match current_editing {
                                        CurrentEditing::Key => &mut self.key_input,
                                        CurrentEditing::Value => &mut self.value_input,
                                    }
                                    .push(c);
                                }
                            }
                            _ => {}
                        },
                        CurrentScreen::Exiting => match key.code {
                            KeyCode::Char('y') => return Ok(true),
                            KeyCode::Char('n') | KeyCode::Char('q') => return Ok(false),
                            _ => {}
                        },
                    }
                }
            }
        }
    }

    pub fn save_pair(&mut self) {
        self.pairs
            .insert(self.key_input.clone(), self.value_input.clone());

        self.key_input = String::new();
        self.value_input = String::new();
        self.current_editing = None;
    }

    pub fn toggle_editing(&mut self) {
        if let Some(edit_mode) = &self.current_editing {
            match edit_mode {
                CurrentEditing::Key => self.current_editing = Some(CurrentEditing::Value),
                CurrentEditing::Value => self.current_editing = Some(CurrentEditing::Key),
            }
        } else {
            self.current_editing = Some(CurrentEditing::Key)
        }
    }

    pub fn print_json(&self) -> serde_json::Result<()> {
        let output = serde_json::to_string(&self.pairs)?;
        println!("{}", output);

        Ok(())
    }
}
