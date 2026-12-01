//! Ordered plugin pipeline with fail-closed short-circuit.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PluginResult { Continue, Respond(u16), Error(&'static str) }

pub type Plugin = fn(&mut Request) -> PluginResult;

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Request {
    pub path: String,
    pub status: Option<u16>,
    pub aborted: bool,
}

pub fn run(plugins: &[Plugin], mut req: Request) -> Result<Request, &'static str> {
    if plugins.is_empty() { return Err("empty-pipeline"); }
    for p in plugins {
        match p(&mut req) {
            PluginResult::Continue => {}
            PluginResult::Respond(code) => { req.status = Some(code); req.aborted = true; return Ok(req); }
            PluginResult::Error(e) => return Err(e),
        }
    }
    if req.status.is_none() { req.status = Some(200); }
    Ok(req)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn auth(req: &mut Request) -> PluginResult {
        if req.path.starts_with("/admin") { PluginResult::Respond(401) } else { PluginResult::Continue }
    }
    fn ok(_: &mut Request) -> PluginResult { PluginResult::Continue }
    fn boom(_: &mut Request) -> PluginResult { PluginResult::Error("boom") }

    #[test]
    fn short_circuit() {
        let r = run(&[auth, ok], Request { path: "/admin".into(), ..Default::default() }).unwrap();
        assert_eq!(r.status, Some(401));
    }

    #[test]
    fn error_and_empty() {
        assert_eq!(run(&[boom], Request::default()), Err("boom"));
        assert_eq!(run(&[], Request::default()), Err("empty-pipeline"));
    }
}
