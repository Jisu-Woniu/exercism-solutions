#[derive(Debug, PartialEq, Eq)]
pub enum Comparison {
    Equal,
    Sublist,
    Superlist,
    Unequal,
}
use Comparison::*;

fn kmp<T: PartialEq>(pattern: &[T], list: &[T]) -> bool {
    let m = pattern.len();
    if m == 0 {
        return true;
    }
    // Compute prefix array
    let mut pi = vec![0; m];
    let mut k = 0;
    for q in 1..m {
        while k > 0 && pattern[k] != pattern[q] {
            k = pi[k - 1];
        }
        if pattern[k] == pattern[q] {
            k += 1
        }
        pi[q] = k
    }
    let mut q = 0;
    for item in list {
        while q > 0 && &pattern[q] != item {
            q = pi[q - 1];
        }
        if &pattern[q] == item {
            q += 1
        }
        if q == m {
            return true;
        }
    }
    false
}

pub fn sublist<T: PartialEq>(_first_list: &[T], _second_list: &[T]) -> Comparison {
    match _first_list.len().cmp(&_second_list.len()) {
        std::cmp::Ordering::Less => {
            if kmp(_first_list, _second_list) {
                Sublist
            } else {
                Unequal
            }
        }
        std::cmp::Ordering::Equal => {
            if _first_list == _second_list {
                Equal
            } else {
                Unequal
            }
        }
        std::cmp::Ordering::Greater => {
            if kmp(_second_list, _first_list) {
                Superlist
            } else {
                Unequal
            }
        }
    }
}
