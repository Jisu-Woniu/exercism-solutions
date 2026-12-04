// This stub file contains items that aren't used yet; feel free to remove this module attribute
// to enable stricter warnings.
// #![allow(unused)]

use std::collections::HashMap;

fn map_count<'a>(src: &'a [&'a str]) -> HashMap<&'a str, usize> {
    let mut map: HashMap<&str, usize> = HashMap::new();
    for &word in src {
        map.entry(word).and_modify(|n| *n += 1).or_insert(1);
    }
    map
}

pub fn can_construct_note(magazine: &[&str], note: &[&str]) -> bool {
    // let magazineMap = magazine.iter()..collect();
    let magazine_map = map_count(magazine);
    let note_map = map_count(note);
    for (s, count) in note_map {
        match magazine_map.get(s) {
            Some(&x) if x >= count => {}
            _ => return false,
        }
    }
    true
}
