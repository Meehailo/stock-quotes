use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::time::Duration;

use crate::streaming::stream_session::StreamSession;
use crate::streaming::stream_worker::WorkerCommand;

#[derive(Clone)]
pub struct SessionEntry {
    pub session: StreamSession,
    pub command_sender: Sender<WorkerCommand>,
}

pub struct ClientRegistry {
    sessions_by_id: HashMap<String, SessionEntry>,
}

impl ClientRegistry {
    pub fn new() -> Self {
        Self {
            sessions_by_id: HashMap::new(),
        }
    }

    pub fn add_session(&mut self, session: StreamSession, command_sender: Sender<WorkerCommand>) {
        self.sessions_by_id.insert(
            session.session_id.clone(),
            SessionEntry {
                session,
                command_sender,
            },
        );
    }

    pub fn remove_session(&mut self, session_id: &str) -> Option<SessionEntry> {
        self.sessions_by_id.remove(session_id)
    }

    pub fn get_session(&self, session_id: &str) -> Option<&StreamSession> {
        self.sessions_by_id.get(session_id).map(|entry| &entry.session)
    }

    pub fn get_session_mut(&mut self, session_id: &str) -> Option<&mut StreamSession> {
        self.sessions_by_id
            .get_mut(session_id)
            .map(|entry| &mut entry.session)
    }

    pub fn all_sessions(&self) -> Vec<StreamSession> {
        self.sessions_by_id
            .values()
            .map(|entry| entry.session.clone())
            .collect()
    }

    pub fn session_count(&self) -> usize {
        self.sessions_by_id.len()
    }

    pub fn sender_clones(&self) -> Vec<(String, Sender<WorkerCommand>)> {
        self.sessions_by_id
            .iter()
            .map(|(session_id, entry)| (session_id.clone(), entry.command_sender.clone()))
            .collect()
    }

    pub fn expired_session_ids(&self, heartbeat_timeout: Duration) -> Vec<String> {
        self.sessions_by_id
            .iter()
            .filter_map(|(session_id, entry)| {
                if entry.session.is_expired(heartbeat_timeout) {
                    Some(session_id.clone())
                } else {
                    None
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::time::Duration;

    use common::net::udp_endpoint::UdpEndpoint;

    use crate::streaming::stream_session::StreamSession;
    use crate::streaming::stream_worker::WorkerCommand;

    use super::ClientRegistry;

    #[test]
    fn stores_and_removes_session() {
        let mut registry = ClientRegistry::new();
        let (command_sender, _) = mpsc::channel::<WorkerCommand>();
        let session = StreamSession::new(
            "session-1".to_string(),
            UdpEndpoint::new("127.0.0.1".to_string(), 9999),
            vec!["AAPL".to_string()],
        );

        registry.add_session(session.clone(), command_sender);

        assert_eq!(registry.session_count(), 1);
        assert_eq!(registry.get_session("session-1"), Some(&session));

        let removed_entry = registry.remove_session("session-1").unwrap();

        assert_eq!(removed_entry.session, session);
        assert_eq!(registry.session_count(), 0);
    }

    #[test]
    fn finds_expired_sessions() {
        let mut registry = ClientRegistry::new();
        let (command_sender, _) = mpsc::channel::<WorkerCommand>();
        let mut session = StreamSession::new(
            "session-1".to_string(),
            UdpEndpoint::new("127.0.0.1".to_string(), 9999),
            vec!["AAPL".to_string()],
        );
        session.last_ping_at = session.last_ping_at - Duration::from_secs(2);

        registry.add_session(session, command_sender);

        let expired_session_ids = registry.expired_session_ids(Duration::from_secs(1));

        assert_eq!(expired_session_ids, vec!["session-1".to_string()]);
    }
}
