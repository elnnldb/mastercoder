//! Lab 08-01 — Page iterator
//!
//! **WHY:** List APIs return pages; SDK should hide cursor plumbing behind Iterator.
//! **WORKED EXAMPLE:** PageIter yields items across pages via next_cursor.
//! **HARD MODE:** rebuild; stop cleanly when cursor is None.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    pub items: Vec<String>,
    pub next_cursor: Option<String>,
}

pub trait PageSource {
    fn fetch(&mut self, cursor: Option<&str>) -> Page;
}

pub struct SliceSource {
    pub pages: Vec<Page>,
    idx: usize,
}

impl SliceSource {
    pub fn new(pages: Vec<Page>) -> Self {
        Self { pages, idx: 0 }
    }
}

impl PageSource for SliceSource {
    fn fetch(&mut self, _cursor: Option<&str>) -> Page {
        let p = self.pages.get(self.idx).cloned().unwrap_or(Page {
            items: vec![],
            next_cursor: None,
        });
        self.idx += 1;
        p
    }
}

pub struct PageIter<S: PageSource> {
    source: S,
    buffer: Vec<String>,
    cursor: Option<String>,
    done: bool,
}

impl<S: PageSource> PageIter<S> {
    pub fn new(source: S) -> Self {
        Self {
            source,
            buffer: Vec::new(),
            cursor: None,
            done: false,
        }
    }
}

impl<S: PageSource> Iterator for PageIter<S> {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(item) = self.buffer.pop() {
                return Some(item);
            }
            if self.done {
                return None;
            }
            let page = self.source.fetch(self.cursor.as_deref());
            if page.items.is_empty() && page.next_cursor.is_none() {
                self.done = true;
                return None;
            }
            self.cursor = page.next_cursor.clone();
            if self.cursor.is_none() {
                self.done = true;
            }
            self.buffer = page.items;
            self.buffer.reverse();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flattens_pages() {
        let src = SliceSource::new(vec![
            Page {
                items: vec!["a".into(), "b".into()],
                next_cursor: Some("1".into()),
            },
            Page {
                items: vec!["c".into()],
                next_cursor: None,
            },
        ]);
        let items: Vec<_> = PageIter::new(src).collect();
        assert_eq!(items, vec!["a", "b", "c"]);
    }
}
