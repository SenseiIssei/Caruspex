//! KWP2000 over TP 2.0 with a link that hands out scripted messages: late
//! answers of an earlier request must not be taken for the current one.

use std::collections::VecDeque;

use caruspex_link::MessageLink;
use caruspex_protocols::VagTp20;

struct Scripted {
    replies: VecDeque<Vec<u8>>,
}

impl MessageLink for Scripted {
    fn open_channel(&mut self, _address: u8) -> Result<(), String> {
        Ok(())
    }
    fn close_channel(&mut self) {}
    fn channel_open(&self) -> bool {
        true
    }
    fn send_message(&mut self, _payload: &[u8]) -> Result<(), String> {
        Ok(())
    }
    fn receive_message(&mut self, _timeout_ms: u64) -> Result<Vec<u8>, String> {
        self.replies
            .pop_front()
            .ok_or_else(|| "timeout".to_string())
    }
    fn keep_alive(&mut self) -> Result<(), String> {
        Ok(())
    }
    fn name(&self) -> String {
        "scripted".into()
    }
}

fn tp20(replies: &[&[u8]]) -> VagTp20<Scripted> {
    VagTp20::new(
        Scripted {
            replies: replies.iter().map(|r| r.to_vec()).collect(),
        },
        None,
    )
}

#[test]
fn a_late_answer_of_another_group_is_not_taken() {
    // Group 1 timed out before; its answer comes while group 2 is asked.
    let mut kwp = tp20(&[
        &[0x61, 0x01, 0x01, 0xC8, 0x10],
        &[0x61, 0x02, 0x05, 0x0A, 0x90],
    ]);
    assert_eq!(
        kwp.request(&[0x21, 0x02]).unwrap(),
        vec![0x61, 0x02, 0x05, 0x0A, 0x90]
    );
}

#[test]
fn a_unit_may_ask_for_more_time_again_and_again() {
    let mut replies: Vec<&[u8]> = vec![&[0x7F, 0x14, 0x78]; 12];
    replies.push(&[0x54, 0xFF, 0x00]);
    assert!(tp20(&replies).request(&[0x14, 0xFF, 0x00]).is_ok());
}

#[test]
fn a_late_refusal_of_another_service_is_not_taken() {
    // The refusal of an earlier identification request (1A) is not the
    // answer to the group read.
    let mut kwp = tp20(&[&[0x7F, 0x1A, 0x31], &[0x61, 0x02, 0x05, 0x0A, 0x90]]);
    assert_eq!(
        kwp.request(&[0x21, 0x02]).unwrap(),
        vec![0x61, 0x02, 0x05, 0x0A, 0x90]
    );
    // The refusal of this very service still ends the request.
    let mut kwp = tp20(&[&[0x7F, 0x21, 0x31]]);
    assert!(kwp.request(&[0x21, 0x02]).is_err());
}
