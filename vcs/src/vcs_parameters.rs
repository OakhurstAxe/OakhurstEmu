
use crate::vcs_console_type::ConsoleType;

pub struct VcsParameters {
    pub console_type: ConsoleType,
}

impl Default for VcsParameters {

    fn default() -> Self {
        Self {
            console_type: ConsoleType::NTSC,
        }
    }
}

