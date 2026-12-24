//! Typed, FIFO queues for facts (events) and requests (commands).
//!
//! Each queue carries one compile-time message type and has one consumer. A
//! publish/submit appends to the tail; receive methods remove from the head.
//! Ordering is guaranteed within a queue. Separate queues have no global
//! ordering. Events report something that happened; commands ask an owner to
//! do something and may be accepted or rejected by that owner.

use std::collections::VecDeque;

/// FIFO queue of typed facts that have occurred.
pub struct EventQueue<E> {
    events: VecDeque<E>,
}

impl<E> Default for EventQueue<E> {
    fn default() -> Self {
        Self {
            events: VecDeque::new(),
        }
    }
}

impl<E> EventQueue<E> {
    /// Create an empty event queue.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Publish a fact to the tail of this event type's queue.
    pub fn publish(&mut self, event: E) {
        self.events.push_back(event);
    }

    /// Receive the oldest pending event, if one exists.
    pub fn receive(&mut self) -> Option<E> {
        self.events.pop_front()
    }

    /// Number of pending events.
    #[must_use]
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Whether no events are pending.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }
}

/// FIFO queue of typed requests for an owning subsystem to handle.
pub struct CommandQueue<C> {
    commands: VecDeque<C>,
}

impl<C> Default for CommandQueue<C> {
    fn default() -> Self {
        Self {
            commands: VecDeque::new(),
        }
    }
}

impl<C> CommandQueue<C> {
    /// Create an empty command queue.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Submit a request to the tail of this command type's queue.
    pub fn submit(&mut self, command: C) {
        self.commands.push_back(command);
    }

    /// Take the oldest pending request for handling, if one exists.
    pub fn take(&mut self) -> Option<C> {
        self.commands.pop_front()
    }

    /// Number of pending commands.
    #[must_use]
    pub fn len(&self) -> usize {
        self.commands.len()
    }

    /// Whether no commands are pending.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }
}
