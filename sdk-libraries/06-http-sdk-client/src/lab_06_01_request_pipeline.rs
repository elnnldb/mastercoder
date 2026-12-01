//! Lab 06-01 — Request pipeline
//!
//! **WHY:** SDK clients compose cross-cutting hooks (auth, idempotency, telemetry)
//! as a pipeline — not one giant god method.
//! **WORKED EXAMPLE:** ordered middleware mutating a Request.
//! **HARD MODE:** rebuild; preserve order guarantees.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub headers: Vec<(String, String)>,
}

pub trait Middleware {
    fn name(&self) -> &str;
    fn apply(&self, req: &mut Request);
}

pub struct UserAgentMw(pub String);
impl Middleware for UserAgentMw {
    fn name(&self) -> &str {
        "user-agent"
    }
    fn apply(&self, req: &mut Request) {
        req.headers.push(("user-agent".into(), self.0.clone()));
    }
}

pub struct RequestIdMw(pub String);
impl Middleware for RequestIdMw {
    fn name(&self) -> &str {
        "request-id"
    }
    fn apply(&self, req: &mut Request) {
        req.headers.push(("x-request-id".into(), self.0.clone()));
    }
}

pub struct Pipeline {
    pub middlewares: Vec<Box<dyn Middleware>>,
}

impl Pipeline {
    pub fn run(&self, mut req: Request) -> Request {
        for mw in &self.middlewares {
            mw.apply(&mut req);
        }
        req
    }

    pub fn names(&self) -> Vec<&str> {
        self.middlewares.iter().map(|m| m.name()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_in_order() {
        let p = Pipeline {
            middlewares: vec![
                Box::new(UserAgentMw("sdk/1".into())),
                Box::new(RequestIdMw("abc".into())),
            ],
        };
        let out = p.run(Request {
            method: "GET".into(),
            path: "/x".into(),
            headers: vec![],
        });
        assert_eq!(p.names(), vec!["user-agent", "request-id"]);
        assert_eq!(
            out.headers,
            vec![
                ("user-agent".into(), "sdk/1".into()),
                ("x-request-id".into(), "abc".into()),
            ]
        );
    }
}
