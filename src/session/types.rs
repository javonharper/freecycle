#[derive(Debug, Clone)]
pub struct SessionState {
    pub state: SessionStatus,
}

#[derive(Debug, Clone, PartialEq)]
pub enum SessionStatus {
    NotStarted,
    Running,
    Paused,
    Completed,
}

pub enum SessionCommand {
    Pause,
    Resume,
    Stop,
}
