pub fn annotate(minefield: &[&str]) -> Vec<String> {
    let mut result: Vec<_> = minefield.iter().map(|&s| s.as_bytes().to_vec()).collect();
    for x in 0..result.len() {
        for y in 0..result[x].len() {
            if result[x][y] == b' ' {
                let mut count = 0;

                if let Some(prev_line) = result.get(x.wrapping_sub(1)) {
                    count += count_line(prev_line, y);
                }

                count += count_line(&result[x], y);

                if let Some(next_line) = result.get(x + 1) {
                    count += count_line(next_line, y);
                }

                if count > 0 {
                    result[x][y] = b'0' + count
                }
            }
        }
    }
    result
        .into_iter()
        .map(|s| String::from_utf8(s).unwrap())
        .collect()
}

fn count_line(line: &[u8], y: usize) -> u8 {
    let mut count = 0;
    if let Some(b'*') = line.get(y.wrapping_sub(1)) {
        count += 1;
    };

    if line[y] == b'*' {
        count += 1;
    }

    if let Some(b'*') = line.get(y + 1) {
        count += 1;
    };
    count
}
