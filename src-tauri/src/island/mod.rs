//! PoKo state machine (charter D-10, §9.1) — Phase 1 fixes the **priority
//! table and transition rules** as pure logic; rendering and MPRIS/D-Bus
//! integration arrive in Phase 3.

use serde::Serialize;

/// Island states, ordered by priority: higher enum value = higher priority
/// (D-10: `Notification > Music > System > Idle`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum IslandState {
    Idle = 0,
    System = 1,
    Music = 2,
    Notification = 3,
}

impl IslandState {
    pub fn priority(self) -> u8 {
        self as u8
    }
}

/// The deterministic island state machine.
/// Rules (§9.1): a higher-priority state preempts a lower one; when the
/// higher one ends, the island returns to the highest still-active state.
#[derive(Debug, Clone, Default)]
pub struct IslandMachine {
    /// Currently displayed state.
    current: Option<IslandState>,
    /// States requested and still active (multiple can be active at once —
    /// the machine must resolve, not crash).
    active: Vec<IslandState>,
}

impl IslandMachine {
    pub fn new() -> Self {
        Self::default()
    }

    /// A state becomes active (e.g. music starts playing). Returns the state
    /// that should be displayed after the change.
    pub fn activate(&mut self, state: IslandState) -> IslandState {
        if !self.active.contains(&state) {
            self.active.push(state);
        }
        self.current = Some(self.resolve());
        self.displayed()
    }

    /// A state ends (e.g. notification dismissed). If it was displayed,
    /// the island falls back to the highest remaining active state, or Idle.
    pub fn deactivate(&mut self, state: IslandState) -> IslandState {
        self.active.retain(|s| *s != state);
        self.current = Some(self.resolve());
        self.displayed()
    }

    /// Highest-priority active state, or Idle when none is active.
    pub fn resolve(&self) -> IslandState {
        self.active
            .iter()
            .copied()
            .max_by_key(|s| s.priority())
            .unwrap_or(IslandState::Idle)
    }

    /// What the island shows right now.
    pub fn displayed(&self) -> IslandState {
        self.current.unwrap_or(IslandState::Idle)
    }
}

/// Notification queue (D-10: "satu tampil, sisanya menunggu").
/// Bounded: a run-away app must not grow the queue forever.
#[derive(Debug, Clone, Default)]
pub struct NotificationQueue {
    queue: std::collections::VecDeque<u64>,
    next_id: u64,
}

const QUEUE_LIMIT: usize = 32;

impl NotificationQueue {
    pub fn push(&mut self) -> Option<u64> {
        if self.queue.len() >= QUEUE_LIMIT {
            return None; // dropped — logged by the caller
        }
        let id = self.next_id;
        self.next_id += 1;
        self.queue.push_back(id);
        Some(id)
    }

    pub fn pop(&mut self) -> Option<u64> {
        self.queue.pop_front()
    }

    pub fn len(&self) -> usize {
        self.queue.len()
    }

    pub fn is_empty(&self) -> bool {
        self.queue.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_order_matches_charter_d10() {
        // Notification > Music > System > Idle
        assert!(IslandState::Notification.priority() > IslandState::Music.priority());
        assert!(IslandState::Music.priority() > IslandState::System.priority());
        assert!(IslandState::System.priority() > IslandState::Idle.priority());
    }

    #[test]
    fn music_then_notification_notification_wins() {
        let mut m = IslandMachine::new();
        assert_eq!(m.activate(IslandState::Music), IslandState::Music);
        assert_eq!(
            m.activate(IslandState::Notification),
            IslandState::Notification
        );
        // Music is still active underneath.
        assert_eq!(m.deactivate(IslandState::Notification), IslandState::Music);
    }

    #[test]
    fn idle_when_nothing_active() {
        let mut m = IslandMachine::new();
        assert_eq!(m.displayed(), IslandState::Idle);
        assert_eq!(m.activate(IslandState::System), IslandState::System);
        assert_eq!(m.deactivate(IslandState::System), IslandState::Idle);
    }

    #[test]
    fn lower_priority_does_not_preempt_higher() {
        let mut m = IslandMachine::new();
        m.activate(IslandState::Music);
        // System (hover) activates while music plays — display stays Music.
        assert_eq!(m.activate(IslandState::System), IslandState::Music);
        assert_eq!(m.resolve(), IslandState::Music);
    }

    #[test]
    fn reactivating_same_state_is_idempotent() {
        let mut m = IslandMachine::new();
        m.activate(IslandState::Music);
        m.activate(IslandState::Music);
        m.deactivate(IslandState::Music);
        assert_eq!(
            m.displayed(),
            IslandState::Idle,
            "satu deactivate harus cukup"
        );
    }

    #[test]
    fn notification_queue_is_fifo_and_bounded() {
        let mut q = NotificationQueue::default();
        let a = q.push().unwrap();
        let b = q.push().unwrap();
        assert_eq!(q.pop(), Some(a));
        assert_eq!(q.pop(), Some(b));
        assert!(q.is_empty());
        for _ in 0..40 {
            q.push();
        }
        assert!(q.len() <= 32, "antrean harus dibatasi, ada {}", q.len());
    }
}
