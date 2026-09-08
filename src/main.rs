#![allow(unused)]
use std::fmt::Alignment;

use ratatui::{
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    text::Line,
    widgets::{Block, List, ListItem, ListState, Padding},
};
use routes::deputados::*;
use routes::eventos::*;
use routes::orgaos::*;
use routes::partidos::*;
use routes::proposicoes::*;
use tui::app::App;
mod routes;
mod tui;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{DefaultTerminal, Frame};

fn show_tui(app: &mut App) -> color_eyre::Result<()> {
    color_eyre::install()?;
    ratatui::run(|t| render_terminal(t, app))?;
    Ok(())
}

fn render_terminal(terminal: &mut DefaultTerminal, app: &mut App) -> std::io::Result<()> {
    loop {
        terminal.draw(|f| render_props(f, app))?;
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Press {
                match key.code {
                    KeyCode::Char('q') => return Ok(()),
                    KeyCode::Char('c') if key.modifiers.contains(event::KeyModifiers::CONTROL) => {
                        return Ok(()); // Quit on Ctrl+C
                    }
                    KeyCode::Char('k') => app.previous(),
                    KeyCode::Char('j') => app.next(),
                    _ => {}
                }
            }
        }
    }
}

fn render_props(frame: &mut Frame, app: &mut App) {
    let [left_area, right_area] =
        Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)])
            .areas(frame.area());

    let left_block = Block::bordered()
        .title_top("Proposições")
        .padding(Padding::horizontal(2));

    let right_block = Block::bordered().title_top("Dados da proposição");

    let items: Vec<ListItem> = app
        .props
        .iter()
        .map(|i| ListItem::new(i.as_str()))
        .collect();

    let list = List::new(items).block(left_block).highlight_style(
        Style::default()
            .bg(Color::Blue)
            .add_modifier(Modifier::BOLD),
    );

    frame.render_stateful_widget(list, left_area, &mut app.listState);
    frame.render_widget(right_block, right_area);
}

#[tokio::main]
async fn main() {
    // let despesasbydep = get_despesas_by_deputado(204379).await.unwrap();

    // }
    // for desp in &despesasbydep.dados {
    //     println!("{}\n", desp);
    // }
    let app: &mut App = &mut App::new();
    _ = show_tui(app);
}
