//! The C ABI the page calls (`docs/site/web/app.js`). One session per page.
//!
//! Strings cross as UTF-8 in linear memory: the page asks for a buffer with
//! `cx_alloc`, writes the reply into it and passes pointer and length;
//! answers come back in one output buffer that `cx_out_ptr` points at and
//! that stays valid until the next call.

use std::cell::RefCell;

use crate::demo::DemoCar;
use crate::{Op, Session};

thread_local! {
    static SESSION: RefCell<Session> = RefCell::new(Session::new());
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static IN: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static DEMO: RefCell<DemoCar> = RefCell::new(DemoCar::new());
}

fn put(text: &str) -> u32 {
    OUT.with(|o| {
        let mut o = o.borrow_mut();
        o.clear();
        o.extend_from_slice(text.as_bytes());
        o.len() as u32
    })
}

/// A buffer of `len` bytes for the next `cx_feed`. Reused between calls.
#[unsafe(no_mangle)]
pub extern "C" fn cx_alloc(len: u32) -> *mut u8 {
    IN.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        b.resize(len as usize, 0);
        b.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn cx_out_ptr() -> *const u8 {
    OUT.with(|o| o.borrow().as_ptr())
}

/// 0 connect, 1 read the fault memory, 2 clear it.
#[unsafe(no_mangle)]
pub extern "C" fn cx_begin(op: u32) {
    let op = match op {
        0 => Op::Connect,
        1 => Op::ReadFaults,
        _ => Op::Clear,
    };
    SESSION.with(|s| s.borrow_mut().begin(op));
}

/// Writes the next command to the output buffer and returns its length,
/// 0 when the operation is over. The timeout comes from `cx_timeout`.
#[unsafe(no_mangle)]
pub extern "C" fn cx_next() -> u32 {
    let next = SESSION.with(|s| s.borrow_mut().next_command());
    match next {
        Some((cmd, timeout)) => {
            TIMEOUT.with(|t| t.set(timeout));
            put(cmd)
        }
        None => 0,
    }
}

thread_local! {
    static TIMEOUT: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

#[unsafe(no_mangle)]
pub extern "C" fn cx_timeout() -> u32 {
    TIMEOUT.with(|t| t.get())
}

/// The reply sits in the buffer from `cx_alloc`, `len` bytes of it.
#[unsafe(no_mangle)]
pub extern "C" fn cx_feed(len: u32) {
    let reply = IN.with(|b| {
        let b = b.borrow();
        let len = (len as usize).min(b.len());
        String::from_utf8_lossy(&b[..len]).into_owned()
    });
    SESSION.with(|s| s.borrow_mut().feed(&reply));
}

/// The result as JSON in the output buffer; returns its length.
#[unsafe(no_mangle)]
pub extern "C" fn cx_result() -> u32 {
    let json = SESSION.with(|s| s.borrow().result_json());
    put(&json)
}

/// A fresh demo car: faults stored again, adapter just switched on.
#[unsafe(no_mangle)]
pub extern "C" fn cx_demo_reset() {
    DEMO.with(|d| *d.borrow_mut() = DemoCar::new());
}

/// The command sits in the buffer from `cx_alloc`, `len` bytes of it. The
/// demo car's answer goes to the output buffer; returns its length.
#[unsafe(no_mangle)]
pub extern "C" fn cx_demo(len: u32) -> u32 {
    let reply = IN.with(|b| {
        let b = b.borrow();
        let len = (len as usize).min(b.len());
        let line = String::from_utf8_lossy(&b[..len]);
        DEMO.with(|d| d.borrow_mut().answer(&line))
    });
    put(&reply)
}
