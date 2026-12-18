use std::sync::{Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Waker};

pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

pub(crate) struct Slot<T> {
    answer: Option<T>,
    waker: Option<Waker>,
}

impl<T> Slot<T> {
    pub(crate) fn new() -> Self {
        Self {
            answer: None,
            waker: None,
        }
    }

    pub(crate) fn poll(&mut self, cx: &mut Context<'_>) -> Poll<T> {
        if let Some(answer) = self.answer.take() {
            Poll::Ready(answer)
        } else {
            self.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }

    #[must_use]
    pub(crate) fn store(&mut self, answer: T) -> Option<Waker> {
        self.answer = Some(answer);
        self.waker.take()
    }

    #[must_use]
    pub(crate) fn store_if_empty(&mut self, answer: T) -> Option<Waker> {
        if self.answer.is_some() {
            return None;
        }
        self.answer = Some(answer);
        self.waker.take()
    }
}

pub(crate) struct Exchange<T> {
    slot: Mutex<Slot<T>>,
}

impl<T> Exchange<T> {
    pub(crate) fn new() -> Self {
        Self {
            slot: Mutex::new(Slot::new()),
        }
    }

    pub(crate) fn complete(&self, answer: T) {
        let waker = lock(&self.slot).store(answer);
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    pub(crate) fn poll(&self, cx: &mut Context<'_>) -> Poll<T> {
        lock(&self.slot).poll(cx)
    }

    #[cfg(test)]
    #[must_use]
    pub(crate) fn is_completed(&self) -> bool {
        lock(&self.slot).answer.is_some()
    }
}

#[cfg(test)]
pub(crate) struct FlagWaker(std::sync::atomic::AtomicBool);

#[cfg(test)]
impl FlagWaker {
    pub(crate) fn new() -> Self {
        Self(std::sync::atomic::AtomicBool::new(false))
    }

    pub(crate) fn is_set(&self) -> bool {
        self.0.load(std::sync::atomic::Ordering::SeqCst)
    }
}

#[cfg(test)]
impl std::task::Wake for FlagWaker {
    fn wake(self: std::sync::Arc<Self>) {
        self.0.store(true, std::sync::atomic::Ordering::SeqCst);
    }

    fn wake_by_ref(self: &std::sync::Arc<Self>) {
        self.0.store(true, std::sync::atomic::Ordering::SeqCst);
    }
}
