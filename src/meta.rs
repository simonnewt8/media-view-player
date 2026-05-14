struct MediaMeta {
    image_exts: Vec<String>,
    def_track_image: String,
    cur_search: String,
    cur_res: Vec<String>
}

impl MediaMeta {
    fn new(img_exts: &str,def_track_img: &str) -> Self {
        Self {
            image_exts: img_exts.split(';').map(String::from).collect(),
            def_track_image: def_track_img.to_string(),
            cur_search: String::new(),
            cur_res: vec![]
        }
    }

    fn track_image(mut self, lib_root: &str, path: &str, def: &str) -> Vec<String> {
        //dd!("track image|{}{}",lib_root,path,def);

        if self.cur_res.len() > 10  || path == &self.cur_search {
            self.cur_search = String::new();
            let ret = self.cur_res.clone();
            self.cur_res.clear();
            return ret;
        }
        if self.cur_search=="" {
            self.cur_search = path_dir(path,3).to_string();
        }
        //if path==lib_root {
          //  if def == "" {
              //  let ns = self.cur_search.clone();
               // let ti = self.def_track_image.clone();

               // return self.track_image(lib_root, &ns, &ti);
           // } else {
                //self.cur_search = String::new();
                //if self.cur_res.is_empty() {
                 //   self.cur_res.push(def.to_string());
               // }
             //   let ret = self.cur_res.clone();
                //self.cur_res.clear();

                //return ret;
            //}
        //}
        let dir = path_dir(path,1);
        let mut depth = usize::MAX;
        /*if def == self.def_track_image {
            depth = usize::MAX;
        }*/
        let files = walk_dir(&dir,depth,"");
        for f in files {
            let ext = name_ext(&f.0);
            for e in self.image_exts.iter() {
                if e.as_str() == ext {
                    dd!("track image|{}",f.0);
                    self.cur_res.push(f.0.to_string());
                }
            }
        }
        self.track_image(lib_root, &mut path_dir(path,1), def)
    }
}
