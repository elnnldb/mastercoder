//! Lab 03-02 — DOM build from events
//!
//! **WHY:** DOM is convenient; know tradeoffs vs streaming events.
//! **WORKED EXAMPLE:** events for `[1,2]` → Array([Num,Num]).
//! **HARD MODE:** Rebuild stack-based DOM builder.

use crate::lab_03_01_sax_events::{events, Event};

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Null, Bool(bool), Number(String), String(String),
    Array(Vec<Value>), Object(Vec<(String, Value)>),
}

pub fn build_dom(evs: &[Event]) -> Result<Value, String> {
    let mut stack: Vec<Value> = Vec::new();
    let mut pending_key: Vec<Option<String>> = Vec::new();

    for ev in evs {
        match ev {
            Event::StartArray => { stack.push(Value::Array(vec![])); pending_key.push(None); }
            Event::StartObject => { stack.push(Value::Object(vec![])); pending_key.push(None); }
            Event::EndArray | Event::EndObject => {
                pending_key.pop();
                let finished = stack.pop().ok_or("underflow")?;
                if let Some(parent) = stack.last_mut() {
                    let key = pending_key.last_mut().and_then(|k| k.take());
                    attach(parent, key, finished)?;
                } else {
                    stack.push(finished);
                }
            }
            Event::Key(k) => {
                if let Some(slot) = pending_key.last_mut() { *slot = Some(k.clone()); }
                else { return Err("key without container".into()); }
            }
            Event::String(s) => leaf(&mut stack, &mut pending_key, Value::String(s.clone()))?,
            Event::Number(n) => leaf(&mut stack, &mut pending_key, Value::Number(n.clone()))?,
            Event::Bool(b) => leaf(&mut stack, &mut pending_key, Value::Bool(*b))?,
            Event::Null => leaf(&mut stack, &mut pending_key, Value::Null)?,
        }
    }
    if stack.len() != 1 { return Err("incomplete".into()); }
    Ok(stack.pop().unwrap())
}

fn leaf(stack: &mut Vec<Value>, keys: &mut Vec<Option<String>>, v: Value) -> Result<(), String> {
    if let Some(parent) = stack.last_mut() {
        let key = keys.last_mut().and_then(|k| k.take());
        attach(parent, key, v)
    } else { stack.push(v); Ok(()) }
}

fn attach(parent: &mut Value, key: Option<String>, v: Value) -> Result<(), String> {
    match parent {
        Value::Array(a) => { a.push(v); Ok(()) }
        Value::Object(o) => { o.push((key.ok_or("missing key")?, v)); Ok(()) }
        _ => Err("bad parent".into()),
    }
}

pub fn parse_dom(input: &str) -> Result<Value, String> {
    build_dom(&events(input)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn array_dom() {
        assert_eq!(parse_dom("[1,2]").unwrap(), Value::Array(vec![
            Value::Number("1".into()), Value::Number("2".into())
        ]));
    }
    #[test]
    fn object_dom() {
        let v = parse_dom(r#"{"a":true}"#).unwrap();
        assert_eq!(v, Value::Object(vec![("a".into(), Value::Bool(true))]));
    }
}
