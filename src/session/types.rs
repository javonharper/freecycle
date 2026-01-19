#[derive(Debug, Clone)]
pub struct SessionState {
    pub status: SessionStatus,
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
