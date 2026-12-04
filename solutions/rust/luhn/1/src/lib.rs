/// Check a Luhn checksum.
pub fn is_valid(code: &str) -> bool {
    let s = code.to_string();
    if s.len() == 1
        || s.trim().len() != s.len()
        || !s
            .chars()
            .all(|c| c.is_ascii_digit() || c.is_ascii_whitespace())
    {
        return false;
    }

    let v: Vec<_> = s.chars().filter_map(|c| c.to_digit(10)).rev().collect();
    let mut sum = 0;
    for i in 0..v.len() {
        let mut t = v[i];
        if i % 2 != 0 {
            t *= 2;
            if t > 9 {
                t -= 9;
            }
        }
        sum += t;
    }
    sum % 10 == 0
}
