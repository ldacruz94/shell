pub fn split_whitespace(line: &str) -> Vec<String> {
    line.split_whitespace().map(String::from).collect()
}
