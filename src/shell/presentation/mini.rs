use crate::playback::domain::repeat::Repeat;
use crate::playback::domain::spectrum::Spectrum;
use crate::playback::infrastructure::artwork::Cover;
use crate::settings::infrastructure::config::{Faceplate, VisualizerConfig};
use crate::settings::presentation::theme::Theme;
use crate::shell::presentation::widgets::{centered, format_time, paint_art, panel};
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Borders, Paragraph};
use std::time::Duration;

pub const MAX_WIDTH: u16 = 64;
const MAX_BOXED_HEIGHT: u16 = 8;
const VOLUME_CELLS: usize = 8;

pub struct CommandLine {
    pub input: String,
    pub hints: Vec<String>,
    pub selected: Option<usize>,
}

pub struct MiniView<'a> {
    pub icon: &'static str,
    pub playing: bool,
    pub cover: Option<&'a Cover>,
    pub title: String,
    pub artist: String,
    pub position: Duration,
    pub total: Option<Duration>,
    pub live: bool,
    pub volume: f32,
    pub muted: bool,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub eq: Option<String>,
    pub sleep_minutes: Option<u64>,
    pub message: Option<(String, bool)>,
    pub command: Option<CommandLine>,
    pub tick: u64,
    pub spectrum: &'a Spectrum,
    pub viz: &'a VisualizerConfig,
}

pub fn marquee(text: &str, width: usize, tick: u64) -> String {
    let chars: Vec<char> = text.chars().collect();
    if width == 0 {
        return String::new();
    }
    if chars.len() <= width {
        return text.to_string();
    }
    let mut cycle = chars;
    cycle.extend("   ".chars());
    let start = (tick as usize) % cycle.len();
    (0..width)
        .map(|offset| cycle[(start + offset) % cycle.len()])
        .collect()
}

fn headline(view: &MiniView) -> String {
    if view.artist.is_empty() {
        view.title.clone()
    } else if view.title.is_empty() {
        view.artist.clone()
    } else {
        format!("{} - {}", view.artist, view.title)
    }
}

fn clock_text(view: &MiniView) -> (String, String) {
    let elapsed = if view.live {
        "LIVE".to_string()
    } else {
        format_time(view.position)
    };
    let total = match view.total {
        Some(total) if !total.is_zero() => format_time(total),
        _ => "--:--".to_string(),
    };
    (elapsed, total)
}

fn ratio(view: &MiniView) -> f64 {
    match view.total {
        Some(total) if !total.is_zero() => {
            (view.position.as_secs_f64() / total.as_secs_f64()).clamp(0.0, 1.0)
        }
        _ => 0.0,
    }
}

fn bar_spans(width: usize, ratio: f64, theme: &Theme) -> Vec<Span<'static>> {
    if width == 0 {
        return Vec::new();
    }
    let knob = ((ratio * (width.saturating_sub(1)) as f64).round() as usize).min(width - 1);
    vec![
        Span::styled("━".repeat(knob), Style::default().fg(theme.accent)),
        Span::styled(
            "●",
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            "─".repeat(width - knob - 1),
            Style::default().fg(theme.border),
        ),
    ]
}

fn progress_row(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme) -> Rect {
    let (elapsed, total) = clock_text(view);
    let left = elapsed.chars().count() as u16 + 1;
    let right = total.chars().count() as u16 + 1;
    let [left_area, bar, right_area] = Layout::horizontal([
        Constraint::Length(left.min(area.width)),
        Constraint::Min(0),
        Constraint::Length(right.min(area.width.saturating_sub(left))),
    ])
    .areas(area);
    frame.render_widget(
        Paragraph::new(Span::styled(
            elapsed,
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )),
        left_area,
    );
    frame.render_widget(
        Paragraph::new(Line::from(bar_spans(
            bar.width as usize,
            ratio(view),
            theme,
        ))),
        bar,
    );
    frame.render_widget(
        Paragraph::new(Span::styled(
            format!(" {total}"),
            Style::default().fg(theme.dim),
        ))
        .alignment(Alignment::Right),
        right_area,
    );
    bar
}

fn repeat_glyph(repeat: Repeat) -> Option<&'static str> {
    match repeat {
        Repeat::Off => None,
        Repeat::All => Some("↻"),
        Repeat::One => Some("↻1"),
    }
}

fn status_row(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme) {
    if let Some((message, is_error)) = &view.message {
        let color = if *is_error {
            theme.error
        } else {
            theme.secondary
        };
        frame.render_widget(
            Paragraph::new(Span::styled(message.clone(), Style::default().fg(color))),
            area,
        );
        return;
    }
    let level = if view.muted { 0.0 } else { view.volume };
    let filled = ((level * VOLUME_CELLS as f32).round() as usize).min(VOLUME_CELLS);
    let mut spans = vec![
        Span::styled("VOL ", Style::default().fg(theme.dim)),
        Span::styled("▮".repeat(filled), Style::default().fg(theme.secondary)),
        Span::styled(
            "▯".repeat(VOLUME_CELLS - filled),
            Style::default().fg(theme.border),
        ),
    ];
    if view.muted {
        spans.push(Span::styled(" MUTE", Style::default().fg(theme.error)));
    }
    let mut tags: Vec<String> = Vec::new();
    if view.shuffle {
        tags.push("⇄".to_string());
    }
    if let Some(glyph) = repeat_glyph(view.repeat) {
        tags.push(glyph.to_string());
    }
    if let Some(eq) = &view.eq {
        tags.push(format!("EQ {}", eq.to_uppercase()));
    }
    if let Some(minutes) = view.sleep_minutes {
        tags.push(format!("SLEEP {minutes}"));
    }
    if !tags.is_empty() {
        spans.push(Span::styled(
            format!("  {}", tags.join("  ")),
            Style::default().fg(theme.accent),
        ));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

fn visualizer_row(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    crate::shell::presentation::terminal::render_visualizer(
        frame,
        area,
        view.spectrum,
        view.viz,
        theme,
    );
}

fn title_row(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme) {
    title_text_row(frame, area, view, theme, headline(view));
}

fn title_text_row(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme, line: String) {
    let text_width = (area.width as usize).saturating_sub(2);
    let text = marquee(&line, text_width, view.tick);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(format!("{} ", view.icon), Style::default().fg(theme.accent)),
            Span::styled(
                text,
                Style::default().fg(theme.text).add_modifier(Modifier::BOLD),
            ),
        ])),
        area,
    );
}

fn rows(area: Rect, count: u16) -> Vec<Rect> {
    Layout::vertical(vec![Constraint::Length(1); count as usize])
        .split(area)
        .to_vec()
}

fn lcd(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme) -> Rect {
    let width = area.width.min(MAX_WIDTH);
    let boxed = area.height >= 6 && width >= 24;
    let height = if boxed {
        area.height.min(MAX_BOXED_HEIGHT)
    } else {
        area.height.min(4)
    };
    let rect = centered(area, width, height);
    let inner = if boxed {
        let block = panel(theme, "CRAB".to_string());
        let inner = block.inner(rect);
        frame.render_widget(block, rect);
        inner
    } else {
        rect
    };
    match inner.height {
        0 => Rect::default(),
        1 => {
            title_row(frame, inner, view, theme);
            Rect::default()
        }
        2 => {
            let r = rows(inner, 2);
            title_row(frame, r[0], view, theme);
            progress_row(frame, r[1], view, theme)
        }
        3 => {
            let r = rows(inner, 3);
            title_row(frame, r[0], view, theme);
            let bar = progress_row(frame, r[1], view, theme);
            status_row(frame, r[2], view, theme);
            bar
        }
        n => {
            let [title, progress, viz, status] = Layout::vertical([
                Constraint::Length(1),
                Constraint::Length(1),
                Constraint::Length(n - 3),
                Constraint::Length(1),
            ])
            .areas(inner);
            title_row(frame, title, view, theme);
            let bar = progress_row(frame, progress, view, theme);
            visualizer_row(frame, viz, view, theme);
            status_row(frame, status, view, theme);
            bar
        }
    }
}

fn classic(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme) -> Rect {
    let height = area.height.min(4);
    let rect = centered(area, area.width.min(MAX_WIDTH), height);
    match rect.height {
        0 => Rect::default(),
        1 => {
            title_row(frame, rect, view, theme);
            Rect::default()
        }
        2 => {
            let r = rows(rect, 2);
            title_row(frame, r[0], view, theme);
            progress_row(frame, r[1], view, theme)
        }
        3 => {
            let r = rows(rect, 3);
            title_text_row(frame, r[0], view, theme, view.title.clone());
            artist_row(frame, r[1], view, theme);
            progress_row(frame, r[2], view, theme)
        }
        _ => {
            let r = rows(rect, 4);
            title_text_row(frame, r[0], view, theme, view.title.clone());
            artist_row(frame, r[1], view, theme);
            let bar = progress_row(frame, r[2], view, theme);
            status_row(frame, r[3], view, theme);
            bar
        }
    }
}

fn artist_row(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme) {
    let text = marquee(
        &view.artist,
        (area.width as usize).saturating_sub(2),
        view.tick,
    );
    frame.render_widget(
        Paragraph::new(Span::styled(
            format!("  {text}"),
            Style::default().fg(theme.dim),
        )),
        area,
    );
}

fn tag_text(view: &MiniView) -> String {
    let mut parts: Vec<String> = Vec::new();
    if view.muted {
        parts.push("MUTE".to_string());
    } else {
        parts.push(format!("vol {:.0}%", view.volume * 100.0));
    }
    if view.shuffle {
        parts.push("⇄".to_string());
    }
    if let Some(glyph) = repeat_glyph(view.repeat) {
        parts.push(glyph.to_string());
    }
    parts.join("  ")
}

fn message_row(frame: &mut Frame, area: Rect, message: &(String, bool), theme: &Theme) {
    let color = if message.1 {
        theme.error
    } else {
        theme.secondary
    };
    frame.render_widget(
        Paragraph::new(Span::styled(message.0.clone(), Style::default().fg(color))),
        area,
    );
}

fn info_row(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme) {
    if let Some(message) = &view.message {
        message_row(frame, area, message, theme);
        return;
    }
    let tags = tag_text(view);
    let [left, right] = Layout::horizontal([
        Constraint::Min(0),
        Constraint::Length((tags.chars().count() as u16 + 1).min(area.width)),
    ])
    .areas(area);
    artist_row(frame, left, view, theme);
    frame.render_widget(
        Paragraph::new(Span::styled(tags, Style::default().fg(theme.accent)))
            .alignment(Alignment::Right),
        right,
    );
}

fn header_row(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme, line: String) {
    let (elapsed, total) = clock_text(view);
    let time = format!("{elapsed} / {total}");
    let [left, right] = Layout::horizontal([
        Constraint::Min(0),
        Constraint::Length((time.chars().count() as u16 + 1).min(area.width)),
    ])
    .areas(area);
    title_text_row(frame, left, view, theme, line);
    frame.render_widget(
        Paragraph::new(Span::styled(time, Style::default().fg(theme.dim)))
            .alignment(Alignment::Right),
        right,
    );
}

fn bar_row(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme) -> Rect {
    frame.render_widget(
        Paragraph::new(Line::from(bar_spans(
            area.width as usize,
            ratio(view),
            theme,
        ))),
        area,
    );
    area
}

fn slim(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme) -> Rect {
    let rect = centered(area, area.width.min(MAX_WIDTH), area.height.min(3));
    match rect.height {
        0 => Rect::default(),
        1 => {
            header_row(frame, rect, view, theme, headline(view));
            Rect::default()
        }
        2 => {
            let r = rows(rect, 2);
            header_row(frame, r[0], view, theme, headline(view));
            bar_row(frame, r[1], view, theme)
        }
        _ => {
            let r = rows(rect, 3);
            header_row(frame, r[0], view, theme, view.title.clone());
            info_row(frame, r[1], view, theme);
            bar_row(frame, r[2], view, theme)
        }
    }
}

fn stage(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme) -> Rect {
    let rect = centered(area, area.width.min(MAX_WIDTH), area.height.min(8));
    match rect.height {
        0 => Rect::default(),
        1 => {
            title_row(frame, rect, view, theme);
            Rect::default()
        }
        2 => {
            let r = rows(rect, 2);
            title_row(frame, r[0], view, theme);
            progress_row(frame, r[1], view, theme)
        }
        n => {
            let [viz, title, progress] = Layout::vertical([
                Constraint::Length(n - 2),
                Constraint::Length(1),
                Constraint::Length(1),
            ])
            .areas(rect);
            visualizer_row(frame, viz, view, theme);
            if let Some(message) = &view.message {
                message_row(frame, title, message, theme);
            } else {
                let tags = tag_text(view);
                let [left, right] = Layout::horizontal([
                    Constraint::Min(0),
                    Constraint::Length((tags.chars().count() as u16 + 1).min(title.width)),
                ])
                .areas(title);
                title_row(frame, left, view, theme);
                frame.render_widget(
                    Paragraph::new(Span::styled(tags, Style::default().fg(theme.accent)))
                        .alignment(Alignment::Right),
                    right,
                );
            }
            progress_row(frame, progress, view, theme)
        }
    }
}

const DIGIT_GLYPHS: [[&str; 3]; 10] = [
    ["┏━┓", "┃ ┃", "┗━┛"],
    [" ╻ ", " ┃ ", " ╹ "],
    ["╺━┓", "┏━┛", "┗━╸"],
    ["╺━┓", " ━┫", "╺━┛"],
    ["╻ ╻", "┗━┫", "  ╹"],
    ["┏━╸", "┗━┓", "╺━┛"],
    ["┏━╸", "┣━┓", "┗━┛"],
    ["╺━┓", "  ┃", "  ╹"],
    ["┏━┓", "┣━┫", "┗━┛"],
    ["┏━┓", "┗━┫", "╺━┛"],
];

pub fn big_time(text: &str) -> [String; 3] {
    let mut out = [String::new(), String::new(), String::new()];
    for c in text.chars() {
        let glyph: [&str; 3] = match c.to_digit(10) {
            Some(d) => DIGIT_GLYPHS[d as usize],
            None if c == ':' => ["▪", " ", "▪"],
            None => ["   ", "   ", "   "],
        };
        for (line, part) in out.iter_mut().zip(glyph) {
            line.push_str(part);
            line.push(' ');
        }
    }
    out
}

fn digits(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme) -> Rect {
    if area.width < 36 || area.height < 3 {
        return slim(frame, area, view, theme);
    }
    let rect = centered(area, area.width.min(MAX_WIDTH), area.height.min(4));
    let [top, bottom] =
        Layout::vertical([Constraint::Length(3), Constraint::Length(rect.height - 3)]).areas(rect);
    let clock = big_time(&format_time(view.position));
    let clock_width = clock[0].chars().count() as u16;
    let [clock_area, info] =
        Layout::horizontal([Constraint::Length(clock_width + 1), Constraint::Min(0)]).areas(top);
    let lines: Vec<Line> = clock
        .iter()
        .map(|line| {
            Line::styled(
                line.clone(),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            )
        })
        .collect();
    frame.render_widget(Paragraph::new(lines), clock_area);
    let r = rows(info, 3);
    title_text_row(frame, r[0], view, theme, view.title.clone());
    artist_row(frame, r[1], view, theme);
    let (_, total) = clock_text(view);
    let [bar, total_area] = Layout::horizontal([
        Constraint::Min(0),
        Constraint::Length((total.chars().count() as u16 + 1).min(r[2].width)),
    ])
    .areas(r[2]);
    frame.render_widget(
        Paragraph::new(Span::styled(
            format!(" {total}"),
            Style::default().fg(theme.dim),
        ))
        .alignment(Alignment::Right),
        total_area,
    );
    let bar = bar_row(frame, bar, view, theme);
    if bottom.height > 0 {
        status_row(frame, bottom, view, theme);
    }
    bar
}

fn command_row(frame: &mut Frame, area: Rect, command: &CommandLine, theme: &Theme) {
    let mut spans = vec![
        Span::styled(
            ":",
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(command.input.clone(), Style::default().fg(theme.text)),
        Span::styled("▏", Style::default().fg(theme.accent)),
    ];
    let used = command.input.chars().count() + 2;
    let mut room = (area.width as usize).saturating_sub(used + 2);
    for (index, hint) in command.hints.iter().enumerate() {
        let width = hint.chars().count() + 2;
        if width > room {
            spans.push(Span::styled("…", Style::default().fg(theme.dim)));
            break;
        }
        room -= width;
        let style = if Some(index) == command.selected {
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(theme.dim)
        };
        spans.push(Span::styled(
            format!("{}{hint}", if index == 0 { "   " } else { "  " }),
            style,
        ));
    }
    frame.render_widget(Paragraph::new(Line::from(spans)), area);
}

const REELS: [&str; 4] = ["◐", "◓", "◑", "◒"];

fn reel_row(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme) {
    if area.width < 12 || area.height == 0 {
        return;
    }
    let step = if view.playing { view.tick as usize } else { 0 };
    let left = REELS[step % 4];
    let right = REELS[(4 - step % 4) % 4];
    let span = (area.width as usize).saturating_sub(10).min(40);
    let spans = vec![
        Span::styled(
            format!("({left})"),
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!(" {} ", "═".repeat(span)),
            Style::default().fg(theme.border),
        ),
        Span::styled(
            format!("({right})"),
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        ),
    ];
    frame.render_widget(
        Paragraph::new(Line::from(spans)).alignment(Alignment::Center),
        area,
    );
}

fn cassette(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme) -> Rect {
    let width = area.width.min(MAX_WIDTH);
    if area.height < 6 || width < 24 {
        return lcd(frame, area, view, theme);
    }
    let rect = centered(area, width, area.height.min(7));
    let block = panel(theme, "TAPE".to_string());
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    let [title, reels, progress, status] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(1),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(inner);
    title_row(frame, title, view, theme);
    let reel_line = Rect::new(reels.x, reels.y + reels.height / 2, reels.width, 1);
    reel_row(frame, reel_line, view, theme);
    let bar = progress_row(frame, progress, view, theme);
    status_row(frame, status, view, theme);
    bar
}

fn cover(frame: &mut Frame, area: Rect, view: &MiniView, theme: &Theme) -> Rect {
    if area.height < 4 || area.width < 30 {
        return slim(frame, area, view, theme);
    }
    let height = area.height.min(6);
    let art_width = (height * 2).min(area.width / 3);
    let rect = centered(area, area.width.min(MAX_WIDTH), height);
    let [art, info] =
        Layout::horizontal([Constraint::Length(art_width), Constraint::Min(0)]).areas(rect);
    match view.cover {
        Some(cover) => {
            let cells = cover.cells(art.width, art.height);
            paint_art(frame.buffer_mut(), &cells, art, theme, 1.0);
        }
        None => {
            let block = Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(theme.border));
            let inner = block.inner(art);
            frame.render_widget(block, art);
            frame.render_widget(
                Paragraph::new("♪")
                    .alignment(Alignment::Center)
                    .style(Style::default().fg(theme.dim)),
                Rect::new(inner.x, inner.y + inner.height / 2, inner.width, 1),
            );
        }
    }
    let info = Rect::new(
        info.x + 1,
        info.y,
        info.width.saturating_sub(1),
        info.height,
    );
    let lines = info.height.min(4);
    let r = rows(Rect::new(info.x, info.y, info.width, lines), lines);
    title_text_row(frame, r[0], view, theme, view.title.clone());
    artist_row(frame, r[1], view, theme);
    let bar = progress_row(frame, r[2], view, theme);
    if lines >= 4 {
        status_row(frame, r[3], view, theme);
    }
    bar
}

pub fn draw_faceplate(
    frame: &mut Frame,
    area: Rect,
    plate: Faceplate,
    view: &MiniView,
    theme: &Theme,
) -> Rect {
    if area.width == 0 || area.height == 0 {
        return Rect::default();
    }
    let (plate_area, command_area) = match &view.command {
        Some(_) if area.height >= 2 => {
            let [top, bottom] =
                Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(area);
            (top, Some(bottom))
        }
        Some(_) => (Rect::new(area.x, area.y, area.width, 0), Some(area)),
        None => (area, None),
    };
    let bar = if plate_area.height == 0 {
        Rect::default()
    } else {
        match plate {
            Faceplate::Lcd => lcd(frame, plate_area, view, theme),
            Faceplate::Classic => classic(frame, plate_area, view, theme),
            Faceplate::Slim => slim(frame, plate_area, view, theme),
            Faceplate::Stage => stage(frame, plate_area, view, theme),
            Faceplate::Digits => digits(frame, plate_area, view, theme),
            Faceplate::Cassette => cassette(frame, plate_area, view, theme),
            Faceplate::Cover => cover(frame, plate_area, view, theme),
        }
    };
    if let (Some(command), Some(command_area)) = (&view.command, command_area) {
        command_row(frame, command_area, command, theme);
    }
    bar
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::presentation::theme::builtin_themes;
    use ratatui::{Terminal, backend::TestBackend};

    fn render(plate: Faceplate, width: u16, height: u16, view: &MiniView) -> (String, Rect) {
        let theme = &builtin_themes()[0];
        let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
        let mut bar = Rect::default();
        terminal
            .draw(|frame| bar = draw_faceplate(frame, frame.area(), plate, view, theme))
            .unwrap();
        let buffer = terminal.backend().buffer().clone();
        let mut out = String::new();
        for y in 0..buffer.area.height {
            for x in 0..buffer.area.width {
                out.push_str(buffer[(x, y)].symbol());
            }
            out.push('\n');
        }
        (out, bar)
    }

    fn view<'a>(spectrum: &'a Spectrum, viz: &'a VisualizerConfig) -> MiniView<'a> {
        MiniView {
            icon: "▶",
            playing: true,
            cover: None,
            title: "Track Title".into(),
            artist: "Artist Name".into(),
            position: Duration::from_secs(161),
            total: Some(Duration::from_secs(252)),
            live: false,
            volume: 0.6,
            muted: false,
            shuffle: true,
            repeat: Repeat::All,
            eq: Some("rock".into()),
            sleep_minutes: Some(30),
            message: None,
            command: None,
            tick: 0,
            spectrum,
            viz,
        }
    }

    #[test]
    fn marquee_scrolls_long_text_and_keeps_short_text_still() {
        assert_eq!(marquee("abc", 5, 7), "abc");
        assert_eq!(marquee("abcdef", 4, 0), "abcd");
        assert_eq!(marquee("abcdef", 4, 2), "cdef");
        assert_eq!(marquee("abcdef", 4, 4), "ef  ");
        assert_eq!(marquee("abcdef", 4, 9), marquee("abcdef", 4, 0));
        assert_eq!(marquee("abcdef", 0, 3), "");
    }

    #[test]
    fn lcd_shows_title_time_volume_and_flags() {
        let spectrum = Spectrum::new();
        let viz = VisualizerConfig::default();
        let (text, bar) = render(Faceplate::Lcd, 40, 8, &view(&spectrum, &viz));
        assert!(text.contains("Artist Name - Track Title"));
        assert!(text.contains("02:41"));
        assert!(text.contains("04:12"));
        assert!(text.contains("VOL"));
        assert!(text.contains("EQ ROCK"));
        assert!(text.contains("SLEEP 30"));
        assert!(text.contains('⇄'));
        assert!(text.contains('↻'));
        assert!(bar.width > 0 && bar.height == 1);
    }

    #[test]
    fn classic_has_no_frame_and_shows_artist_apart() {
        let spectrum = Spectrum::new();
        let viz = VisualizerConfig::default();
        let (text, bar) = render(Faceplate::Classic, 40, 4, &view(&spectrum, &viz));
        assert!(!text.contains('╭'));
        assert!(text.contains("Track Title"));
        assert!(!text.contains("Artist Name - Track Title"));
        assert_eq!(text.matches("Artist Name").count(), 1);
        assert!(text.contains("02:41"));
        assert!(bar.width > 0);
    }

    #[test]
    fn big_time_draws_three_rows_of_equal_width() {
        let rows = big_time("02:41");
        assert_eq!(rows[0].chars().count(), rows[1].chars().count());
        assert_eq!(rows[1].chars().count(), rows[2].chars().count());
        assert!(rows[0].contains('┏'));
        assert!(rows[0].contains('▪'));
    }

    #[test]
    fn new_faceplates_show_the_essentials() {
        let spectrum = Spectrum::new();
        let viz = VisualizerConfig::default();
        for (plate, width, height) in [
            (Faceplate::Slim, 44, 3),
            (Faceplate::Stage, 44, 6),
            (Faceplate::Digits, 44, 4),
        ] {
            let (text, bar) = render(plate, width, height, &view(&spectrum, &viz));
            assert!(text.contains("Track Title"), "{plate:?}\n{text}");
            assert!(bar.width > 0, "{plate:?}");
        }
        let (digits, _) = render(Faceplate::Digits, 44, 4, &view(&spectrum, &viz));
        assert!(digits.contains("04:12"));
        assert!(digits.contains("VOL"));
        let (slim, _) = render(Faceplate::Slim, 44, 3, &view(&spectrum, &viz));
        assert!(slim.contains("02:41 / 04:12"));
        assert!(slim.contains("vol 60%"));
    }

    #[test]
    fn cassette_and_cover_fall_back_when_small_and_draw_when_large() {
        let spectrum = Spectrum::new();
        let viz = VisualizerConfig::default();
        let (tape, bar) = render(Faceplate::Cassette, 44, 7, &view(&spectrum, &viz));
        assert!(tape.contains("TAPE"));
        assert!(tape.contains("(◐)") || tape.contains("(◓)"));
        assert!(tape.contains("02:41"));
        assert!(bar.width > 0);
        let (small_tape, _) = render(Faceplate::Cassette, 44, 4, &view(&spectrum, &viz));
        assert!(small_tape.contains("VOL"));
        let (with_art, _) = render(Faceplate::Cover, 44, 5, &view(&spectrum, &viz));
        assert!(with_art.contains('♪'));
        assert!(with_art.contains("Track Title"));
        assert!(with_art.contains("Artist Name"));
        let (small_cover, _) = render(Faceplate::Cover, 44, 3, &view(&spectrum, &viz));
        assert!(small_cover.contains("vol 60%"));
    }

    #[test]
    fn faceplates_degrade_without_panicking_in_any_size() {
        let spectrum = Spectrum::new();
        let viz = VisualizerConfig::default();
        for plate in Faceplate::ALL {
            for width in [0, 1, 5, 20, 24, 40, 80] {
                for height in [0, 1, 2, 3, 4, 5, 6, 7, 9, 20] {
                    let (_, bar) = render(plate, width, height, &view(&spectrum, &viz));
                    assert!(bar.right() <= width && bar.bottom() <= height);
                }
            }
        }
    }

    #[test]
    fn the_command_line_takes_the_last_row_with_its_hints() {
        let spectrum = Spectrum::new();
        let viz = VisualizerConfig::default();
        for plate in Faceplate::ALL {
            for height in [1, 2, 3, 5, 8] {
                let mut shown = view(&spectrum, &viz);
                shown.command = Some(CommandLine {
                    input: "face".into(),
                    hints: vec!["faceplate".into()],
                    selected: Some(0),
                });
                let (text, bar) = render(plate, 44, height, &shown);
                let last = text.lines().nth(height as usize - 1).unwrap();
                assert!(last.starts_with(":face"), "{plate:?} {height}\n{text}");
                assert!(last.contains("faceplate"), "{plate:?} {height}\n{text}");
                assert!(bar.bottom() < height || bar == Rect::default());
            }
        }
    }

    #[test]
    fn a_message_replaces_the_status_row() {
        let spectrum = Spectrum::new();
        let viz = VisualizerConfig::default();
        let mut shown = view(&spectrum, &viz);
        shown.message = Some(("Repeat all".into(), false));
        let (text, _) = render(Faceplate::Lcd, 40, 6, &shown);
        assert!(text.contains("Repeat all"));
    }
}
