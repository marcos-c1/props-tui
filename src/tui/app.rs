use ratatui::widgets::ListState;

pub struct App {
    pub props: Vec<String>,
    pub listState: ListState,
}

impl App {
    pub fn new() -> Self {
        let mut listState = ListState::default();
        listState.select(Some(0));

        let props = vec![
            "Prop 1".to_string(),
            "Prop 2".to_string(),
            "Prop 3".to_string(),
        ];

        Self {
            props: props,
            listState,
        }
    }

    pub fn next(&mut self) {
        let i = match self.listState.selected() {
            Some(i) => {
                if i >= self.props.len() - 1 {
                    0 // Loop back to the start
                } else {
                    i + 1
                }
            }
            None => 0,
        };
        self.listState.select(Some(i));
    }

    pub fn previous(&mut self) {
        let i = match self.listState.selected() {
            Some(i) => {
                if i == 0 {
                    self.props.len() - 1 // Loop back to the end
                } else {
                    i - 1
                }
            }
            None => 0,
        };
        self.listState.select(Some(i));
    }
}
