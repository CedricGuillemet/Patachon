use std::time::Duration;
use web_time::Instant;

/// Largest refined texture size. Browsers lose the WebGL context on large graphs at 4K.
#[cfg(not(target_arch = "wasm32"))]
const MAX_SIZE: u32 = 4096;
#[cfg(target_arch = "wasm32")]
const MAX_SIZE: u32 = 2048;

pub struct Generation {
    size: u32,
    deadline: Option<Instant>,
}

impl Default for Generation {
    fn default() -> Self {
        Self {
            size: 1024,
            deadline: None,
        }
    }
}

impl Generation {
    pub fn reset(&mut self) {
        self.size = 1024;
        self.deadline = None;
    }

    pub fn size(&self) -> u32 {
        self.size
    }

    pub fn deadline(&self) -> Option<Instant> {
        self.deadline
    }

    pub fn advance(&mut self, now: Instant) -> bool {
        if self.deadline.is_some_and(|deadline| now >= deadline) {
            self.size *= 2;
            self.deadline = None;
            true
        } else {
            false
        }
    }

    pub fn rendered(&mut self, now: Instant, has_graph: bool) {
        if !has_graph {
            self.deadline = None;
        } else if self.size < MAX_SIZE && self.deadline.is_none() {
            self.deadline = Some(now + Duration::from_secs(1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refines_one_second_after_each_render_then_stops_at_four_k() {
        let now = Instant::now();
        let mut generation = Generation::default();
        assert_eq!(generation.size(), 1024);
        generation.rendered(now, true);
        assert!(!generation.advance(now + Duration::from_millis(999)));
        assert!(generation.advance(now + Duration::from_secs(1)));
        assert_eq!(generation.size(), 2048);
        assert!(!generation.advance(now + Duration::from_secs(8)));
        generation.rendered(now + Duration::from_secs(8), true);
        assert!(generation.advance(now + Duration::from_secs(9)));
        assert_eq!(generation.size(), 4096);
        generation.rendered(now + Duration::from_secs(9), true);
        assert_eq!(generation.deadline(), None);
        assert!(!generation.advance(now + Duration::from_secs(100)));
    }

    #[test]
    fn editing_resets_resolution_and_empty_graphs_have_no_deadline() {
        let now = Instant::now();
        let mut generation = Generation::default();
        generation.rendered(now, true);
        generation.advance(now + Duration::from_secs(1));
        generation.reset();
        assert_eq!(generation.size(), 1024);
        assert_eq!(generation.deadline(), None);
        generation.rendered(now + Duration::from_secs(2), true);
        assert!(!generation.advance(now + Duration::from_millis(2999)));
        generation.rendered(now + Duration::from_secs(3), false);
        assert_eq!(generation.deadline(), None);
    }
}
