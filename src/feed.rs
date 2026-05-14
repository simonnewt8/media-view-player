#[derive(Clone)]
struct Feed {
    playlist: Vec<String>,
    var: String,
    base: String,
    meta: String,
    blist: String,
    bexts: String,
    fpf: usize,
    plz: usize
}

impl Feed {
    fn gen_match(&mut self, srch: &str) {
        self.gen_from_match(&self.base.clone(),&self.meta.clone(),&self.blist.clone(),srch);
    }

    fn gen_with(&mut self, file: &str) {
        self.playlist = vec![file.to_string()];
    }

    fn gen_from_match(&mut self, base:&str, meta:&str, blacklist:&str, srch: &str) {
        let cn = format!("{:#?}",md5::compute(format!("3{}4{}6{}1{}",base,meta,blacklist,srch)));

        self.blist = format!("{};{}", self.bexts, blacklist.to_string());
        let mut files: Vec<(String, usize)> = vec![];
        let mut dirs = vec![];
        if self.var == "all" {
            dirs = walk_dir(base, 1, &self.blist);
            files.append(&mut walk_dir(base, usize::MAX, &self.blist));
        } else {
            dirs = file_lines(&fpath(vec!["lists",&format!("{}-{}.txt", meta, self.var)])).iter().map(|f|(fpath(vec![base,f]).clone(), 0)).collect();
        }
        files.append(walk_dirs(dirs,self.fpf,blacklist).as_mut());

        let mut filtered = vec![];
        let sl = srch.to_lowercase();
        let sa = sl.split(';').collect::<Vec<_>>();
        for f in files {
            if is_dir(&f.0) { continue }
            let pl = f.0.to_lowercase();
            if srch != "*" {
                let mut found = false;
                for s in sa.iter() {
                    if pl.contains(s) {
                        found = true;
                        break;
                    }
                }
                if !found { continue }
            }
            filtered.push(f.0.clone());
        }
        let mut map = HashMap::new();
        for p in filtered.iter() {
            let k = format!("{:#?}",md5::compute(format!("sdfsdf3{}sdfdsz",p)));
            map.insert(k,p);
        }
        let mut ks = map.keys().into_iter().map(|s|s.to_string()).collect::<Vec<String>>().clone();
        let mut rng: SmallRng = rand::make_rng();
        ks.shuffle(&mut rng);
        self.playlist = vec![];
        for k in ks {
            self.playlist.push(map[&k].to_string());
        }
        Cache::write(&cn,&serde_json::to_string(&self.playlist).unwrap());
        self.playlist.shuffle(&mut rng);
        self.playlist = self.playlist.iter().take(self.plz).cloned().collect();
    }

    fn gen_from(&mut self, base:&str, meta:&str, blacklist:&str) {
        self.blist = format!("{};{}",self.bexts,blacklist.to_string());
        self.base = base.to_string();
        self.meta = meta.to_string();
        self.gen_from_match(base,meta,&self.blist.clone(),"*");
    }

    fn save(&self,plf: &str) {
        let mut tos = self.playlist.clone();
        tos.push("killme.mp4".to_string());
        save_list(plf,tos);
    }

    fn append_line(file: &str, line: &str) {
        let mut list = vec![];
        if fs::exists(file).unwrap() {
            let mut lines = fs::read_to_string(file).unwrap().trim().split(STD_EOL).map(|s| s.to_string()).collect::<Vec<String>>();
            list.append(&mut lines);
            fs::remove_file(file).unwrap();
        }
        let mut fi = fs::File::create_new(file).unwrap();
        let len = list.len();
        for i in 0..len {
            fi.write_all(format!("{}{}", list[i].trim(), STD_EOL).as_bytes()).unwrap();
        }
        fi.write_all(format!("{}", line).as_bytes()).unwrap();
        fi.write_all("killme.mp4".to_string().as_bytes()).unwrap();
    }

    fn new(bexts:&str,fpf:usize,plz:usize) -> Self {
        Self {
            playlist: vec![],
            var: "all".to_string(),
            base: "".to_string(),
            meta: "".to_string(),
            blist: "".to_string(),
            bexts: bexts.to_string(),
            fpf,
            plz
        }
    }
}
