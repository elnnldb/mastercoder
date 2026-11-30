//! Lab 12-02 — Typestate
//!
//! # Learn the hard way
//!
//! `Post<Draft>` cannot call `render`. Illegal states do not compile.
//! That beats boolean flags you forget to check at runtime.

pub struct Draft;
pub struct Published;

pub struct Post<S> {
    pub title: String,
    pub body: String,
    _state: std::marker::PhantomData<S>,
}

impl Post<Draft> {
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Post {
            title: title.into(),
            body: body.into(),
            _state: std::marker::PhantomData,
        }
    }

    pub fn publish(self) -> Post<Published> {
        Post {
            title: self.title,
            body: self.body,
            _state: std::marker::PhantomData,
        }
    }
}

impl Post<Published> {
    pub fn render(&self) -> String {
        format!("{}\n{}", self.title, self.body)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typestate() {
        let draft = Post::new("t", "b");
        let live = draft.publish();
        assert!(live.render().contains("t"));
    }
}
