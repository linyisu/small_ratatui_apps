use crate::app::App;

mod app;
mod ui;

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;

    let mut app = App::new();
    let print = ratatui::run(|terminal| app.run(terminal))?;
    if print {
        app.print_json()?;
    }

    Ok(())
}
