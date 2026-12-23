use std::ptr;
use std::sync::atomic::{AtomicPtr, Ordering};

// Worked out on first use and kept for good. Unlike a `OnceLock` it has no destructor, so a const can hold one.
pub struct Made<T: 'static>(AtomicPtr<T>);
impl<T> Made<T> {
    pub const fn new() -> Made<T> {
        Made(AtomicPtr::new(ptr::null_mut()))
    }
    pub fn get_or(&self, make: impl FnOnce() -> T) -> &'static T {
        let made = self.0.load(Ordering::Acquire);
        if !made.is_null() {
            return unsafe { &*made };
        }
        let new = Box::into_raw(Box::new(make()));
        let set = self.0.compare_exchange(ptr::null_mut(), new, Ordering::AcqRel, Ordering::Acquire);
        unsafe { &*set.map_or_else(|other| other, |_| new) }
    }
}
impl<T> Default for Made<T> {
    fn default() -> Made<T> {
        Made::new()
    }
}
impl<T> Clone for Made<T> {
    fn clone(&self) -> Made<T> {
        Made::new()
    }
}
