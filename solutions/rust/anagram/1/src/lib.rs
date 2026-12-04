use std::collections::HashSet;

pub fn anagrams_for<'a>(word: &str, possible_anagrams: &[&'a str]) -> HashSet<&'a str> {
    let word = word.to_lowercase();
    let mut word_vec: Vec<_> = word.chars().collect();
    word_vec.sort_unstable();
    let mut result = HashSet::new();
    for &candidate in possible_anagrams {
        let candidate_lower = candidate.to_lowercase();
        let mut candidate_vec: Vec<_> = candidate_lower.chars().collect();
        candidate_vec.sort_unstable();
        if candidate_vec == word_vec && candidate_lower != word {
            result.insert(candidate);
        }
    }
    return result;
}
