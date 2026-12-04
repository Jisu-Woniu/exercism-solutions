use std::{cmp::Reverse, collections::BinaryHeap};

#[derive(Debug)]
pub struct HighScores<'a>(&'a [u32]);

impl<'a> HighScores<'a> {
    pub fn new(scores: &'a [u32]) -> Self {
        Self(scores)
    }

    pub fn scores(&self) -> &[u32] {
        self.0
    }

    pub fn latest(&self) -> Option<u32> {
        self.0.last().copied()
    }

    pub fn personal_best(&self) -> Option<u32> {
        self.0.iter().max().copied()
    }

    pub fn personal_top_three(&self) -> Vec<u32> {
        if self.0.len() <= 3 {
            let mut copy = self.0.to_vec();
            copy.sort_unstable_by_key(|&x| Reverse(x));
            copy
        } else {
            let mut copy: BinaryHeap<_> = self.0.iter().collect();
            vec![
                copy.pop().copied().unwrap(),
                copy.pop().copied().unwrap(),
                copy.pop().copied().unwrap(),
            ]
        }
    }
}
