//! Both ends in one program, on a door of their own for every test.
#![cfg(any(windows, unix))]

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use caruspex_local::{Closed, Door, Heard, NoVisit, Place, visit};

const SOON: Duration = Duration::from_secs(5);

struct Profile(PathBuf);

impl Profile {
    fn new(name: &str) -> Self {
        // Short, the path of a socket has little room.
        let dir = std::env::temp_dir().join(format!("crx-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
    fn place(&self) -> Place {
        Place::of_profile(&self.0)
    }
}

impl Drop for Profile {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

#[test]
fn a_question_and_its_answer_go_over_it_again_and_again() {
    let profile = Profile::new("talk");
    let mut door = Door::open(&profile.place()).unwrap();
    let waker = door.waker();
    let server = thread::spawn(move || {
        let mut visits = 0;
        while let Some(channel) = door.wait() {
            visits += 1;
            while let Heard::Line(line) = channel.read_line(300_000, Some(SOON)) {
                assert!(channel.send(&line, SOON));
            }
        }
        visits
    });
    // More than the system keeps for one direction, too.
    for size in [0, 10, 200_000] {
        let mut channel = visit(&profile.place()).unwrap();
        for letter in *b"ab" {
            let line = vec![letter; size];
            assert!(channel.send(&line, SOON));
            assert_eq!(channel.read_line(300_000, Some(SOON)), Heard::Line(line));
        }
    }
    waker.stop();
    assert_eq!(server.join().unwrap(), 3);
    assert!(matches!(visit(&profile.place()), Err(NoVisit::Nobody)));
}

#[test]
fn nobody_there_is_said_at_once() {
    let profile = Profile::new("none");
    let started = Instant::now();
    assert!(matches!(visit(&profile.place()), Err(NoVisit::Nobody)));
    assert!(started.elapsed() < Duration::from_millis(500));
}

#[test]
fn a_second_door_does_not_open() {
    let profile = Profile::new("two");
    let first = Door::open(&profile.place()).unwrap();
    assert!(matches!(Door::open(&profile.place()), Err(Closed::InUse)));
    drop(first);
    Door::open(&profile.place()).unwrap();
}

#[test]
fn a_wait_without_a_visitor_can_be_ended() {
    let profile = Profile::new("wake");
    let mut door = Door::open(&profile.place()).unwrap();
    let waker = door.waker();
    let server = thread::spawn(move || door.wait().is_none());
    thread::sleep(Duration::from_millis(100));
    waker.stop();
    assert!(server.join().unwrap());
}

#[test]
fn a_silent_visitor_is_given_up_and_a_call_ends_the_wait() {
    let profile = Profile::new("silent");
    let mut door = Door::open(&profile.place()).unwrap();
    let waker = door.waker();
    let _visitor = visit(&profile.place());
    let channel = door.wait().unwrap();
    let started = Instant::now();
    let wait = Some(Duration::from_millis(200));
    assert_eq!(channel.read_line(100, wait), Heard::Late);
    assert!(started.elapsed() >= Duration::from_millis(195));
    waker.wake();
    assert_eq!(channel.read_line(100, None), Heard::Woken);
    assert_eq!(channel.read_line(100, wait), Heard::Late);
}

#[test]
fn a_visitor_that_leaves_is_noticed() {
    let profile = Profile::new("leaves");
    let mut door = Door::open(&profile.place()).unwrap();
    let visitor = visit(&profile.place()).unwrap();
    let channel = door.wait().unwrap();
    drop(visitor);
    assert_eq!(channel.read_line(100, Some(SOON)), Heard::Gone);
}

/// The end comes through while a visitor does not fetch its answer, and a
/// mere call does not break the answer off but is kept for the next wait.
#[test]
fn an_answer_nobody_fetches_does_not_hold_the_door() {
    let profile = Profile::new("fetch");
    let mut door = Door::open(&profile.place()).unwrap();
    let waker = door.waker();
    let _visitor = visit(&profile.place());
    let channel = door.wait().unwrap();
    let much = vec![b'x'; 4 << 20];
    waker.wake();
    let started = Instant::now();
    assert!(!channel.send(&much, Duration::from_millis(300)));
    assert!(started.elapsed() >= Duration::from_millis(295));
    assert_eq!(channel.read_line(100, Some(SOON)), Heard::Woken);
    let stopper = thread::spawn(move || {
        thread::sleep(Duration::from_millis(100));
        waker.stop();
    });
    let started = Instant::now();
    assert!(!channel.send(&much, SOON));
    assert!(started.elapsed() < Duration::from_secs(2));
    stopper.join().unwrap();
}

#[test]
fn a_line_that_is_too_long_is_not_collected() {
    let profile = Profile::new("long");
    let mut door = Door::open(&profile.place()).unwrap();
    let mut visitor = visit(&profile.place()).unwrap();
    let channel = door.wait().unwrap();
    assert!(visitor.send(&[b'x'; 200], SOON));
    assert_eq!(channel.read_line(100, Some(SOON)), Heard::TooLong);
}

#[cfg(unix)]
mod rights {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn a_folder_others_can_enter_is_refused() {
        let profile = Profile::new("open");
        let folder = profile.0.join("ai");
        std::fs::create_dir(&folder).unwrap();
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(matches!(
            Door::open(&profile.place()),
            Err(Closed::Rights(_))
        ));
    }

    #[test]
    fn only_a_dead_socket_is_replaced() {
        let profile = Profile::new("dead");
        let door = Door::open(&profile.place()).unwrap();
        let socket = profile.0.join("ai/socket");
        let mode = std::fs::metadata(&socket).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        drop(door);
        assert!(!profile.0.join("ai").exists());

        // Left behind by a program that was killed.
        Door::open(&profile.place()).map(std::mem::forget).unwrap();
        // The forgotten one still listens in this process.
        assert!(matches!(Door::open(&profile.place()), Err(Closed::InUse)));
        std::fs::remove_file(&socket).unwrap();
        drop(std::os::unix::net::UnixListener::bind(&socket).unwrap());
        drop(Door::open(&profile.place()).unwrap());

        std::fs::create_dir_all(profile.0.join("ai")).unwrap();
        let only_me = std::fs::Permissions::from_mode(0o700);
        std::fs::set_permissions(profile.0.join("ai"), only_me).unwrap();
        std::fs::write(&socket, "mine").unwrap();
        assert!(matches!(
            Door::open(&profile.place()),
            Err(Closed::Rights(_))
        ));
        assert_eq!(std::fs::read(&socket).unwrap(), b"mine");
    }

    #[test]
    fn a_path_the_system_cannot_hold_is_named() {
        let profile = Profile::new("path");
        let place = Place::of_profile(&profile.0.join("x".repeat(120)));
        assert!(matches!(Door::open(&place), Err(Closed::PathTooLong(_))));
    }
}

/// A late word wakes the door while the next visitor is just coming in: the
/// visitor stays. The door used to hang up on whoever came in between.
#[test]
fn a_call_does_not_send_away_who_is_just_coming_in() {
    let profile = Profile::new("knock");
    let place = profile.place();
    let mut door = Door::open(&place).unwrap();
    let waker = door.waker();
    let over = Arc::new(AtomicBool::new(false));
    let serving = thread::spawn(move || {
        while !door.waker().stopped() {
            let Some(visitor) = door.wait() else { continue };
            loop {
                match visitor.read_line(100, Some(SOON)) {
                    Heard::Line(line) => assert!(visitor.send(&line, SOON)),
                    Heard::Woken if !visitor.stopped() => {}
                    _ => break,
                }
            }
        }
    });
    let calling = {
        let (waker, over) = (waker.clone(), over.clone());
        thread::spawn(move || {
            while !over.load(Ordering::Relaxed) {
                waker.wake();
                thread::yield_now();
            }
        })
    };
    let mut sent_away = 0;
    for _ in 0..300 {
        let answered = visit(&place).is_ok_and(|mut channel| {
            channel.send(b"hello", SOON)
                && channel.read_line(100, Some(SOON)) == Heard::Line(b"hello".to_vec())
        });
        sent_away += usize::from(!answered);
    }
    over.store(true, Ordering::Relaxed);
    calling.join().unwrap();
    waker.stop();
    serving.join().unwrap();
    assert_eq!(sent_away, 0, "of 300 visitors");
}
