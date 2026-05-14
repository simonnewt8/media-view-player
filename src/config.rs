#[derive(Debug,Deserialize)]
pub struct Config {
    pub vars: HashMap<String,String>,
    pub app: HashMap<String,String>,
    pub ui: HashMap<String,String>,
    pub player: HashMap<String,String>,
    pub blacklist: HashMap<String,String>,
    pub libs: HashMap<String,HashMap<String,String>>
}


impl Config {
    pub fn new(file: &str) -> Self {
        let mut cnt = fs::read_to_string(file).unwrap();
        let pre: Self = serde_json::from_str(cnt.as_str()).unwrap();
        let mut l2 = cnt.clone();
        for v in pre.vars.iter() {
            l2 = l2.replace(&format!("[{}]", v.0), &v.1.replace("\\","\\\\"));
        }
        serde_json::from_str(&l2).unwrap()
    }


}
