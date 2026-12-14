use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Layout},
    style::{Color, Modifier, Style},
    widgets::{List, ListState, Paragraph},
    Frame, Terminal,
};
use recova_security::{Error, Result};
use std::io::{self, stderr};
const ASCII:&str="RRRR   EEEEE   CCCC   OOO   V   V    A\nR   R  E      C      O   O  V   V   A A\nRRRR   EEEE   C      O   O  V   V  AAAAA\nR  R   E      C      O   O   V V   A   A\nR   R  EEEEE   CCCC   OOO     V    A   A";
struct Restore;
impl Drop for Restore {
    fn drop(&mut self) {
        let _ = disable_raw_mode();
        let _ = execute!(stderr(), LeaveAlternateScreen, crossterm::cursor::Show);
    }
}
fn draw(f: &mut Frame, items: &[&str], state: &mut ListState, color: bool) {
    let area = f.area();
    let large = area.height >= 22 && area.width >= 52;
    let [head, identity, body, keys] = Layout::vertical([
        Constraint::Length(if large { 6 } else { 1 }),
        Constraint::Length(if large { 3 } else { 1 }),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .areas(area);
    let accent = if color {
        Style::default().fg(Color::LightGreen)
    } else {
        Style::default()
    };
    f.render_widget(
        Paragraph::new(if large { ASCII } else { "RECOVA" }).style(accent),
        head,
    );
    f.render_widget(
        Paragraph::new(if large {
            "OFFLINE   |   Adeagbo Josiah\ngithub.com/intellidevelopers"
        } else {
            "OFFLINE"
        }),
        identity,
    );
    f.render_stateful_widget(
        List::new(items.iter().copied())
            .highlight_symbol("> ")
            .highlight_style(accent.add_modifier(Modifier::BOLD)),
        body,
        state,
    );
    f.render_widget(
        Paragraph::new("Up/Down  Select    Enter  Open    Esc  Exit"),
        keys,
    );
}
pub fn dashboard(items: &[&str]) -> Result<usize> {
    enable_raw_mode().map_err(|_| Error::Io)?;
    let _restore = Restore;
    execute!(stderr(), EnterAlternateScreen).map_err(|_| Error::Io)?;
    let mut term = Terminal::new(CrosstermBackend::new(io::stderr())).map_err(|_| Error::Io)?;
    let mut state = ListState::default().with_selected(Some(0));
    loop {
        term.draw(|f| draw(f, items, &mut state, console::colors_enabled_stderr()))
            .map_err(|_| Error::Io)?;
        if let Event::Key(k) = event::read().map_err(|_| Error::Io)? {
            if k.kind == KeyEventKind::Release {
                continue;
            }
            let i = state.selected().unwrap_or(0);
            match k.code {
                KeyCode::Esc | KeyCode::Char('q') => return Err(Error::Cancel),
                KeyCode::Enter => return Ok(i),
                KeyCode::Down | KeyCode::Char('j') => state.select(Some((i + 1) % items.len())),
                KeyCode::Up | KeyCode::Char('k') => {
                    state.select(Some((i + items.len() - 1) % items.len()))
                }
                _ => (),
            }
        }
    }
}
#[test]
fn narrow_screen() {
    let mut term = Terminal::new(ratatui::backend::TestBackend::new(30, 10)).unwrap();
    term.draw(|f| {
        draw(
            f,
            &["Validate phrase"],
            &mut ListState::default().with_selected(Some(0)),
            false,
        )
    })
    .unwrap();
    let row = term
        .backend()
        .buffer()
        .content
        .iter()
        .map(|x| x.symbol())
        .collect::<String>();
    assert!(row.contains("Validate phrase"));
    assert!(row.contains("OFFLINE"))
}
