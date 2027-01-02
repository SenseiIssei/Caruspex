//! Which value `[221011]` and `val{Name}` in an equation mean, and where that
//! is not clear.
//!
//! Several values may have the same request or the same name. The one that is
//! first in the saved list is meant, whatever else is read in the same round:
//! [`Sources`] settles it against the whole list, and the reader keeps to it.

use std::cmp::Reverse;
use std::collections::HashMap;

use caruspex_i18n::{Language, language};
use caruspex_net::can_signals::parse_monitor_request;

use super::csv::default_response;
use super::{CustomPid, USER_KEY_BASE};
use crate::fuel_economy::{BUILTIN_DERIVED_KEY_BASE, BuiltInDerived};
use crate::obdb::obdb_english_name;
use crate::pid_packs::english_names;

/// The other values an equation names.
#[derive(Default)]
pub(super) struct References {
    /// From [..], upper case (excluding RAW(...)).
    pub pids: Vec<String>,
    /// From val{...} (excluding RAW(...)).
    pub names: Vec<String>,
    /// From spn{...} (excluding RAW(...)).
    pub spns: Vec<u32>,
    /// From RAW(val{...}).
    pub raw_names: Vec<String>,
    /// It reads car{...}, a setting of the car in the garage.
    pub car: bool,
}

/// What stands inside a text in single quotes is no reference.
pub(super) fn references(equation: &str) -> References {
    let mut out = References::default();
    let bytes = equation.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let rest = &equation[i..];
        if bytes[i..]
            .get(..4)
            .is_some_and(|b| b.eq_ignore_ascii_case(b"raw("))
            && (i == 0 || !bytes[i - 1].is_ascii_alphanumeric())
        {
            if let Some(end) = rest[4..].find(')') {
                let inner = rest[4..4 + end].trim();
                if inner.len() > 5
                    && inner.as_bytes()[..4].eq_ignore_ascii_case(b"val{")
                    && inner.ends_with('}')
                {
                    let name = inner[4..inner.len() - 1].trim();
                    if !name.is_empty() {
                        out.raw_names.push(name.to_string());
                    }
                }
                i += 4 + end + 1;
                continue;
            }
            break;
        }
        if bytes[i..]
            .get(..4)
            .is_some_and(|b| b.eq_ignore_ascii_case(b"spn{"))
        {
            if let Some(end) = rest[4..].find('}') {
                if let Ok(spn) = rest[4..4 + end].trim().parse::<u32>() {
                    out.spns.push(spn);
                }
                i += 4 + end + 1;
                continue;
            }
            break;
        }
        let (open, close) = match bytes[i] {
            b'\'' => (1, '\''),
            b'[' => (1, ']'),
            _ if bytes[i..]
                .get(..4)
                .is_some_and(|b| b.eq_ignore_ascii_case(b"val{")) =>
            {
                (4, '}')
            }
            _ if bytes[i..]
                .get(..4)
                .is_some_and(|b| b.eq_ignore_ascii_case(b"car{")) =>
            {
                out.car = true;
                i += 4;
                continue;
            }
            _ => {
                i += rest.chars().next().map_or(1, char::len_utf8);
                continue;
            }
        };
        let Some(end) = rest[open..].find(close) else {
            break;
        };
        let text = rest[open..open + end].trim();
        match close {
            ']' => out.pids.push(text.to_ascii_uppercase()),
            '}' => out.names.push(text.to_string()),
            _ => {}
        }
        i += open + end + 1;
    }
    out
}

/// The standard Mode 01 PID a reference such as [33], [0D] or [010C] names.
pub fn standard_pid(reference: &str) -> Option<u8> {
    if reference.len() <= 2 {
        u8::from_str_radix(reference, 16).ok()
    } else if reference.len() == 4 && reference.starts_with("01") {
        u8::from_str_radix(&reference[2..], 16).ok()
    } else {
        None
    }
}

/// Requests are compared as numbers: [0221001] is [221001].
fn number(request: &str) -> Option<u64> {
    u64::from_str_radix(request, 16).ok()
}

/// Whether [`wanted`] asks for this value. One that is worked out or listened
/// for has no request to name it by.
fn has_request(pid: &CustomPid, wanted: u64) -> bool {
    parse_monitor_request(&pid.request).is_none() && number(&pid.request) == Some(wanted)
}

/// How well a name fits: the full name before the short one, and the English
/// name of a built-in value, which is the same in every language, before the
/// translated one. None when it is another value.
fn name_rank(pid: &CustomPid, wanted: &str) -> Option<u8> {
    let is = |name: &str| name.trim().eq_ignore_ascii_case(wanted);
    let english = if language() == Language::English || pid.key >= USER_KEY_BASE {
        None // the names it has
    } else {
        english_names(pid.key).or_else(|| Some((obdb_english_name(pid)?, String::new())))
    };
    let english = english.as_ref();
    if english.is_some_and(|(name, _)| is(name)) {
        Some(0)
    } else if is(&pid.name) {
        Some(1)
    } else if english.is_some_and(|(_, short)| !short.is_empty() && is(short)) {
        Some(2)
    } else if is(&pid.short_name) {
        Some(3)
    } else {
        None
    }
}

/// Imported values before built-in ones, then in the order of the list, which
/// is the one of the keys. Not the place in a round: what was ticked first
/// must not matter.
fn is_user_key(key: i32) -> bool {
    (USER_KEY_BASE..BUILTIN_DERIVED_KEY_BASE).contains(&key)
}

fn order(pid: &CustomPid) -> (Reverse<bool>, i32) {
    (Reverse(is_user_key(pid.key)), pid.key)
}

fn first_by_request(pids: &[CustomPid], reference: &str) -> Option<usize> {
    let wanted = number(reference)?;
    (0..pids.len())
        .filter(|&i| has_request(&pids[i], wanted))
        .min_by_key(|&i| order(&pids[i]))
}

fn first_by_name(pids: &[CustomPid], name: &str) -> Option<usize> {
    let wanted = name.trim();
    (0..pids.len())
        .filter_map(|i| Some((name_rank(&pids[i], wanted)?, order(&pids[i]), i)))
        .min()
        .map(|(_, _, i)| i)
}

/// The values of the saved list that equations refer to, by their key.
#[derive(Clone, Debug, Default)]
pub struct Sources {
    requests: HashMap<u64, i32>,
    names: HashMap<String, i32>,
}

impl Sources {
    /// The values of `pool` this equation works with, and from now on the
    /// ones its references mean. The standard PIDs of [0C] or [010C] are not
    /// among them, the reader asks those by itself.
    pub fn of<'a>(&mut self, equation: &str, pool: &'a [CustomPid]) -> Vec<&'a CustomPid> {
        let found = references(equation);
        let mut out = Vec::new();
        for reference in found.pids.iter().filter(|r| standard_pid(r).is_none()) {
            if let Some(i) = first_by_request(pool, reference)
                && let Some(wanted) = number(reference)
            {
                self.requests.insert(wanted, pool[i].key);
                out.push(&pool[i]);
            }
        }
        for name in found.names.iter().chain(&found.raw_names) {
            if let Some(i) = first_by_name(pool, name) {
                self.names.insert(name.to_ascii_lowercase(), pool[i].key);
                out.push(&pool[i]);
            }
        }
        out
    }
}

impl Sources {
    /// The value this name means, after [`Self::of`] settled it.
    pub fn by_name(&self, name: &str) -> Option<i32> {
        self.names.get(&name.to_ascii_lowercase()).copied()
    }

    /// The value with this request, after [`Self::of`] settled it.
    pub fn by_request(&self, request: &str) -> Option<i32> {
        self.requests.get(&number(request)?).copied()
    }

    /// Which of these values come from the garage: they show a setting of the
    /// car or work with one, also through other values of the list, and with
    /// or without RAW(). `chained` says whether a chain delivers a standard
    /// PID, `also` which values count as well, both because a chain can read
    /// the garage.
    pub fn from_garage(
        &self,
        pids: &[CustomPid],
        chained: impl Fn(u8) -> bool,
        also: impl Fn(&CustomPid) -> bool,
    ) -> Vec<bool> {
        let found: Vec<References> = pids.iter().map(|p| references(&p.equation)).collect();
        let mut out: Vec<bool> = pids
            .iter()
            .zip(&found)
            .map(|(p, r)| {
                r.car
                    || BuiltInDerived::from_key(p.key).is_some_and(BuiltInDerived::from_garage)
                    || r.pids.iter().filter_map(|r| standard_pid(r)).any(&chained)
                    || also(p)
            })
            .collect();
        if !out.contains(&true) {
            return out;
        }
        let round = Round {
            pids,
            sources: self,
        };
        // As many rounds as values are enough for the longest chain.
        for _ in 0..pids.len() {
            let mut more = false;
            for (i, found) in found.iter().enumerate() {
                if !out[i] {
                    let by_request = found.pids.iter().filter_map(|r| round.by_request(r));
                    let names = found.names.iter().chain(&found.raw_names);
                    let by_name = names.filter_map(|n| round.by_name(n));
                    out[i] = by_request.chain(by_name).any(|source| out[source]);
                    more |= out[i];
                }
            }
            if !more {
                break;
            }
        }
        out
    }
}

/// The values of `pool` an equation works with, see [`Sources::of`].
pub fn equation_sources<'a>(equation: &str, pool: &'a [CustomPid]) -> Vec<&'a CustomPid> {
    Sources::default().of(equation, pool)
}

/// The values of one round, to look up what a reference means. What the saved
/// list settled counts, also when that value is not in this round: another one
/// does not take its place.
#[derive(Clone, Copy)]
pub(super) struct Round<'a> {
    pub pids: &'a [CustomPid],
    pub sources: &'a Sources,
}

impl Round<'_> {
    fn with_key(&self, key: i32) -> Option<usize> {
        self.pids.iter().position(|p| p.key == key)
    }

    pub(super) fn by_request(&self, reference: &str) -> Option<usize> {
        match self.sources.requests.get(&number(reference)?) {
            Some(&key) => self.with_key(key),
            None => first_by_request(self.pids, reference),
        }
    }

    pub(super) fn by_name(&self, name: &str) -> Option<usize> {
        match self.sources.names.get(&name.trim().to_ascii_lowercase()) {
            Some(&key) => self.with_key(key),
            None => first_by_name(self.pids, name),
        }
    }
}

/// A reference that fits several values which do not give the same result.
#[derive(Clone, Debug, PartialEq)]
pub struct Ambiguity {
    /// "[221011]" or "val{Odometer}".
    pub reference: String,
    /// The place in the list of the value that is read.
    pub used: usize,
    /// The places of the others.
    pub others: Vec<usize>,
}

/// The references of an equation that are not clear in this list. A full name
/// that is also the short name of another value is clear: it always wins.
pub fn ambiguities(equation: &str, pool: &[CustomPid]) -> Vec<Ambiguity> {
    let found = references(equation);
    let mut out: Vec<Ambiguity> = Vec::new();
    let mut add = |reference: String, used: usize, fits: &dyn Fn(&CustomPid) -> bool| {
        let others: Vec<usize> = (0..pool.len())
            .filter(|&i| i != used && fits(&pool[i]) && !same_result(&pool[used], &pool[i]))
            .collect();
        if !others.is_empty() && out.iter().all(|a| a.reference != reference) {
            out.push(Ambiguity {
                reference,
                used,
                others,
            });
        }
    };
    for r in &found.pids {
        if let Some(used) = first_by_request(pool, r)
            && let Some(wanted) = number(r)
        {
            add(format!("[{r}]"), used, &|p| has_request(p, wanted));
        }
    }
    for name in &found.names {
        if let Some(used) = first_by_name(pool, name) {
            // The English and the translated name are equally good here.
            let kind = |p: &CustomPid| name_rank(p, name).map(|rank| rank / 2);
            let best = kind(&pool[used]);
            add(format!("val{{{name}}}"), used, &|p| kind(p) == best);
        }
    }
    out
}

/// Whether a custom value gives a text, known from its definition without a
/// live reading. The declared flag wins; an older value without one is judged
/// by its formula and the values the formula passes on.
pub fn custom_is_text(pid: &CustomPid, pool: &[CustomPid]) -> bool {
    fn go(pid: &CustomPid, pool: &[CustomPid], path: &mut Vec<i32>) -> bool {
        if let Some(flag) = pid.is_text {
            return flag;
        }
        if pid.request.starts_with("CAN") || path.len() >= 32 {
            return false;
        }
        path.push(pid.key);
        let result = super::TorqueEquation::new(&pid.equation).may_give_text(&mut |kind, name| {
            let found = if kind == "name" {
                first_by_name(pool, name)
            } else if let Some(standard) = standard_pid(name) {
                return caruspex_data::pids::pid_table()
                    .iter()
                    .any(|p| p.pid == i32::from(standard) && p.text.is_some());
            } else {
                first_by_request(pool, name)
            };
            match found {
                Some(i) if !path.contains(&pool[i].key) => go(&pool[i], pool, path),
                _ => false,
            }
        });
        path.pop();
        result
    }
    go(pid, pool, &mut Vec::new())
}

/// Whether two values always give an equation the same number, by what they
/// are and not by what they read now. A new field has to be sorted in here.
fn same_result(a: &CustomPid, b: &CustomPid) -> bool {
    let CustomPid {
        name: _,
        short_name: _,
        request,
        header,
        response,
        equation,
        min_value: _,
        max_value: _,
        unit,
        pack: _,
        source: _,
        key: _,
        category: _,
        session,
        address_bytes,
        no_value,
        is_text: _,
    } = a;
    if equation.trim() != b.equation.trim() || *unit != b.unit || *no_value != b.no_value {
        return false;
    }
    if request.is_empty() || b.request.is_empty() {
        return *request == b.request;
    }
    let ids = (
        parse_monitor_request(request),
        parse_monitor_request(&b.request),
    );
    if ids != (None, None) {
        return ids.0 == ids.1;
    }
    // An empty response is the usual one of this header.
    let answers_on = |header: &str, response: &str| {
        if response.is_empty() && number(header).is_some() {
            default_response(header)
        } else {
            response.to_ascii_uppercase()
        }
    };
    number(request) == number(&b.request)
        && header.eq_ignore_ascii_case(&b.header)
        && answers_on(header, response) == answers_on(&b.header, &b.response)
        && *session == b.session
        && *address_bytes == b.address_bytes
}
