use crate::generator;
use crate::metadata;
use crate::model::{
    BuildTool, ConfigFormat, GenerationMode, Language, Metadata, Packaging, ProjectConfig,
};
use crossterm::{
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Frame, Terminal,
};
use std::io;

const SPRING_GREEN: Color = Color::Rgb(109, 179, 63);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Focus {
    Form,
    Deps,
    Search,
}

const FIELD_COUNT: usize = 12;

struct TuiApp {
    meta: Metadata,
    cfg: ProjectConfig,
    focus: Focus,
    form_idx: usize,
    dep_idx: usize,
    dep_search: String,
    status: String,
    should_quit: bool,
    show_preview: bool,
}

impl TuiApp {
    fn new() -> Self {
        let meta = metadata::load_fast();
        let mut cfg = ProjectConfig::default();
        cfg.boot_version = meta.default_boot_version.clone();
        cfg.java_version = meta.default_java_version.clone();
        let status = format!(
            "Ready ({} deps from {}). Press Ctrl+G to generate, Ctrl+S to sync start.spring.io",
            meta.dependencies.len(),
            meta.source
        );
        Self {
            meta,
            cfg,
            focus: Focus::Form,
            form_idx: 0,
            dep_idx: 0,
            dep_search: String::new(),
            status,
            should_quit: false,
            show_preview: false,
        }
    }

    fn filtered_deps(&self) -> Vec<&crate::model::DependencyItem> {
        metadata::filter_dependencies(&self.meta.dependencies, &self.dep_search)
    }

    fn cycle_field(&mut self, dir: i32) {
        match self.form_idx {
            0 => {
                let idx = BuildTool::ALL
                    .iter()
                    .position(|x| *x == self.cfg.build_tool)
                    .unwrap_or(0);
                let next = (idx as i32 + dir).rem_euclid(BuildTool::ALL.len() as i32) as usize;
                self.cfg.build_tool = BuildTool::ALL[next];
            }
            1 => {
                let idx = Language::ALL
                    .iter()
                    .position(|x| *x == self.cfg.language)
                    .unwrap_or(0);
                let next = (idx as i32 + dir).rem_euclid(Language::ALL.len() as i32) as usize;
                self.cfg.language = Language::ALL[next];
            }
            2 => {
                if !self.meta.boot_versions.is_empty() {
                    let idx = self
                        .meta
                        .boot_versions
                        .iter()
                        .position(|v| *v == self.cfg.boot_version)
                        .unwrap_or(0);
                    let next = (idx as i32 + dir)
                        .rem_euclid(self.meta.boot_versions.len() as i32)
                        as usize;
                    self.cfg.boot_version = self.meta.boot_versions[next].clone();
                }
            }
            3 => {
                if !self.meta.java_versions.is_empty() {
                    let idx = self
                        .meta
                        .java_versions
                        .iter()
                        .position(|v| *v == self.cfg.java_version)
                        .unwrap_or(0);
                    let next = (idx as i32 + dir)
                        .rem_euclid(self.meta.java_versions.len() as i32)
                        as usize;
                    self.cfg.java_version = self.meta.java_versions[next].clone();
                }
            }
            4 => {
                let idx = Packaging::ALL
                    .iter()
                    .position(|x| *x == self.cfg.packaging)
                    .unwrap_or(0);
                let next = (idx as i32 + dir).rem_euclid(Packaging::ALL.len() as i32) as usize;
                self.cfg.packaging = Packaging::ALL[next];
            }
            5 => {
                let idx = ConfigFormat::ALL
                    .iter()
                    .position(|x| *x == self.cfg.config_format)
                    .unwrap_or(0);
                let next = (idx as i32 + dir).rem_euclid(ConfigFormat::ALL.len() as i32) as usize;
                self.cfg.config_format = ConfigFormat::ALL[next];
            }
            11 => {
                let idx = GenerationMode::ALL
                    .iter()
                    .position(|x| *x == self.cfg.mode)
                    .unwrap_or(0);
                let next =
                    (idx as i32 + dir).rem_euclid(GenerationMode::ALL.len() as i32) as usize;
                self.cfg.mode = GenerationMode::ALL[next];
            }
            _ => {}
        }
    }

    fn edit_text_char(&mut self, c: char) {
        match self.form_idx {
            6 => {
                self.cfg.group_id.push(c);
                self.cfg.recompute_package_name();
            }
            7 => {
                self.cfg.artifact_id.push(c);
                self.cfg.name = self.cfg.artifact_id.clone();
                self.cfg.recompute_package_name();
            }
            8 => self.cfg.name.push(c),
            9 => self.cfg.package_name.push(c),
            10 => {
                let mut s = self.cfg.output_dir.to_string_lossy().to_string();
                s.push(c);
                self.cfg.output_dir = s.into();
            }
            _ => {}
        }
    }

    fn backspace_text(&mut self) {
        match self.form_idx {
            6 => {
                self.cfg.group_id.pop();
                self.cfg.recompute_package_name();
            }
            7 => {
                self.cfg.artifact_id.pop();
                self.cfg.name = self.cfg.artifact_id.clone();
                self.cfg.recompute_package_name();
            }
            8 => {
                self.cfg.name.pop();
            }
            9 => {
                self.cfg.package_name.pop();
            }
            10 => {
                let mut s = self.cfg.output_dir.to_string_lossy().to_string();
                s.pop();
                self.cfg.output_dir = s.into();
            }
            _ => {}
        }
    }

    fn toggle_selected_dep(&mut self) {
        let id = {
            let list = self.filtered_deps();
            list.get(self.dep_idx).map(|d| d.id.clone())
        };
        if let Some(id) = id {
            if let Some(pos) = self.cfg.dependencies.iter().position(|x| x == &id) {
                self.cfg.dependencies.remove(pos);
            } else {
                self.cfg.dependencies.push(id);
            }
        }
    }

    fn do_generate(&mut self) {
        self.status = "Generating project...".to_string();
        match generator::generate_project(&self.cfg) {
            Ok(rep) => {
                self.status = format!(
                    "OK! Created {} ({} files) in {}ms via {}",
                    rep.target_dir.display(),
                    rep.file_count,
                    rep.elapsed_ms,
                    rep.used_mode
                );
            }
            Err(e) => {
                self.status = format!("Error: {e}");
            }
        }
    }

    fn do_sync(&mut self) {
        self.status = "Syncing metadata from start.spring.io...".to_string();
        match metadata::fetch_and_cache() {
            Ok(meta) => {
                self.status = format!(
                    "Synced {} deps & {} Boot versions from start.spring.io",
                    meta.dependencies.len(),
                    meta.boot_versions.len()
                );
                self.meta = meta;
                self.dep_idx = 0;
            }
            Err(e) => {
                self.status = format!("Sync failed (staying offline): {e}");
            }
        }
    }
}

pub fn run_tui() -> Result<(), String> {
    enable_raw_mode().map_err(|e| format!("Terminal raw mode error: {e}"))?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen).map_err(|e| format!("Terminal screen error: {e}"))?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend).map_err(|e| format!("Terminal init error: {e}"))?;

    let mut app = TuiApp::new();
    let res = event_loop(&mut terminal, &mut app);

    let _ = disable_raw_mode();
    let _ = execute!(terminal.backend_mut(), LeaveAlternateScreen);
    let _ = terminal.show_cursor();

    res
}

fn event_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut TuiApp,
) -> Result<(), String> {
    while !app.should_quit {
        terminal
            .draw(|f| draw_ui(f, app))
            .map_err(|e| format!("Draw error: {e}"))?;

        if let Event::Key(key) = event::read().map_err(|e| format!("Input error: {e}"))? {
            if key.kind != KeyEventKind::Press {
                continue;
            }

            if key.modifiers.contains(KeyModifiers::CONTROL) {
                match key.code {
                    KeyCode::Char('c') | KeyCode::Char('q') => {
                        app.should_quit = true;
                        continue;
                    }
                    KeyCode::Char('g') => {
                        app.do_generate();
                        continue;
                    }
                    KeyCode::Char('s') => {
                        app.do_sync();
                        continue;
                    }
                    KeyCode::Char('p') => {
                        app.show_preview = !app.show_preview;
                        continue;
                    }
                    _ => {}
                }
            }

            match key.code {
                KeyCode::Esc => {
                    if app.focus == Focus::Search {
                        app.focus = Focus::Deps;
                    } else if app.show_preview {
                        app.show_preview = false;
                    } else {
                        app.should_quit = true;
                    }
                }
                KeyCode::Tab => {
                    app.focus = match app.focus {
                        Focus::Form => Focus::Deps,
                        Focus::Deps => Focus::Search,
                        Focus::Search => Focus::Form,
                    };
                }
                KeyCode::BackTab => {
                    app.focus = match app.focus {
                        Focus::Form => Focus::Search,
                        Focus::Deps => Focus::Form,
                        Focus::Search => Focus::Deps,
                    };
                }
                _ => match app.focus {
                    Focus::Form => match key.code {
                        KeyCode::Up => {
                            app.form_idx = (app.form_idx + FIELD_COUNT - 1) % FIELD_COUNT;
                        }
                        KeyCode::Down => {
                            app.form_idx = (app.form_idx + 1) % FIELD_COUNT;
                        }
                        KeyCode::Left => app.cycle_field(-1),
                        KeyCode::Right => app.cycle_field(1),
                        KeyCode::Enter => {
                            if app.form_idx <= 5 || app.form_idx == 11 {
                                app.cycle_field(1);
                            } else {
                                app.do_generate();
                            }
                        }
                        KeyCode::Backspace => app.backspace_text(),
                        KeyCode::Char(c) => app.edit_text_char(c),
                        _ => {}
                    },
                    Focus::Deps => match key.code {
                        KeyCode::Up | KeyCode::Char('k') => {
                            let len = app.filtered_deps().len();
                            if len > 0 {
                                app.dep_idx = (app.dep_idx + len - 1) % len;
                            }
                        }
                        KeyCode::Down | KeyCode::Char('j') => {
                            let len = app.filtered_deps().len();
                            if len > 0 {
                                app.dep_idx = (app.dep_idx + 1) % len;
                            }
                        }
                        KeyCode::Char(' ') | KeyCode::Enter => app.toggle_selected_dep(),
                        KeyCode::Char('/') => app.focus = Focus::Search,
                        _ => {}
                    },
                    Focus::Search => match key.code {
                        KeyCode::Enter | KeyCode::Down => {
                            app.focus = Focus::Deps;
                        }
                        KeyCode::Backspace => {
                            app.dep_search.pop();
                            app.dep_idx = 0;
                        }
                        KeyCode::Char(c) => {
                            app.dep_search.push(c);
                            app.dep_idx = 0;
                        }
                        _ => {}
                    },
                },
            }
        }
    }
    Ok(())
}

fn draw_ui(f: &mut Frame, app: &TuiApp) {
    let root = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(12),
            Constraint::Length(3),
        ])
        .split(f.area());

    // Header
    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            " ruspring ",
            Style::default()
                .fg(Color::Black)
                .bg(SPRING_GREEN)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("  Spring Boot Initializr  |  "),
        Span::styled("Tab", Style::default().fg(SPRING_GREEN)),
        Span::raw(": Switch  "),
        Span::styled("Ctrl+G", Style::default().fg(SPRING_GREEN)),
        Span::raw(": Generate  "),
        Span::styled("Ctrl+P", Style::default().fg(SPRING_GREEN)),
        Span::raw(": Preview  "),
        Span::styled("Ctrl+S", Style::default().fg(SPRING_GREEN)),
        Span::raw(": Sync  "),
        Span::styled("Esc", Style::default().fg(SPRING_GREEN)),
        Span::raw(": Quit"),
    ]))
    .block(Block::default().borders(Borders::ALL));
    f.render_widget(header, root[0]);

    // Main split
    let body = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(48), Constraint::Percentage(52)])
        .split(root[1]);

    draw_form(f, app, body[0]);
    if app.show_preview {
        draw_preview(f, app, body[1]);
    } else {
        draw_deps(f, app, body[1]);
    }

    // Status bar
    let status = Paragraph::new(app.status.as_str())
        .style(Style::default().fg(Color::White))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" Selected deps ({}) ", app.cfg.dependencies.len())),
        );
    f.render_widget(status, root[2]);
}

fn draw_form(f: &mut Frame, app: &TuiApp, area: Rect) {
    let border_color = if app.focus == Focus::Form {
        SPRING_GREEN
    } else {
        Color::DarkGray
    };

    let rows: [(&str, String, bool); FIELD_COUNT] = [
        ("Build Tool", app.cfg.build_tool.label().to_string(), true),
        ("Language", app.cfg.language.label().to_string(), true),
        ("Spring Boot", app.cfg.boot_version.clone(), true),
        ("Java Version", app.cfg.java_version.clone(), true),
        ("Packaging", app.cfg.packaging.label().to_string(), true),
        ("Config", app.cfg.config_format.label().to_string(), true),
        ("Group ID", app.cfg.group_id.clone(), false),
        ("Artifact ID", app.cfg.artifact_id.clone(), false),
        ("Name", app.cfg.name.clone(), false),
        ("Package", app.cfg.package_name.clone(), false),
        ("Output Dir", app.cfg.output_dir.to_string_lossy().to_string(), false),
        ("Engine Mode", app.cfg.mode.label().to_string(), true),
    ];

    let items: Vec<ListItem> = rows
        .iter()
        .enumerate()
        .map(|(i, (label, val, is_cycle))| {
            let selected = i == app.form_idx && app.focus == Focus::Form;
            let value_display = if *is_cycle {
                format!("< {val} >")
            } else if selected {
                format!("{val}_")
            } else {
                val.clone()
            };
            let style = if selected {
                Style::default()
                    .fg(Color::Black)
                    .bg(SPRING_GREEN)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };
            ListItem::new(Line::from(vec![
                Span::styled(format!("{:<14}", label), Style::default().fg(Color::Gray)),
                Span::styled(value_display, style),
            ]))
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(border_color))
            .title(" Project Configuration (←/→ cycle, type to edit) "),
    );
    f.render_widget(list, area);
}

fn draw_deps(f: &mut Frame, app: &TuiApp, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(6)])
        .split(area);

    let search_border = if app.focus == Focus::Search {
        SPRING_GREEN
    } else {
        Color::DarkGray
    };
    let search_text = if app.focus == Focus::Search {
        format!("{}_", app.dep_search)
    } else if app.dep_search.is_empty() {
        "Press / or Tab to search dependencies...".to_string()
    } else {
        app.dep_search.clone()
    };
    let search = Paragraph::new(search_text).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(search_border))
            .title(" Search Dependencies "),
    );
    f.render_widget(search, chunks[0]);

    let deps_border = if app.focus == Focus::Deps {
        SPRING_GREEN
    } else {
        Color::DarkGray
    };
    let filtered = app.filtered_deps();
    let items: Vec<ListItem> = filtered
        .iter()
        .map(|d| {
            let checked = app.cfg.dependencies.iter().any(|x| x == &d.id);
            let mark = if checked { "[x]" } else { "[ ]" };
            let mark_style = if checked {
                Style::default()
                    .fg(SPRING_GREEN)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::DarkGray)
            };
            ListItem::new(Line::from(vec![
                Span::styled(format!("{mark} "), mark_style),
                Span::styled(d.name.clone(), Style::default().add_modifier(Modifier::BOLD)),
                Span::styled(format!(" ({}) ", d.id), Style::default().fg(Color::Gray)),
                Span::styled(format!("[{}]", d.group), Style::default().fg(Color::Cyan)),
            ]))
        })
        .collect();

    let mut state = ListState::default();
    if !filtered.is_empty() {
        state.select(Some(app.dep_idx.min(filtered.len() - 1)));
    }

    let list = List::new(items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(deps_border))
                .title(format!(
                    " Dependencies ({}) — Space/Enter to toggle ",
                    filtered.len()
                )),
        )
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        );
    f.render_stateful_widget(list, chunks[1], &mut state);
}

fn draw_preview(f: &mut Frame, app: &TuiApp, area: Rect) {
    let files = generator::render_offline_files(&app.cfg);
    let mut text = format!("Target: {}\n\nFiles:\n", app.cfg.target_dir().display());
    for file in &files {
        text.push_str(&format!("  • {}\n", file.path));
    }
    if let Some(first) = files.first() {
        text.push_str(&format!("\n--- {} ---\n{}", first.path, first.content));
    }
    let preview = Paragraph::new(text)
        .wrap(Wrap { trim: false })
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(SPRING_GREEN))
                .title(" Live Project Preview (Ctrl+P to close) "),
        );
    f.render_widget(preview, area);
}
