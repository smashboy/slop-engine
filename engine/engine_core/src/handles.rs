use std::{
    error::Error,
    fmt,
    hash::{Hash, Hasher},
    marker::PhantomData,
    sync::atomic::{AtomicU64, Ordering},
};

static NEXT_POOL_ID: AtomicU64 = AtomicU64::new(1);

/// A transient, typed handle valid only in the pool that allocated it.
///
/// Handles cannot be serialized as persistent identities.
///
/// ```compile_fail
/// use engine_core::HandlePool;
/// let handle = HandlePool::<()>::new().allocate().unwrap();
/// let _ = serde_json::to_string(&handle);
/// ```
///
/// ```compile_fail
/// use engine_core::RuntimeHandle;
/// let _ = serde_json::from_str::<RuntimeHandle<()>>("{}");
/// ```
pub struct RuntimeHandle<T> {
    pool: u64,
    slot: u32,
    generation: u32,
    marker: PhantomData<fn() -> T>,
}

impl<T> Copy for RuntimeHandle<T> {}

impl<T> Clone for RuntimeHandle<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> PartialEq for RuntimeHandle<T> {
    fn eq(&self, other: &Self) -> bool {
        (self.pool, self.slot, self.generation) == (other.pool, other.slot, other.generation)
    }
}

impl<T> Eq for RuntimeHandle<T> {}

impl<T> Hash for RuntimeHandle<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (self.pool, self.slot, self.generation).hash(state);
    }
}

impl<T> fmt::Debug for RuntimeHandle<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RuntimeHandle")
            .field("pool", &self.pool)
            .field("slot", &self.slot)
            .field("generation", &self.generation)
            .finish()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandleError {
    CapacityExceeded,
}

impl fmt::Display for HandleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CapacityExceeded => formatter.write_str("runtime handle capacity exceeded"),
        }
    }
}

impl Error for HandleError {}

struct Slot {
    generation: u32,
    occupied: bool,
}

/// Allocates and validates handles. The owner stores the associated values separately.
pub struct HandlePool<T> {
    id: u64,
    slots: Vec<Slot>,
    free: Vec<u32>,
    marker: PhantomData<fn() -> T>,
}

impl<T> Default for HandlePool<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> HandlePool<T> {
    pub fn new() -> Self {
        let mut id = NEXT_POOL_ID.load(Ordering::Relaxed);
        loop {
            let next = id
                .checked_add(1)
                .expect("runtime handle pool IDs exhausted");
            match NEXT_POOL_ID.compare_exchange_weak(id, next, Ordering::Relaxed, Ordering::Relaxed)
            {
                Ok(_) => break,
                Err(current) => id = current,
            }
        }
        Self {
            id,
            slots: Vec::new(),
            free: Vec::new(),
            marker: PhantomData,
        }
    }

    pub fn allocate(&mut self) -> Result<RuntimeHandle<T>, HandleError> {
        let index = if let Some(index) = self.free.pop() {
            self.slots[index as usize].occupied = true;
            index
        } else {
            let index =
                u32::try_from(self.slots.len()).map_err(|_| HandleError::CapacityExceeded)?;
            self.slots.push(Slot {
                generation: 1,
                occupied: true,
            });
            index
        };
        Ok(RuntimeHandle {
            pool: self.id,
            slot: index,
            generation: self.slots[index as usize].generation,
            marker: PhantomData,
        })
    }

    pub fn contains(&self, handle: RuntimeHandle<T>) -> bool {
        handle.pool == self.id
            && self
                .slots
                .get(handle.slot as usize)
                .is_some_and(|slot| slot.occupied && slot.generation == handle.generation)
    }

    /// Release a live handle. Stale or foreign handles leave the pool unchanged.
    pub fn release(&mut self, handle: RuntimeHandle<T>) -> bool {
        if !self.contains(handle) {
            return false;
        }
        let slot = &mut self.slots[handle.slot as usize];
        slot.occupied = false;
        // Retire exhausted slots so an old generation can never become live again.
        if let Some(next) = slot.generation.checked_add(1) {
            slot.generation = next;
            self.free.push(handle.slot);
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_and_foreign_handles_are_rejected() {
        let mut pool = HandlePool::<()>::new();
        let mut other = HandlePool::<()>::new();
        let first = pool.allocate().unwrap();
        let foreign = other.allocate().unwrap();
        assert!(!pool.contains(foreign));
        assert!(!pool.release(foreign));
        assert!(pool.release(first));
        let reused = pool.allocate().unwrap();
        assert_ne!(first, reused);
        assert!(!pool.contains(first));
        assert!(!pool.release(first));
        assert!(pool.contains(reused));
    }

    #[test]
    fn exhausted_generations_are_retired() {
        let mut pool = HandlePool::<()>::new();
        let mut last = pool.allocate().unwrap();
        pool.slots[last.slot as usize].generation = u32::MAX;
        last.generation = u32::MAX;
        assert!(pool.release(last));
        let next = pool.allocate().unwrap();
        assert_ne!(last.slot, next.slot);
        assert!(!pool.contains(last));
    }
}
