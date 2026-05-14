struct Cache {

}

impl Cache {
    fn read(n: &str) -> String {
        fs::read_to_string(fpath(vec!["cache",&format!("{}.cache",n)])).unwrap_or_else(|e| { String::new() })
    }

    fn write(n: &str, cnt: &str) {
        fs::write(fpath(vec!["cache",&format!("{}.cache",n)]), cnt).unwrap_or_else(|e| {});
    }
}