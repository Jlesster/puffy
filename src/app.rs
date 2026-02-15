use std::error::Error;

pub struct App {
    pub input_query: String,
    pub selected_index: usize,
    pub scroll_offset: usize,
    pub visible_count: usize,

    pub all_apps: Vec<AppEntry>,
    pub filtered_apps: Vec<usize>,

    pub should_exit: bool,
    pub command_to_launch: Option<String>,
}

#[derive(Clone, Debug)]
pub struct AppEntry {
    pub name: String,
    pub description: String,
    pub exec: String,
    pub icon: Option<String>,
    pub categories: Vec<String>,
}

impl App {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let mut app = Self {
            input_query: String::new(),
            selected_index: 0,
            scroll_offset: 0,
            visible_count: 10,
            all_apps: Vec::new(),
            filtered_apps: Vec::new(),
            should_exit: false,
            command_to_launch: None,
        };

        app.load_applications()?;

        app.filtered_apps = (0..app.all_apps.len()).collect();

        Ok(app)
    }

    pub fn load_applications(&mut self) -> Result<(), Box<dyn Error>> {
        use crate::launcher::discover_applications;
        self.all_apps = discover_applications()?;
        Ok(())
    }

    pub fn input_char(&mut self, c: char) {
        self.input_query.push(c);
        self.update_search();
    }

    pub fn delete_char(&mut self) {
        self.input_query.pop();
        self.update_search();
    }

    pub fn update_search(&mut self) {
        use crate::fuzzy::fuzzy_search;

        if self.input_query.is_empty() {
            self.filtered_apps = (0..self.all_apps.len()).collect();
        } else {
            self.filtered_apps = fuzzy_search(&self.input_query, &self.all_apps);
        }
        self.selected_index = 0;
        self.scroll_offset = 0;
    }

    pub fn select_next(&mut self) {
        if !self.filtered_apps.is_empty() {
            self.selected_index = (self.selected_index + 1).min(self.filtered_apps.len() - 1);
            self.adjust_scroll();
        }
    }

    pub fn select_previous(&mut self) {
        if self.selected_index > 0 {
            self.selected_index -= 1;
            self.adjust_scroll();
        }
    }

    pub fn select_first(&mut self) {
        self.selected_index = 0;
        self.scroll_offset = 0;
    }

    pub fn select_last(&mut self) {
        if !self.filtered_apps.is_empty() {
            self.selected_index = self.filtered_apps.len() - 1;
            self.adjust_scroll();
        }
    }

    fn adjust_scroll(&mut self) {
        if self.selected_index < self.scroll_offset {
            self.scroll_offset = self.selected_index;
        } else if self.selected_index >= self.scroll_offset + self.visible_count {
            self.scroll_offset = self.selected_index - self.visible_count + 1;
        }
    }

    pub fn launch_selected(&mut self) {
        if let Some(&app_index) = self.filtered_apps.get(self.selected_index) {
            if let Some(app) = self.all_apps.get(app_index) {
                self.command_to_launch = Some(app.exec.clone());
            }
        }
    }

    pub fn get_visible_apps(&self) -> Vec<&AppEntry> {
        self.filtered_apps
            .iter()
            .skip(self.scroll_offset)
            .take(self.visible_count)
            .filter_map(|&idx| self.all_apps.get(idx))
            .collect()
    }
}
