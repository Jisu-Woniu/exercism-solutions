pub fn brackets_are_balanced(string: &str) -> bool {
    let mut stack = Vec::new();
    string.chars().all(|c| -> bool {
        match c {
            '(' | '[' | '{' => {
                stack.push(c);
                true
            }
            ')' => stack.pop() == Some('('),
            ']' => stack.pop() == Some('['),
            '}' => stack.pop() == Some('{'),
            _ => false,
        }
    }) && stack.is_empty()
}
