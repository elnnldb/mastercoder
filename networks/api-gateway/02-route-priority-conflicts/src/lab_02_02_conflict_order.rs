//! Lab 02-02 — Conflict resolution by order
//!
//! **WHY:** Equal specificity needs a stable tie-break (declaration order).
//! **WORKED EXAMPLE:** Pick best route by (score desc, order asc).
//! **HARD MODE:** Wipe; rebuild conflict picker.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Route {
    pub id: &'static str,
    pub score: u32,
    pub order: u32,
}

pub fn pick_best(routes: &[Route]) -> Option<&Route> {
    routes.iter().max_by(|a, b| {
        a.score
            .cmp(&b.score)
            .then_with(|| b.order.cmp(&a.order)) // lower order wins on tie
            .then_with(|| a.id.cmp(b.id))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn higher_score_wins() {
        let routes = [
            Route { id: "a", score: 10, order: 0 },
            Route { id: "b", score: 20, order: 1 },
        ];
        assert_eq!(pick_best(&routes).unwrap().id, "b");
    }

    #[test]
    fn lower_order_wins_tie() {
        let routes = [
            Route { id: "late", score: 50, order: 2 },
            Route { id: "early", score: 50, order: 0 },
        ];
        assert_eq!(pick_best(&routes).unwrap().id, "early");
    }
}
