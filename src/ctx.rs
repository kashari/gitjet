use crate::config::Config;
use crate::git::Repo;
use crate::theme::Theme;

/// Shared context handed to every view and popup. Read-only apart from small UI state that has
/// to outlive a tab switch.
pub struct Ctx {
    pub repo: Repo,
    pub config: Config,
    pub theme: Theme,
    /// File marked with `=` to be compared with the next file `=` is pressed on (any tab)
    pub compare_mark: std::cell::RefCell<Option<std::path::PathBuf>>,
}

impl Ctx {
    pub fn new(repo: Repo, mut config: Config) -> Self {
        let (theme, problems) = Theme::from_config(&config);
        if config.load_error.is_none() && !problems.is_empty() {
            config.load_error = Some(problems.join("; "));
        }
        Self {
            repo,
            config,
            theme,
            compare_mark: Default::default(),
        }
    }
}
