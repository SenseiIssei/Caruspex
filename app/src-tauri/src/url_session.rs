// iOS: one request with URLSession of the system, the counterpart of the ureq
// calls in problem/send.rs and update.rs. The session keeps nothing (no
// cookies, no cache) and ends with the request.
#![allow(unsafe_code)]

use std::sync::mpsc;
use std::time::Duration;

use block2::{DynBlock, RcBlock};
use objc2::rc::Retained;
use objc2::runtime::{NSObject, NSObjectProtocol, ProtocolObject};
use objc2::{AnyThread, define_class, msg_send};
use objc2_foundation::{
    NSData, NSError, NSHTTPURLResponse, NSMutableURLRequest, NSString, NSURL, NSURLRequest,
    NSURLResponse, NSURLSession, NSURLSessionConfiguration, NSURLSessionDelegate, NSURLSessionTask,
    NSURLSessionTaskDelegate, ns_string,
};

define_class!(
    // SAFETY: NSObject has no subclassing requirements, and the class has
    // no state and no Drop.
    #[unsafe(super(NSObject))]
    #[name = "CaruspexStayHere"]
    struct StayHere;

    unsafe impl NSObjectProtocol for StayHere {}
    unsafe impl NSURLSessionDelegate for StayHere {}
    unsafe impl NSURLSessionTaskDelegate for StayHere {
        /// The report goes to the address in the program or nowhere.
        #[unsafe(method(URLSession:task:willPerformHTTPRedirection:newRequest:completionHandler:))]
        fn redirect(
            &self,
            _session: &NSURLSession,
            _task: &NSURLSessionTask,
            _response: &NSHTTPURLResponse,
            _request: &NSURLRequest,
            go_on: &DynBlock<dyn Fn(*mut NSURLRequest)>,
        ) {
            go_on.call((std::ptr::null_mut(),));
        }
    }
);

impl StayHere {
    fn new() -> Retained<Self> {
        // SAFETY: init of NSObject.
        unsafe { msg_send![Self::alloc(), init] }
    }
}

/// Sends a problem report; a redirect is not followed.
pub(crate) fn post(
    url: &str,
    kind: &str,
    body: &[u8],
    seconds: u64,
    most: usize,
) -> Option<(u16, String)> {
    let url = NSURL::URLWithString(&NSString::from_str(url))?;
    let request = NSMutableURLRequest::requestWithURL(&url);
    request.setHTTPMethod(ns_string!("POST"));
    request.setHTTPBody(Some(&NSData::with_bytes(body)));
    let kind = NSString::from_str(kind);
    request.setValue_forHTTPHeaderField(Some(&kind), ns_string!("Content-Type"));
    let stay = StayHere::new();
    ask(&request, "Caruspex", Some(&stay), seconds, most)
}

/// Loads a text. Redirects are followed: GitHub answers with one.
pub(crate) fn get(url: &str, agent: &str, seconds: u64, most: usize) -> Option<(u16, String)> {
    let url = NSURL::URLWithString(&NSString::from_str(url))?;
    ask(
        &NSMutableURLRequest::requestWithURL(&url),
        agent,
        None,
        seconds,
        most,
    )
}

/// The status and at most `most` bytes of the answer, None without a
/// connection. Blocks, so never on the main thread.
fn ask(
    request: &NSMutableURLRequest,
    agent: &str,
    delegate: Option<&StayHere>,
    seconds: u64,
    most: usize,
) -> Option<(u16, String)> {
    let agent = NSString::from_str(agent);
    for (value, name) in [
        (&*agent, ns_string!("User-Agent")),
        // Else the system adds the languages of the phone.
        (ns_string!("*"), ns_string!("Accept-Language")),
    ] {
        request.setValue_forHTTPHeaderField(Some(value), name);
    }
    let settings = NSURLSessionConfiguration::ephemeralSessionConfiguration();
    settings.setTimeoutIntervalForResource(seconds as f64);
    settings.setHTTPShouldSetCookies(false);
    // SAFETY: without a queue the session makes a serial one of its own.
    let session = unsafe {
        NSURLSession::sessionWithConfiguration_delegate_delegateQueue(
            &settings,
            delegate.map(ProtocolObject::from_ref),
            None,
        )
    };

    let (tx, rx) = mpsc::channel();
    let done = RcBlock::new(
        move |data: *mut NSData, response: *mut NSURLResponse, _error: *mut NSError| {
            // SAFETY: the system passes nil or valid objects.
            let (data, response) = unsafe { (data.as_ref(), response.as_ref()) };
            let status = response
                .and_then(|r| r.downcast_ref::<NSHTTPURLResponse>())
                .map(NSHTTPURLResponse::statusCode);
            let answer = data.map(NSData::to_vec).unwrap_or_default();
            let _ = tx.send(status.map(|status| (status, answer)));
        },
    );
    // SAFETY: the block owns a Sender, which may move to the thread of the
    // session; it is called once.
    let task = unsafe { session.dataTaskWithRequest_completionHandler(request, &done) };
    task.resume();
    // Lets the task end and then lets go of the delegate.
    session.finishTasksAndInvalidate();

    let (status, answer) = rx.recv_timeout(Duration::from_secs(seconds + 5)).ok()??;
    let answer = &answer[..answer.len().min(most)];
    Some((
        u16::try_from(status).ok()?,
        String::from_utf8_lossy(answer).into_owned(),
    ))
}
