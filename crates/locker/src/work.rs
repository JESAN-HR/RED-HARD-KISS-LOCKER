//! Scoped to one background request and at most one atomic publication.
//! CLI and JNI calls outside the scope retain their original synchronous API.
use crate::{Error, Result};
use std::{
    cell::RefCell,
    sync::{
        Arc,
        atomic::{AtomicU8, AtomicU64, Ordering::*},
    },
    time::{Duration, Instant, SystemTime},
};

const ACTIVE: u8 = 0;
const CANCELLED: u8 = 1;
const PUBLISHING: u8 = 2;
thread_local! { static CURRENT: RefCell<Option<Work>> = const { RefCell::new(None) }; }

struct Control {
    phase: AtomicU8,
    processed: AtomicU64,
    start: Instant,
    wall: SystemTime,
    timeout: Duration,
}

#[derive(Clone)]
pub struct Work(Arc<Control>);
impl Work {
    pub fn new(timeout: Duration) -> Self {
        Self(Arc::new(Control {
            phase: AtomicU8::new(ACTIVE),
            processed: AtomicU64::new(0),
            start: Instant::now(),
            wall: SystemTime::now(),
            timeout,
        }))
    }
    pub fn bytes(&self) -> u64 {
        self.0.processed.load(Relaxed)
    }
    /// False means rename has already been reserved. Never promise a rollback then.
    pub fn cancel(&self) -> bool {
        self.0
            .phase
            .compare_exchange(ACTIVE, CANCELLED, AcqRel, Acquire)
            != Err(PUBLISHING)
    }
    pub fn run<T>(&self, task: impl FnOnce() -> Result<T>) -> Result<T> {
        struct Reset;
        impl Drop for Reset {
            fn drop(&mut self) {
                CURRENT.take();
            }
        }
        if CURRENT.with_borrow(Option::is_some) {
            return Err(Error::Locked);
        }
        CURRENT.set(Some(self.clone()));
        let _reset = Reset;
        checkpoint(0)?;
        task()
    }
}

pub(crate) fn checkpoint(bytes: usize) -> Result<()> {
    CURRENT.with_borrow(|current| {
        if let Some(work) = current {
            let c = &work.0;
            let elapsed = c.start.elapsed();
            if elapsed >= c.timeout
                || c.wall.elapsed().map_or(true, |wall| {
                    wall >= c.timeout || wall > elapsed + Duration::from_secs(3)
                })
            {
                work.cancel();
            }
            if c.phase.load(Acquire) != ACTIVE {
                return Err(Error::Cancelled);
            }
            c.processed.fetch_add(bytes as u64, Relaxed);
        }
        Ok(())
    })
}

pub(crate) fn reserve_publication() -> Result<()> {
    checkpoint(0)?;
    CURRENT.with_borrow(|current| {
        if let Some(work) = current {
            work.0
                .phase
                .compare_exchange(ACTIVE, PUBLISHING, AcqRel, Acquire)
                .map_err(|_| Error::Cancelled)?;
        }
        Ok(())
    })
}
