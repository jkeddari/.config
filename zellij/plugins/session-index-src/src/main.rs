use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;
use zellij_tile::graphemes::display_width;
use zellij_tile::prelude::*;

const INACTIVE: &str = "\x1b[0;48;2;48;48;48;38;2;128;128;128m";
const ACTIVE: &str = "\x1b[0;48;2;15;15;15;38;2;201;201;201m";
const SESSION: &str = "\x1b[0;1;48;2;48;48;48;38;2;250;179;135m";
const RESET: &str = "\x1b[0m";

#[derive(Clone, Copy)]
enum Target {
    Tab { id: u64, position: u64 },
    NewTab,
    Session,
}

#[derive(Default)]
struct SessionIndex {
    position: Option<(usize, usize)>,
    session_name: String,
    tabs: Vec<TabInfo>,
    mode: Option<InputMode>,
    targets: Vec<(Range<usize>, Target)>,
    dragging: Option<u64>,
    new_tab_pressed: bool,
    permitted: bool,
    full_bar: bool,
}

register_plugin!(SessionIndex);

fn clean(value: &str) -> String {
    value.chars().filter(|character| !character.is_control()).collect()
}

fn fit(value: &str, width: usize) -> String {
    if display_width(value) <= width {
        return value.to_owned();
    }
    if width == 0 {
        return String::new();
    }
    let mut result = String::new();
    let mut used = 0;
    for grapheme in value.graphemes(true) {
        let next = display_width(grapheme);
        if used + next + 1 > width {
            break;
        }
        result.push_str(grapheme);
        used += next;
    }
    result.push('…');
    result
}

fn new_tab() {
    run_action(
        actions::Action::NewTab {
            tiled_layout: None,
            floating_layouts: vec![],
            swap_tiled_layouts: None,
            swap_floating_layouts: None,
            tab_name: None,
            should_change_focus_to_new_tab: true,
            cwd: None,
            initial_panes: None,
            first_pane_unblock_condition: None,
        },
        BTreeMap::new(),
    );
}

impl SessionIndex {
    fn target(&self, column: usize) -> Option<Target> {
        self.targets.iter().find_map(|(range, target)| {
            range.contains(&column).then_some(*target)
        })
    }

    fn mouse(&mut self, mouse: Mouse) {
        match mouse {
            Mouse::LeftClick(_, _) if !self.full_bar => {
                run_action(actions::Action::ToggleSessionCard, BTreeMap::new());
            }
            Mouse::LeftClick(_, column) => {
                self.dragging = None;
                self.new_tab_pressed = false;
                match self.target(column) {
                    Some(Target::Tab { id, .. }) => self.dragging = Some(id),
                    Some(Target::NewTab) => self.new_tab_pressed = true,
                    Some(Target::Session) => {
                        run_action(actions::Action::ToggleSessionCard, BTreeMap::new());
                    }
                    None => {}
                }
            }
            Mouse::DoubleClick(_, column) if self.full_bar => {
                self.dragging = None;
                if let Some(Target::Tab { id, .. }) = self.target(column) {
                    run_action(actions::Action::StartRenameTabByTabId { id }, BTreeMap::new());
                }
            }
            Mouse::Hold(_, column) if self.full_bar => {
                if let (Some(id), Some(Target::Tab { id: other, position })) =
                    (self.dragging, self.target(column))
                {
                    if id != other {
                        run_action(actions::Action::MoveTabToPosition { id, position }, BTreeMap::new());
                    }
                }
            }
            Mouse::Release(_, column) => {
                if let Some(id) = self.dragging.take() {
                    if let Some(tab) = self.tabs.iter().find(|tab| tab.tab_id as u64 == id) {
                        run_action(actions::Action::GoToTab { index: tab.position as u32 + 1 }, BTreeMap::new());
                    }
                }
                if std::mem::take(&mut self.new_tab_pressed) && matches!(self.target(column), Some(Target::NewTab)) {
                    new_tab();
                }
            }
            Mouse::ScrollUp(_) if self.full_bar => {
                run_action(actions::Action::GoToPreviousTab, BTreeMap::new());
            }
            Mouse::ScrollDown(_) if self.full_bar => {
                run_action(actions::Action::GoToNextTab, BTreeMap::new());
            }
            _ => {}
        }
    }

    fn rank(&self) -> String {
        self.position.map(|(index, count)| format!("{index}/{count}"))
            .unwrap_or_else(|| "…".to_owned())
    }

    // Keep the old 11-column indicator working in layouts created before this bar.
    fn render_index(&self, cols: usize) {
        let label = self.rank();
        let width = display_width(&label) + 6;
        if width <= cols {
            let mut dropdown = Dropdown::new("", vec![label])
                .accent_brackets()
                .arrow("▾")
                .bold_value();
            print!("{}", dropdown.serialize(cols - width, 0, width));
        } else {
            print!("{label:>cols$}");
        }
    }

    fn render_bar(&mut self, cols: usize) {
        self.targets.clear();

        let rank = self.rank();
        let full_status = format!(" 🧠 [{rank}] {} ", clean(&self.session_name));
        let right_limit = cols.min((cols / 2).max(10));
        let status = if right_limit < display_width(&format!(" 🧠 [{rank}] ")) {
            fit(&format!(" [{rank}] "), right_limit)
        } else {
            fit(&full_status, right_limit)
        };
        let status_width = display_width(&status);
        let left_limit = cols.saturating_sub(status_width);

        let mode = match self.mode {
            Some(InputMode::Locked) | None => String::new(),
            Some(InputMode::Normal) => " LEADER ".to_owned(),
            Some(mode) => format!(" {} ", format!("{mode:?}").to_uppercase()),
        };
        let mode = if display_width(&mode) + 6 <= left_limit { mode } else { String::new() };
        let plus_width = if left_limit >= 3 { 3 } else { 0 };
        let tab_budget = left_limit.saturating_sub(plus_width + display_width(&mode));

        let labels: Vec<_> = self.tabs.iter().map(|tab| {
            format!(" {}: {} ", tab.position + 1, clean(&tab.name))
        }).collect();
        let active = self.tabs.iter().position(|tab| tab.active).unwrap_or(0);
        let mut start = 0;
        let mut through_active: usize = labels.iter().take(active + 1).map(|label| display_width(label)).sum();
        while through_active > tab_budget && start < active {
            through_active -= display_width(&labels[start]);
            start += 1;
        }

        let mut output = String::new();
        let mut column = 0;
        for (tab, label) in self.tabs.iter().zip(labels.iter()).skip(start) {
            let remaining = tab_budget.saturating_sub(column);
            let truncated = display_width(label) > remaining;
            if remaining == 0 || (truncated && !tab.active && column != 0) {
                break;
            }
            let label = fit(label, remaining);
            let width = display_width(&label);
            let style = if tab.active { ACTIVE } else { INACTIVE };
            let _ = write!(output, "{style}{label}");
            self.targets.push((column..column + width, Target::Tab {
                id: tab.tab_id as u64,
                position: tab.position as u64,
            }));
            column += width;
            if truncated { break; }
        }

        if plus_width > 0 {
            let _ = write!(output, "{INACTIVE} + ");
            self.targets.push((column..column + plus_width, Target::NewTab));
            column += plus_width;
        }
        if !mode.is_empty() {
            let _ = write!(output, "{SESSION}{mode}");
            column += display_width(&mode);
        }

        let _ = write!(output, "{INACTIVE}{}{SESSION}{status}{RESET}", " ".repeat(left_limit.saturating_sub(column)));
        self.targets.push((left_limit..cols, Target::Session));
        print!("{output}");
    }
}

impl ZellijPlugin for SessionIndex {
    fn load(&mut self, configuration: BTreeMap<String, String>) {
        self.full_bar = configuration.get("role").map(String::as_str) == Some("bar");
        subscribe(&[
            EventType::PermissionRequestResult,
            EventType::GlobalAttentionUpdate,
            EventType::TabUpdate,
            EventType::ModeUpdate,
            EventType::Mouse,
        ]);
        request_permission(&[
            PermissionType::ReadApplicationState,
            PermissionType::RunActionsAsUser,
        ]);
    }

    fn update(&mut self, event: Event) -> bool {
        match event {
            Event::PermissionRequestResult(status) => {
                self.permitted = status == PermissionStatus::Granted;
                set_selectable(false);
                true
            }
            Event::GlobalAttentionUpdate(global) => {
                let position = global.sessions.iter().any(|session| session.name == global.current_session).then(|| {
                    let rank = global.sessions.iter().filter(|session| session.name < global.current_session).count() + 1;
                    (rank, global.sessions.len())
                });
                let changed = self.position != position || self.session_name != global.current_session;
                self.position = position;
                self.session_name = global.current_session;
                changed
            }
            Event::TabUpdate(mut tabs) if self.full_bar => {
                tabs.sort_by_key(|tab| tab.position);
                let changed = self.tabs != tabs;
                self.tabs = tabs;
                changed
            }
            Event::ModeUpdate(mode) if self.full_bar => {
                let changed = self.mode != Some(mode.mode);
                self.mode = Some(mode.mode);
                changed
            }
            Event::Mouse(mouse) if self.permitted => {
                self.mouse(mouse);
                false
            }
            _ => false,
        }
    }

    fn render(&mut self, rows: usize, cols: usize) {
        if rows == 0 || cols == 0 {
            return;
        }
        if self.full_bar {
            self.render_bar(cols);
        } else {
            self.render_index(cols);
        }
    }
}
